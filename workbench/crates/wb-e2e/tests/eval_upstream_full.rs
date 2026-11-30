//! Score the full 66-brief upstream package with the workbench checker.
//!
//! Only the 16 `llm_written` briefs contain numeric claims. The 50
//! `explicit_blank` briefs are asserted to have none. Both frozen input shapes
//! are accepted. The full package has 7 `.evidence.json` packs and 59 bundles;
//! the 16 scored briefs use 6 evidence packs and 10 bundles, and all 16 supply
//! deterministic metrics plus announcement summary/excerpt text.
//!
//! Run: cargo test --offline -p wb-e2e --test eval_upstream_full -- --nocapture

use std::collections::BTreeMap;
use serde_json::Value;
use wb_core::binding::{extract_cues, facts_from_sources, BindingVerdict, FactSources, Period, Unit};
use wb_core::guardrail::{check_with_facts, GuardrailConfig};
use wb_core::model::Evidence;
use wb_core::vault::{parse_brief, SectionKind};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../");

fn str_field(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

fn verdict_str(v: &BindingVerdict) -> &'static str {
    match v {
        BindingVerdict::Supported => "supported",
        BindingVerdict::ValueOnly => "value-only",
        BindingVerdict::Mismatch { .. } => "mismatch",
        BindingVerdict::Unsupported => "unsupported",
    }
}

