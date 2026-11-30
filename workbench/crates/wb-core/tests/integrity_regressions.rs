use std::path::Path;

use wb_core::guardrail::{check, EvidenceInputs, GuardrailConfig};
use wb_core::model::{BriefSections, CalcValues, FactList, Frontmatter};
use wb_core::structural;
use wb_core::vault::{parse_brief_str, render_brief_md, SectionKind, Vault};

fn sample(fm: &Frontmatter, inference: &str) -> String {
    render_brief_md(
        fm,
        "测试简报",
        &BriefSections {
            fact: FactList(vec!["原文：https://example.test/a.pdf".into()]),
            calculation: CalcValues(Default::default()),
            inference: inference.into(),
            check: "ok".into(),
        },
    )
}

#[test]
fn vault_writes_cannot_escape_the_root() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("vault");
    let outside = tmp.path().join("outside.md");
    let vault = Vault::new(&root);

    assert!(vault.write_brief_at("../outside.md", "bad").is_err());
    assert!(!outside.exists(), "relative traversal escaped the vault");

    let absolute_stem = outside.with_extension("").to_string_lossy().into_owned();
    assert!(vault.write_brief("bad", &absolute_stem, "2026-01-01").is_err());
    assert!(!outside.exists(), "absolute task id escaped the vault");
}

#[test]
fn frontmatter_roundtrip_escapes_quotes_and_newlines() {
    let mut fm = Frontmatter {
        task_id: "RT-safe".into(),
        trace_id: "PR-safe".into(),
        event_ref: "EV-safe".into(),
        object_id: "S1".into(),
        object_version: "v1".into(),
        period: "2026Q3".into(),
        workflow_version: "wf".into(),
        status: "已通过".into(),
        review_comment: "first line\nstatus: 待审核\n\"quoted\"".into(),
        reviewer: "a\"b".into(),
        created_at: "2026-11-01T00:00:00".into(),
        data_cutoff: "2026-11-01T00:00:00".into(),
        source_version: "src".into(),
    };
    let md = sample(&fm, "正文");
    let parsed = parse_brief_str(&md, Path::new("x.md")).unwrap();
    assert_eq!(parsed.frontmatter, fm);

    fm.task_id = "RT-safe".into();
    assert_eq!(parsed.frontmatter.status, "已通过");
}

#[test]
fn unknown_heading_inside_inference_is_preserved() {
    let fm = Frontmatter {
        task_id: "RT-safe".into(),
        ..Default::default()
    };
    let md = sample(&fm, "安全内容\n## 备注\n这里藏有 999999 万元");
    let parsed = parse_brief_str(&md, Path::new("x.md")).unwrap();
    let inference = parsed.section(SectionKind::Inference).unwrap();
    assert!(inference.body.contains("## 备注"), "{:?}", inference.body);
    assert!(inference.body.contains("999999"), "{:?}", inference.body);
}

#[test]
fn library_excludes_preserved_versions() {
    let tmp = tempfile::tempdir().unwrap();
    let vault = Vault::new(tmp.path());
    let fm = Frontmatter {
        task_id: "RT-1".into(),
        ..Default::default()
    };
    let md = sample(&fm, "v2");
    vault.write_brief_at("research/2026-11/RT-1.md", &md).unwrap();
    vault
        .write_brief_at("research/2026-11/RT-1.v1.md", &md)
        .unwrap();
    assert_eq!(vault.list_briefs().len(), 1);
    assert_eq!(vault.search("").len(), 1);
}

#[test]
fn guardrail_scans_leading_dot_decimals_and_scientific_notation() {
    let cfg = GuardrailConfig::default();

    let leading = EvidenceInputs {
        metrics: vec![5.0],
        ..Default::default()
    };
    let g = check(".5%", &build_evidence(&leading), &cfg);
    assert!(!g.ok(), ".5% must not be mistaken for 5%: {:?}", g.spans);

    let scientific = EvidenceInputs {
        metrics: vec![1.0],
        ..Default::default()
    };
    let g = check("1e3万元", &build_evidence(&scientific), &cfg);
    assert!(!g.ok(), "1e3 must be scanned as 1000: {:?}", g.spans);
}

fn build_evidence(inputs: &EvidenceInputs) -> Vec<f64> {
    wb_core::guardrail::build_evidence_numbers(inputs)
}

#[test]
fn structural_zero_denominator_is_not_clean() {
    let calc = serde_json::json!({"revenue": 0.0, "net_profit": 1.0, "net_margin_pct": 5.0});
    let map: std::collections::BTreeMap<String, serde_json::Value> =
        calc.as_object().unwrap().iter().map(|(k, v)| (k.clone(), v.clone())).collect();
    let report = structural::check(&map, &GuardrailConfig::default());
    assert!(!report.ok(), "undefined margin must be reported");
}
