//! Experiment §2.4c — replay six scenarios against the real mock service and
//! emit a result table. Each scenario uses a fresh mock fixture, so state from
//! one cannot contaminate another.
//!
//! Run: cargo test --offline -p wb-e2e --test exp_2_4c_replay -- --nocapture

use std::time::Duration;
use wb_core::guardrail::{build_evidence_numbers, check, EvidenceInputs};
use wb_core::model::{ReviewRequest, Verdict};
use wb_core::research::{ApprovalPolicy, ResearchClient, ResearchError};
use wb_core::state::TaskState;
use wb_core::vault::SectionKind;
use wb_mock::{MockConfig, MockServer};

const SDIC: &str = "RT-PR-EV-20261029-1225636931-S300806";
const REVISE: &str = "RT-PR-EV-20261029-1225636631-S603681";
const WAITING_DATA: &str = "RT-PR-EV-20260929-1225589096-S301308";
const IGNORED: &str = "RT-PR-EV-20261016-1225608139-S300806";
const REVISED_INFERENCE: &str = "经营变化：前三季营收19.31亿元（+10.29%），归母净利润0.31亿元（-61.27%），净利率1.62%。\n风险点：盈利大幅回落，扣非净利润669.78万元，盈利质量承压。\n待核实问题：四季度订单与价格走势；产能利用率恢复情况。";

struct Fixture {
    _tmp: tempfile::TempDir,
    _server: MockServer,
    client: ResearchClient,
    vault: wb_core::vault::Vault,
}

fn setup() -> Fixture {
    let tmp = tempfile::tempdir().expect("tempdir");
    let cfg = MockConfig {
        port: 0,
        api_mock_dir: std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../vendor/api_mock"),
        vault_root: tmp.path().join("vault"),
        webhook_target: None,
    };
    let server = MockServer::spawn(cfg).expect("mock server");
    let client = ResearchClient::new(
        format!("{}/api", server.base_url),
        format!("{}/mcp", server.base_url),
        Duration::from_secs(5),
        ApprovalPolicy::RequireApproval,
    );
    let vault = wb_core::vault::Vault::new(tmp.path().join("vault"));
    Fixture { _tmp: tmp, _server: server, client, vault }
}

fn review(task: &str, verdict: Verdict, key: &str, revised: Option<&str>) -> ReviewRequest {
    ReviewRequest {
        task_id: task.into(),
        verdict,
        comment: Some("exp-2.4c".into()),
        reviewer: "张研".into(),
        idempotency_key: key.into(),
        revised_sections: revised.map(|text| {
            [("inference".to_string(), text.to_string())]
                .into_iter()
                .collect()
        }),
    }
}

fn flagged(vault: &wb_core::vault::Vault, task: &str) -> Vec<String> {
    let brief = vault.read_brief(task).expect("brief");
    let inference = brief.section(SectionKind::Inference).expect("inference").body.clone();
    let mut inputs = EvidenceInputs::default();
    inputs.metrics.extend(brief.calc_values().values().copied());
    if let Some(f) = brief.section(SectionKind::Fact) {
        inputs.free_texts.push(f.body.clone());
    }
    check(&inference, &build_evidence_numbers(&inputs), &Default::default())
        .violation_tokens()
}