fn csv_field(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn score_full_upstream_package() {
    let pkg = format!("{ROOT}report(1)/report");
    let manifest: Value = serde_json::from_str(
        &std::fs::read_to_string(format!("{pkg}/manifest_full.json")).expect("manifest"),
    )
    .expect("manifest JSON");
    let tasks = manifest["tasks"].as_array().expect("tasks");
    let written: Vec<&Value> = tasks
        .iter()
        .filter(|t| t["inference_mode"].as_str() == Some("llm_written"))
        .collect();
    let blank: Vec<&Value> = tasks
        .iter()
        .filter(|t| t["inference_mode"].as_str() == Some("explicit_blank"))
        .collect();
    assert_eq!(written.len(), 16, "expected 16 llm_written briefs");
    assert_eq!(blank.len(), 50, "expected 50 explicit_blank briefs");

    // The no-fabrication path must contain no numeric claims.
    for t in &blank {
        let id = str_field(t, "task_id");
        let brief = parse_brief(std::path::Path::new(&format!("{pkg}/briefs/{id}.brief.md")))
            .unwrap_or_else(|e| panic!("{id}: {e}"));
        let inference = brief
            .section(SectionKind::Inference)
            .map(|s| s.body.as_str())
            .unwrap_or("");
        assert!(
            extract_cues(inference, Period::unknown()).is_empty(),
            "{id}: explicit_blank brief has numeric claims"
        );
    }

    let cfg = GuardrailConfig::default();
    let mut report: Vec<String> = Vec::new();
    report.push("# Full upstream package — checker vs supervisor validator".into());
    report.push(String::new());
    report.push("Scored 2026-11-24 from `report(1)/report/`. 16 llm_written briefs scored;".into());
    report.push("50 explicit_blank briefs asserted to carry no numeric claims.".into());
    report.push("Facts come from the frozen inputs only; CALC is never passed in.".into());
    report.push(String::new());
    report.push("| Task | Status | Claims | Our flags | Supervisor flags | Missing | Extra |".into());
    report.push("|---|---|---:|---:|---:|---|---|".into());

    let mut csv: Vec<String> = Vec::new();
    csv.push(
        "task_id,claim_raw,claim_value,checker_flag,binding,supervisor_flag,hint".into(),
    );

    let mut total_claims = 0usize;
    let mut our_flags = 0usize;
    let mut supervisor_flags = 0usize;
    let mut agreed = 0usize;
    let mut mismatched_tasks = 0usize;

    for t in &written {
        let id = str_field(t, "task_id");
        let status = str_field(t, "status");
        let brief = parse_brief(std::path::Path::new(&format!("{pkg}/briefs/{id}.brief.md")))
            .unwrap_or_else(|e| panic!("{id}: brief: {e}"));
        let inference = brief
            .section(SectionKind::Inference)
            .map(|s| s.body.as_str())
            .unwrap_or("");

        let evidence_path = format!("{pkg}/evidence/{id}.evidence.json");
        let pack: Value = if std::path::Path::new(&evidence_path).exists() {
            serde_json::from_str(&std::fs::read_to_string(&evidence_path).unwrap())
                .unwrap_or_else(|e| panic!("{id}: evidence JSON: {e}"))
        } else {
            let bundle_path = format!("{pkg}/evidence/{id}.bundle.json");
            serde_json::from_str(&std::fs::read_to_string(&bundle_path).unwrap())
                .unwrap_or_else(|e| panic!("{id}: bundle JSON: {e}"))
        };

        let mut metrics = BTreeMap::new();
        if let Some(obj) = pack["deterministic_metrics"].as_object() {
            for (k, v) in obj {
                if v.as_f64().is_some() {
                    metrics.insert(k.clone(), v.clone());
                }
            }
        }
        let summary = str_field(&pack["announcement"], "summary");
        let excerpt = pack["evidence"]
            .get(0)
            .map(|e| str_field(e, "excerpt"))
            .unwrap_or_default();
        let ev = Evidence {
            event_id: str_field(&pack["announcement"], "event_id"),
            excerpt,
            ..Default::default()
        };
        let facts = facts_from_sources(FactSources {
            metrics: Some(&metrics),
            metric_unit: "亿元",
            summary: Some(&summary),
            evidence: Some(&ev),
            ..Default::default()
        });
        let g = check_with_facts(inference, &facts, &cfg);

        let cues = extract_cues(inference, Period::unknown());
        let normalised: BTreeMap<usize, (f64, Unit)> = cues
            .iter()
            .map(|c| (c.start, (c.value, c.unit)))
            .collect();
        let in_manifest_unit = |value: f64, unit: Unit| -> f64 {
            if unit == Unit::Amount {
                value / 1e8
            } else {
                value
            }
        };

        let supervisor: Vec<f64> = t["violations"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .filter_map(|s| s.parse::<f64>().ok())
                    .collect()
            })
            .unwrap_or_default();
        let ours: Vec<f64> = g
            .violations
            .iter()
            .map(|v| {
                normalised
                    .get(&v.start)
                    .map(|(value, unit)| in_manifest_unit(*value, *unit))
                    .unwrap_or(v.value)
            })
            .collect();
        let missing: Vec<f64> = supervisor
            .iter()
            .copied()
            .filter(|s| !ours.iter().any(|o| near(*o, *s)))
            .collect();
        let extra: Vec<f64> = ours
            .iter()
            .copied()
            .filter(|o| !supervisor.iter().any(|s| near(*o, *s)))
            .collect();
        if missing.is_empty() && extra.is_empty() {
            agreed += 1;
        } else {
            mismatched_tasks += 1;
        }
        total_claims += g.spans.len();
        our_flags += g.violations.len();
        supervisor_flags += supervisor.len();

        report.push(format!(
            "| {} | {} | {} | {} | {} | {:?} | {:?} |",
            id,
            status,
            g.spans.len(),
            ours.len(),
            supervisor.len(),
            missing,
            extra
        ));

        for (span, binding) in g.spans.iter().zip(g.bindings.iter()) {
            let value = normalised
                .get(&span.start)
                .map(|(v, u)| in_manifest_unit(*v, *u))
                .unwrap_or(span.value);
            let sup = if supervisor.iter().any(|s| near(*s, value)) {
                "flag"
            } else {
                "pass"
            };
            csv.push(
                [
                    csv_field(&id),
                    csv_field(&span.raw),
                    format!("{value:.6}"),
                    csv_field(if span.ok { "pass" } else { "flag" }),
                    csv_field(verdict_str(&binding.verdict)),
                    csv_field(sup),
                    csv_field(&binding.hint),
                ]
                .join(","),
            );
        }
    }

    report.push(String::new());
    report.push("## Totals".into());
    report.push(String::new());
    report.push(format!("- Briefs scored: {}", written.len()));
    report.push(format!("- Numeric claims in INFERENCE: {total_claims}"));
    report.push(format!("- Our flags: {our_flags}"));
    report.push(format!("- Supervisor flags: {supervisor_flags}"));
    report.push(format!("- Tasks in full agreement: {agreed}/{}", written.len()));
    report.push(format!("- Tasks with any disagreement: {mismatched_tasks}"));
    report.push(String::new());
    report.push(
        "The supervisor's validator is set-membership only; this checker has a\n\
         binding layer and both-signed decline facts. Agreement is by normalised\n\
         value, not raw token. The 50 explicit_blank briefs are excluded from\n\
         detection-rate denominators: they contain no numeric claims."
            .into(),
    );

    std::fs::write(
        format!("{ROOT}workbench/eval/upstream-full-results.md"),
        report.join("\n") + "\n",
    )
    .expect("write report");
    std::fs::write(
        format!("{ROOT}workbench/eval/upstream-full-sheet.csv"),
        csv.join("\n") + "\n",
    )
    .expect("write sheet");
    println!("wrote full-package results: {total_claims} claims, {our_flags} our flags, {supervisor_flags} supervisor flags");
    println!("tasks in agreement: {agreed}/{}, disagreements: {mismatched_tasks}", written.len());

    assert!(total_claims > 0, "no numeric claims found");
}
