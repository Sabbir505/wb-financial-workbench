//! Score the supervisor's real upstream briefs with the workbench checker.
//!
//! Source: `report/report/` — 7 model-written Chinese briefs, 7 frozen evidence
//! packs, and the supervisor's manifest. Only the INFERENCE section is checked,
//! and the fact set is built from upstream metrics + announcement text only:
//! the brief's own CALCULATION section is never passed to the checker.
//!
//! Run: cargo test --offline -p wb-e2e --test eval_upstream -- --nocapture

use std::collections::{BTreeMap, BTreeSet};
use serde_json::Value;
use wb_core::binding::{
    extract_cues, facts_from_sources, BindingVerdict, FactSources, Period, Unit,
};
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

fn cell(s: &str) -> String {
    s.replace('|', "\\|").replace('\n', " ")
}

fn csv_field(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn score_upstream_briefs_against_frozen_packs() {
    let brief_dir = format!("{ROOT}report/report/briefs");
    let evidence_dir = format!("{ROOT}report/report/evidence");
    let manifest_path = format!("{ROOT}report/report/manifest_en.json");
    let out_path = format!("{ROOT}workbench/eval/upstream-pilot-results.md");
    let csv_path = format!("{ROOT}workbench/eval/upstream-adjudication-sheet.csv");

    let manifest: Value =
        serde_json::from_str(&std::fs::read_to_string(&manifest_path).expect("manifest"))
            .expect("manifest JSON");
    let mut teacher: BTreeMap<String, (String, Vec<f64>)> = BTreeMap::new();
    for t in manifest["tasks"].as_array().expect("tasks") {
        let id = str_field(t, "task_id");
        let status = str_field(t, "status");
        let violations = t["guardrail_violations"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .filter_map(|s| s.parse::<f64>().ok())
                    .collect()
            })
            .unwrap_or_default();
        teacher.insert(id, (status, violations));
    }

    let mut brief_paths: Vec<_> = std::fs::read_dir(&brief_dir)
        .expect("briefs dir")
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    brief_paths.sort();

    let cfg = GuardrailConfig::default();
    let mut csv: Vec<String> = Vec::new();
    csv.push(
        "task_id,company,claim_raw,claim_value,evidence_value,checker_value_verdict,\
         checker_binding_verdict,checker_binding_hint,supervisor_value_verdict,\
         independent_value_label,independent_binding_label,reason_code,adjudicator,notes"
            .into(),
    );
    let mut lines: Vec<String> = Vec::new();
    lines.push("# Upstream brief pilot — workbench checker vs supervisor validator".into());
    lines.push(String::new());
    lines.push("Scored 2026-11-23. Source: `report/report/` (upstream agent output).".into());
    lines.push("INFERENCE section only. Fact set = upstream deterministic metrics +".into());
    lines.push("announcement summary + frozen evidence excerpt; the brief's CALC".into());
    lines.push("section is never passed to the checker.".into());
    lines.push(String::new());
    lines.push("| Task | Company | Teacher status | Teacher flags | Our flags | Agreement |".into());
    lines.push("|---|---|---|---|---|---|".into());

    let mut total_claims = 0usize;
    let mut total_our_flags = 0usize;
    let mut total_teacher_flags = 0usize;
    let mut total_binding_mismatch = 0usize;

    for path in &brief_paths {
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let task_id = stem.trim_end_matches(".brief").to_string();
        let brief = parse_brief(path).unwrap_or_else(|e| panic!("{task_id}: parse brief: {e}"));
        let inference = brief
            .section(SectionKind::Inference)
            .map(|s| s.body.as_str())
            .unwrap_or("");

        let pack: Value = serde_json::from_str(
            &std::fs::read_to_string(format!("{evidence_dir}/{task_id}.evidence.json"))
                .unwrap_or_else(|e| panic!("{task_id}: evidence file: {e}")),
        )
        .unwrap_or_else(|e| panic!("{task_id}: evidence JSON: {e}"));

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

        // Binding cues normalise amounts to yuan; the supervisor's manifest
        // records 亿元. Convert to the manifest's unit for comparison.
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
        let norm_of = |v: &wb_core::guardrail::Violation| -> f64 {
            normalised
                .get(&v.start)
                .map(|(value, unit)| in_manifest_unit(*value, *unit))
                .unwrap_or(v.value)
        };
        let our_values: BTreeSet<String> = g
            .violations
            .iter()
            .map(|v| format!("{:.6}", norm_of(v)))
            .collect();
        let teacher_values: Vec<f64> = teacher
            .get(&task_id)
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        let teacher_strings: Vec<String> = teacher_values
            .iter()
            .map(|v| format!("{:.6}", v))
            .collect();

        let missed: Vec<f64> = teacher_values
            .iter()
            .copied()
            .filter(|t| !g.violations.iter().any(|v| near(norm_of(v), *t)))
            .collect();
        let extra: Vec<f64> = g
            .violations
            .iter()
            .map(norm_of)
            .filter(|v| !teacher_values.iter().any(|t| near(*v, *t)))
            .collect();
        let agreement = if missed.is_empty() && extra.is_empty() {
            "full".to_string()
        } else {
            format!("missed={:?}, extra={:?}", missed, extra)
        };
        let (status, _) = teacher.get(&task_id).cloned().unwrap_or_default();
        let company = str_field(&pack, "company_name");

        total_claims += g.spans.len();
        total_our_flags += g.violations.len();
        total_teacher_flags += teacher_values.len();
        total_binding_mismatch += g.binding_mismatch_count();

        lines.push(format!(
            "| {} | {} | {} | {} | {} | {} |",
            task_id,
            company,
            status,
            cell(&format!("{:?}", teacher_strings)),
            cell(&format!("{:?}", our_values)),
            cell(&agreement)
        ));

        lines.push(String::new());
        lines.push(format!("#### {task_id} — {company}"));
        lines.push(String::new());
        if g.spans.is_empty() {
            lines.push("No numeric claims in INFERENCE.".into());
        } else {
            lines.push("| Claim | Value (亿元/%) | Value verdict | Binding |".into());
            lines.push("|---|---:|---|---|".into());
            for (span, binding) in g.spans.iter().zip(g.bindings.iter()) {
                lines.push(format!(
                    "| {} | {:.6} | {} | {} |",
                    cell(&span.raw),
                    normalised
                        .get(&span.start)
                        .map(|(value, unit)| in_manifest_unit(*value, *unit))
                        .unwrap_or(span.value),
                    if span.ok { "pass" } else { "FLAG" },
                    verdict_str(&binding.verdict)
                ));

                let claim_value = normalised
                    .get(&span.start)
                    .map(|(value, unit)| in_manifest_unit(*value, *unit))
                    .unwrap_or(span.value);
                let evidence_value = binding
                    .fact
                    .as_ref()
                    .map(|f| {
                        let v = if f.unit == Unit::Amount {
                            f.value / 1e8
                        } else {
                            f.value
                        };
                        format!("{v:.6}")
                    })
                    .unwrap_or_default();
                let supervisor_verdict = if teacher_values
                    .iter()
                    .any(|t| near(claim_value, *t))
                {
                    "flag"
                } else {
                    "pass"
                };
                csv.push(
                    [
                        csv_field(&task_id),
                        csv_field(&company),
                        csv_field(&span.raw),
                        format!("{claim_value:.6}"),
                        csv_field(&evidence_value),
                        csv_field(if span.ok { "pass" } else { "flag" }),
                        csv_field(verdict_str(&binding.verdict)),
                        csv_field(&binding.hint),
                        csv_field(supervisor_verdict),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                        String::new(),
                    ]
                    .join(","),
                );
            }
        }
        lines.push(String::new());

        println!(
            "{task_id}: {company} | claims={} our_flags={} teacher_flags={} mismatch={} agreement={}",
            g.spans.len(),
            g.violations.len(),
            teacher_values.len(),
            g.binding_mismatch_count(),
            agreement
        );
    }

    lines.push("## Totals".into());
    lines.push(String::new());
    lines.push(format!("- Briefs scored: {}", brief_paths.len()));
    lines.push(format!("- Numeric claims in INFERENCE: {total_claims}"));
    lines.push(format!("- Our red flags: {total_our_flags}"));
    lines.push(format!("- Supervisor's red flags: {total_teacher_flags}"));
    lines.push(format!("- Advisory binding mismatches: {total_binding_mismatch}"));
    lines.push(String::new());
    lines.push(
        "Agreement is by numeric value, not raw token: the supervisor writes `0.1652`\n\
         where the brief writes `1652万元`. The supervisor's README calls the two\n\
         rejections 'false positives of a derivable kind'; under the workbench F4\n\
         contract they are true positives because a computed difference is not an\n\
         evidence number. This file records the verdicts, not that interpretation.\n\n\
         A decline-sign false positive found on 斯迪克 (`-127.02%` against\n\
         \"同比下降127.02%\") was fixed 2026-11-23: decline facts are now emitted\n\
         in both signed and unsigned form, so both model conventions bind."
            .into(),
    );

    std::fs::write(&out_path, lines.join("\n") + "\n").expect("write results");
    std::fs::write(&csv_path, csv.join("\n") + "\n").expect("write adjudication sheet");
    println!("wrote {out_path}");
    println!("wrote {csv_path}");

    assert_eq!(brief_paths.len(), 7, "expected 7 upstream briefs");
    assert_eq!(csv.len() - 1, total_claims, "one sheet row per numeric claim");
    assert!(total_claims > 0, "no numeric claims found in INFERENCE");
}