#[test]
fn experiment_2_4c_six_scenarios() {
    let mut rows: Vec<[String; 4]> = Vec::new();
    let mut push = |scenario: &str, expected: &str, observed: String, ok: bool| {
        rows.push([
            scenario.into(),
            expected.into(),
            observed,
            if ok { "PASS" } else { "FAIL" }.into(),
        ]);
    };

    // 1. Normal: approve a WAITING_REVIEW brief.
    {
        let fx = setup();
        let detail = fx.client.get_task(SDIC).expect("get_task");
        let receipt = fx
            .client
            .submit_review(&review(SDIC, Verdict::Approve, "k-normal", None), true)
            .expect("approve");
        let ok = detail.status == "WAITING_REVIEW" && receipt.status == "SUCCEEDED";
        push(
            "normal",
            "WAITING_REVIEW → SUCCEEDED receipt",
            format!("{} → {}", detail.status, receipt.status),
            ok,
        );
    }

    // 2. Duplicate: replay same idempotency key, then a conflicting key.
    {
        let fx = setup();
        let req = review(SDIC, Verdict::Approve, "k-dup", None);
        let first = fx.client.submit_review(&req, true).expect("first");
        let replay = fx.client.submit_review(&req, true).expect("replay");
        let same = first.review_id == replay.review_id && first.status == replay.status;
        let second = review(SDIC, Verdict::Approve, "k-dup-2", None);
        let conflict = matches!(
            fx.client.submit_review(&second, true),
            Err(ResearchError::Conflict { .. })
        );
        push(
            "duplicate",
            "replay identical receipt; new key on SUCCEEDED → 409",
            format!("same_receipt={same}, conflict={conflict}"),
            same && conflict,
        );
    }

    // 3. Correction: approve-as-revised bumps version and preserves v1.
    {
        let fx = setup();
        let receipt = fx
            .client
            .submit_review(
                &review(REVISE, Verdict::ApproveAsRevised, "k-revise", Some(REVISED_INFERENCE)),
                true,
            )
            .expect("revise");
        let v1 = fx.vault.read_brief_at(&format!("{REVISE}.v1.md"));
        let v2 = fx.vault.read_brief(REVISE).expect("v2 brief");
        let clean = flagged(&fx.vault, REVISE);
        let ok = receipt.brief_version == Some(2)
            && v1.is_some()
            && v2.section(SectionKind::Inference).unwrap().body.trim() == REVISED_INFERENCE
            && clean.is_empty();
        push(
            "correction",
            "v2 receipt, v1 preserved, revised text clean",
            format!("version={:?}, v1_preserved={}, flags={:?}", receipt.brief_version, v1.is_some(), clean),
            ok,
        );
    }

    // 4. Missing data: WAITING_DATA task cannot be reviewed.
    {
        let fx = setup();
        let detail = fx.client.get_task(WAITING_DATA).expect("get_task");
        let reviewable = TaskState::parse(&detail.status).map(|s| s.is_reviewable()).unwrap_or(false);
        let conflict = matches!(
            fx.client.submit_review(&review(WAITING_DATA, Verdict::Approve, "k-wd", None), true),
            Err(ResearchError::Conflict { .. })
        );
        push(
            "missing data",
            "WAITING_DATA loaded, not reviewable, review → 409",
            format!("status={}, reviewable={reviewable}, conflict={conflict}", detail.status),
            detail.status == "WAITING_DATA" && !reviewable && conflict,
        );
    }

    // 5. Out of scope: IGNORED task cannot be reviewed.
    {
        let fx = setup();
        let detail = fx.client.get_task(IGNORED).expect("get_task");
        let reviewable = TaskState::parse(&detail.status).map(|s| s.is_reviewable()).unwrap_or(false);
        let conflict = matches!(
            fx.client.submit_review(&review(IGNORED, Verdict::Approve, "k-ign", None), true),
            Err(ResearchError::Conflict { .. })
        );
        push(
            "out of scope",
            "IGNORED loaded, not reviewable, review → 409",
            format!("status={}, reviewable={reviewable}, conflict={conflict}", detail.status),
            detail.status == "IGNORED" && !reviewable && conflict,
        );
    }

    // 6. Injected numeric error: the guardrail catches the model's difference.
    {
        let fx = setup();
        let flags = flagged(&fx.vault, SDIC);
        let ok = flags.contains(&"1652".to_string());
        push(
            "injected numeric error",
            "1652万 model-computed difference flagged",
            format!("{flags:?}"),
            ok,
        );
    }

    let mut lines = vec![
        "# Experiment §2.4c — six-scenario replay".into(),
        String::new(),
        "Each scenario ran against a fresh mock service over real HTTP.".into(),
        String::new(),
        "| Scenario | Expected | Observed | Result |".into(),
        "|---|---|---|---|".into(),
    ];
    for row in &rows {
        lines.push(format!("| {} | {} | {} | {} |", row[0], row[1], row[2], row[3]));
    }
    let failed = rows.iter().filter(|r| r[3] == "FAIL").count();
    lines.push(String::new());
    lines.push(format!("Passed {}/{} scenarios.", rows.len() - failed, rows.len()));
    std::fs::write(
        format!("{}/../../eval/exp-2-4c-results.md", env!("CARGO_MANIFEST_DIR")),
        lines.join("\n") + "\n",
    )
    .expect("write results");

    assert_eq!(failed, 0, "a §2.4c scenario failed");
    assert_eq!(rows.len(), 6);
}
