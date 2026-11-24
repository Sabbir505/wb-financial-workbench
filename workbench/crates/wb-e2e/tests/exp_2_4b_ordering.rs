//! Experiment §2.4b — quadrant ordering vs linear FIFO on review-cycle time.
//!
//! No human subjects. The queue, flags and timestamps come from real fixtures;
//! service time is a declared simulation assumption (one second per numeric
//! claim in INFERENCE). The comparison is therefore about ordering policy,
//! not about measured human review speed.
//!
//! Run: cargo test --offline -p wb-e2e --test exp_2_4b_ordering -- --nocapture

use std::time::Duration;
use wb_core::guardrail::{build_evidence_numbers, check, EvidenceInputs};
use wb_core::state::{order_queue, priority_for, OrderKey, SortMode};
use wb_core::vault::{SectionKind, Vault};
use wb_core::research::{ApprovalPolicy, ResearchClient};
use wb_mock::{MockConfig, MockServer};

const NOW: &str = "2026-11-24T00:00:00";

struct Fixture {
    _tmp: tempfile::TempDir,
    _server: MockServer,
    client: ResearchClient,
    vault: Vault,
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
    let vault = Vault::new(tmp.path().join("vault"));
    Fixture { _tmp: tmp, _server: server, client, vault }
}

/// The same value-only guardrail the app's triage uses for priority.
fn brief_signal(vault: &Vault, task_id: &str) -> Option<(bool, usize)> {
    let brief = vault.read_brief(task_id)?;
    let inference = brief.section(SectionKind::Inference)?.body.clone();
    if inference.trim().is_empty() {
        return None;
    }
    let mut inputs = EvidenceInputs::default();
    inputs.metrics.extend(brief.calc_values().values().copied());
    if let Some(f) = brief.section(SectionKind::Fact) {
        inputs.free_texts.push(f.body.clone());
    }
    let g = check(&inference, &build_evidence_numbers(&inputs), &Default::default());
    Some((!g.ok(), g.spans.len()))
}

#[test]
fn experiment_2_4b_quadrant_vs_fifo() {
    let fx = setup();
    let now = chrono::NaiveDateTime::parse_from_str(NOW, "%Y-%m-%dT%H:%M:%S").unwrap();
    let queue = fx.client.list_pending(None).expect("queue");
    assert!(queue.len() >= 5, "fixture queue too small: {}", queue.len());

    let mut keys = Vec::new();
    let mut details: Vec<(String, bool, usize)> = Vec::new();
    for t in &queue {
        let Some((flagged, claims)) = brief_signal(&fx.vault, &t.task_id) else {
            continue; // no INFERENCE: not reviewable, excluded from this experiment
        };
        assert!(claims > 0, "{}: no numeric claims", t.task_id);
        keys.push(OrderKey {
            task_id: t.task_id.clone(),
            priority: priority_for(flagged, &t.updated_at, &now),
            created_at: t.created_at.clone(),
        });
        details.push((t.task_id.clone(), flagged, claims));
    }
    assert!(keys.len() >= 4, "too few reviewable tasks: {}", keys.len());

    let fifo = order_queue(&keys, SortMode::Fifo);
    let quadrant = order_queue(&keys, SortMode::Quadrant);
    assert_eq!(fifo.len(), quadrant.len(), "both modes must order the same tasks");
    assert_ne!(fifo, quadrant, "the experiment needs the two policies to disagree");

    let detail_map: std::collections::BTreeMap<String, (bool, usize)> = details
        .into_iter()
        .map(|(id, flagged, claims)| (id, (flagged, claims)))
        .collect();
    let mut lines = vec![
        "# Experiment §2.4b — quadrant vs FIFO".into(),
        String::new(),
        format!("Queue: {} reviewable fixtures of {} listed tasks. Fixed `now` = {NOW}.", keys.len(), queue.len()),
        "Service time = 1 second per numeric claim in INFERENCE (declared".into(),
        "simulation assumption, not measured human review time).".into(),
        String::new(),
        "| Mode | Mean cycle (s) | Flagged mean cycle (s) | Unflagged mean cycle (s) |".into(),
        "|---|---:|---:|---:|".into(),
    ];

    for mode in [SortMode::Fifo, SortMode::Quadrant] {
        let order = if mode == SortMode::Fifo { &fifo } else { &quadrant };
        let mut elapsed = 0usize;
        let mut cycles: Vec<(String, usize, bool)> = Vec::new();
        for id in order {
            let (flagged, claims) = detail_map[id];
            elapsed += claims;
            cycles.push((id.clone(), elapsed, flagged));
        }
        let mean = |xs: &[usize]| -> f64 {
            if xs.is_empty() { 0.0 } else { xs.iter().sum::<usize>() as f64 / xs.len() as f64 }
        };
        let all: Vec<usize> = cycles.iter().map(|(_, c, _)| *c).collect();
        let flagged: Vec<usize> = cycles.iter().filter(|(_, _, f)| *f).map(|(_, c, _)| *c).collect();
        let clean: Vec<usize> = cycles.iter().filter(|(_, _, f)| !*f).map(|(_, c, _)| *c).collect();
        lines.push(format!(
            "| {} | {:.2} | {:.2} | {:.2} |",
            mode.as_str(), mean(&all), mean(&flagged), mean(&clean)
        ));
        lines.push(String::new());
        lines.push(format!("#### {} order", mode.as_str()));
        lines.push(String::new());
        lines.push("| Rank | Task | Priority | Flagged | Claims | Completion (s) |".into());
        lines.push("|---:|---|---|---|---:|---:|".into());
        for (rank, (id, completion, flagged)) in cycles.iter().enumerate() {
            let key = keys.iter().find(|k| &k.task_id == id).unwrap();
            lines.push(format!(
                "| {} | {} | {} | {} | {} | {} |",
                rank + 1, id, key.priority.code(), flagged, detail_map[id].1, completion
            ));
        }
        lines.push(String::new());
        println!("{}: total simulated completion {}s", mode.as_str(), elapsed);
    }

    lines.push(
        "Interpretation: this is a deterministic ordering comparison on a fixed\n\
         snapshot. It shows which policy moves flagged briefs forward and what\n\
         that costs the rest of the queue. It is not evidence about real review\n\
         time or reviewer behaviour."
            .into(),
    );
    std::fs::write(
        format!("{}/../../eval/exp-2-4b-results.md", env!("CARGO_MANIFEST_DIR")),
        lines.join("\n") + "\n",
    )
    .expect("write results");
}
