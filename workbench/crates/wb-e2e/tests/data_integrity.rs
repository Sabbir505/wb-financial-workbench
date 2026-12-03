use std::time::Duration;

use wb_core::model::{ReviewRequest, Verdict};
use wb_core::research::{ApprovalPolicy, ResearchClient, ResearchError};
use wb_core::vault::{SectionKind, Vault};
use wb_mock::{MockConfig, MockServer};

const SDIC: &str = "RT-PR-EV-20261029-1225636931-S300806";
const FENGHUA: &str = "RT-PR-EV-20261024-1225621037-S000636";
const REVISE: &str = "RT-PR-EV-20261029-1225636631-S603681";
const JIEMEI: &str = "RT-PR-EV-20261026-1225619948-S002859";
const CLEAN_REVISION: &str = "经营变化：前三季营收19.31亿元（+10.29%），归母净利润0.31亿元（-61.27%），净利率1.62%。\n风险点：盈利大幅回落，扣非净利润669.78万元，盈利质量承压。";

fn api_mock_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../vendor/api_mock")
}

fn copy_dir(src: &std::path::Path, dst: &std::path::Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let target = dst.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn make_client(server: &MockServer) -> ResearchClient {
    ResearchClient::new(
        format!("{}/api", server.base_url),
        format!("{}/mcp", server.base_url),
        Duration::from_secs(5),
        ApprovalPolicy::RequireApproval,
    )
}

fn request(task_id: &str, verdict: Verdict, key: &str, revised: Option<&str>) -> ReviewRequest {
    ReviewRequest {
        task_id: task_id.into(),
        verdict,
        comment: Some("audit test".into()),
        reviewer: "张研".into(),
        idempotency_key: key.into(),
        revised_sections: revised.map(|text| {
            [("inference".to_string(), text.to_string())]
                .into_iter()
                .collect()
        }),
    }
}

fn fixture() -> (
    tempfile::TempDir,
    MockConfig,
    MockServer,
    ResearchClient,
    Vault,
) {
    let tmp = tempfile::tempdir().unwrap();
    let cfg = MockConfig::new(api_mock_dir(), tmp.path().join("vault"));
    let server = MockServer::spawn(cfg.clone()).unwrap();
    let client = make_client(&server);
    let vault = Vault::new(tmp.path().join("vault"));
    (tmp, cfg, server, client, vault)
}

#[test]
fn financial_routes_serve_metrics_and_reports() {
    let (_tmp, _cfg, _server, client, _vault) = fixture();

    let indicators = client.get_financial_indicators("S300806").unwrap();
    assert_eq!(indicators.object_id, "S300806");
    assert_eq!(indicators.period, "2026Q4");
    assert!(indicators.metrics.contains_key("net_profit"));
    assert!(indicators.metrics.contains_key("deducted_lte"));

    let reports = client.get_financial_reports("S300806").unwrap();
    assert_eq!(reports.len(), 1);
    assert!(!reports[0].title.is_empty());
    assert!(reports[0].source_url.contains("cninfo"));

    match client.get_financial_indicators("S000000") {
        Err(ResearchError::NotFound(_)) => {}
        other => panic!("expected a typed 404, got {other:?}"),
    }
}

#[test]
fn revise_rejects_a_new_untraceable_number() {
    let (_tmp, _cfg, _server, client, vault) = fixture();
    let before = vault.read_brief(REVISE).unwrap();
    let req = request(
        REVISE,
        Verdict::ApproveAsRevised,
        "bad-revision",
        Some("归母净利润9999亿元"),
    );
    match client.submit_review(&req, true) {
        Err(ResearchError::BadRequest(message)) => assert!(message.contains("9999"), "{message}"),
        other => panic!("invented revision must be rejected, got {other:?}"),
    }
    assert_eq!(client.get_task(REVISE).unwrap().status, "WAITING_REVIEW");
    assert_eq!(
        format!("{:?}", vault.read_brief(REVISE).unwrap().sections),
        format!("{:?}", before.sections)
    );
}

#[test]
fn approve_and_reject_update_the_canonical_vault() {
    let (_tmp, _cfg, _server, client, vault) = fixture();
    client
        .submit_review(&request(SDIC, Verdict::Approve, "approve", None), true)
        .unwrap();
    let approved = vault.read_brief(SDIC).unwrap();
    assert_eq!(approved.frontmatter.status, "已通过");
    assert_eq!(approved.frontmatter.reviewer, "张研");
    assert_eq!(approved.frontmatter.review_comment, "audit test");

    client
        .submit_review(&request(FENGHUA, Verdict::Reject, "reject", None), true)
        .unwrap();
    let rejected = vault.read_brief(FENGHUA).unwrap();
    assert_eq!(rejected.frontmatter.status, "已驳回");
    assert_eq!(rejected.frontmatter.reviewer, "张研");
}

#[test]
fn revision_preserves_non_numeric_calculation_values() {
    let (_tmp, _cfg, _server, client, vault) = fixture();
    client
        .submit_review(
            &request(
                REVISE,
                Verdict::ApproveAsRevised,
                "clean",
                Some(CLEAN_REVISION),
            ),
            true,
        )
        .unwrap();
    let revised = vault.read_brief(REVISE).unwrap();
    assert_eq!(
        revised.calc_values_raw().0.get("deducted_lte"),
        Some(&serde_json::json!(true))
    );
    assert_eq!(
        revised.section(SectionKind::Inference).unwrap().body.trim(),
        CLEAN_REVISION
    );
}

#[test]
fn idempotency_is_task_scoped_and_payload_checked() {
    let (_tmp, _cfg, _server, client, _vault) = fixture();
    let first = client
        .submit_review(&request(SDIC, Verdict::Approve, "shared", None), true)
        .unwrap();
    let second = client
        .submit_review(&request(FENGHUA, Verdict::Approve, "shared", None), true)
        .unwrap();
    assert_ne!(
        first.review_id, second.review_id,
        "another task must not reuse the first receipt"
    );

    let changed = request(FENGHUA, Verdict::Reject, "shared", None);
    assert!(matches!(
        client.submit_review(&changed, true),
        Err(ResearchError::Conflict { .. })
    ));
}

#[test]
fn missing_reviewer_or_idempotency_key_is_rejected() {
    let (_tmp, _cfg, _server, client, _vault) = fixture();
    let mut no_reviewer = request(SDIC, Verdict::Approve, "key", None);
    no_reviewer.reviewer.clear();
    assert!(matches!(
        client.submit_review(&no_reviewer, true),
        Err(ResearchError::BadRequest(_))
    ));

    let no_key = request(FENGHUA, Verdict::Approve, "", None);
    assert!(matches!(
        client.submit_review(&no_key, true),
        Err(ResearchError::BadRequest(_))
    ));
}

#[test]
fn mock_evidence_is_independent_of_brief_calculation() {
    let (_tmp, _cfg, _server, client, _vault) = fixture();
    let evidence = client.get_evidence(FENGHUA).unwrap();
    assert!(
        evidence.excerpt.contains("营业收入57.99亿元"),
        "{}",
        evidence.excerpt
    );
    assert!(
        !evidence.excerpt.contains("revenue 57.99"),
        "evidence was synthesized from CALC: {}",
        evidence.excerpt
    );
}

#[test]
fn context_exposes_transmission_owner_and_subject() {
    let tmp = tempfile::tempdir().unwrap();
    let mock_dir = tmp.path().join("api_mock");
    copy_dir(&api_mock_dir(), &mock_dir);

    let task_path = mock_dir.join("analysis_task.jiemei.json");
    let mut task: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&task_path).unwrap()).unwrap();
    task["object_name"] = serde_json::json!("激智科技");
    std::fs::write(&task_path, serde_json::to_string_pretty(&task).unwrap()).unwrap();
    std::fs::write(
        mock_dir.join("transmission_metadata.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            JIEMEI: {
                "arm": "transmission",
                "announcement_company": "洁美科技",
                "announcement_company_id": "S002859"
            }
        }))
        .unwrap(),
    )
    .unwrap();

    let cfg = MockConfig::new(&mock_dir, tmp.path().join("vault"));
    let server = MockServer::spawn(cfg).unwrap();
    let client = make_client(&server);
    let context = client.get_context(JIEMEI).expect("transmission context");
    assert_eq!(context.arm, Some(wb_core::model::ResearchArm::Transmission));
    assert_eq!(context.company.name, "激智科技");
    assert_eq!(
        context
            .announcement_company
            .as_ref()
            .map(|c| c.name.as_str()),
        Some("洁美科技")
    );

    let vault = Vault::new(server.vault_root());
    let brief = vault.read_brief(JIEMEI).expect("transmission brief");
    assert!(brief.title.contains("传导观察简报"));
    assert!(brief.title.contains("传导自：洁美科技"));
}

#[test]
fn restart_reconciles_reviewed_vault_state() {
    let (_tmp, cfg, server, client, _vault) = fixture();
    client
        .submit_review(
            &request(
                REVISE,
                Verdict::ApproveAsRevised,
                "restart",
                Some(CLEAN_REVISION),
            ),
            true,
        )
        .unwrap();
    server.stop();
    std::thread::sleep(Duration::from_millis(300));
    let restarted = MockServer::spawn(cfg).unwrap();
    let detail = make_client(&restarted).get_task(REVISE).unwrap();
    assert_eq!(detail.status, "SUCCEEDED");
    assert_eq!(detail.brief_version, Some(2));
    assert_eq!(detail.sections.inference.trim(), CLEAN_REVISION);
}
