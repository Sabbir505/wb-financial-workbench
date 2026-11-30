//! Evaluate the advisory direct/transmission entity frame over all 66 upstream
//! tasks, then run metadata-only mutants. Numeric acceptance is not involved.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;
use wb_core::binding::{facts_from_sources, FactSources};
use wb_core::guardrail::check_with_facts;
use wb_core::model::{Announcement, Company, ContextBundle, EntityRef, Evidence, ResearchArm};
use wb_core::transmission::{check_entity_frame, MetadataVerdict};

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../");

fn read_json(path: impl AsRef<Path>) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn pack_path(task_id: &str) -> std::path::PathBuf {
    let evidence = std::path::Path::new(ROOT)
        .join(format!("report(2)/report/evidence/{task_id}.evidence.json"));
    if evidence.exists() {
        evidence
    } else {
        std::path::Path::new(ROOT).join(format!("report(2)/report/evidence/{task_id}.bundle.json"))
    }
}

fn brief_title(task_id: &str) -> String {
    let path =
        std::path::Path::new(ROOT).join(format!("report(2)/report/briefs/{task_id}.brief.md"));
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .find_map(|line| line.strip_prefix("# ").map(str::to_string))
        .unwrap_or_default()
}

fn brief_inference(task_id: &str) -> String {
    let path =
        std::path::Path::new(ROOT).join(format!("report(2)/report/briefs/{task_id}.brief.md"));
    let mut out = Vec::new();
    let mut active = false;
    let text = std::fs::read_to_string(path).unwrap();
    for line in text.lines() {
        if line.starts_with("## ") {
            active = line.contains("推断") || line.contains("INFERENCE");
            continue;
        }
        if active && !line.trim().is_empty() {
            out.push(line);
        }
    }
    out.join("\n")
}

fn owner_name(title: &str) -> String {
    if let Some((name, _)) = title.split_once('：') {
        return name.trim().to_string();
    }
    if let Some(pos) = title.find("20") {
        let tail = &title[pos..];
        let year = tail.chars().take(4).all(|c| c.is_ascii_digit());
        if year && tail.chars().nth(4) == Some('年') {
            return title[..pos].trim().to_string();
        }
    }
    title.trim().to_string()
}

fn parse_arm(value: &str) -> ResearchArm {
    match value {
        "direct" => ResearchArm::Direct,
        "transmission" => ResearchArm::Transmission,
        _ => ResearchArm::Unknown,
    }
}

fn context_for(task: &Value, pack: &Value) -> ContextBundle {
    let arm = parse_arm(task["arm"].as_str().unwrap_or("unknown"));
    let subject = task["object_company"].as_str().unwrap_or_default();
    let owner = owner_name(task["announcement_company"].as_str().unwrap_or_default());
    let subject_id = pack["company"]["company_id"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    ContextBundle {
        task_id: task["task_id"].as_str().unwrap_or_default().to_string(),
        announcement: Announcement {
            title: task["announcement_company"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            ..Default::default()
        },
        company: Company {
            object_id: subject_id,
            name: subject.to_string(),
            ..Default::default()
        },
        arm: Some(arm),
        announcement_company: Some(EntityRef {
            id: None,
            name: owner,
        }),
        ..Default::default()
    }
}

fn reference_matches(context: &ContextBundle, pack: &Value) -> bool {
    let pack_subject = pack["company"]["name"].as_str().unwrap_or_default();
    let pack_owner = owner_name(pack["announcement"]["title"].as_str().unwrap_or_default());
    context.company.name == pack_subject
        && context
            .announcement_company
            .as_ref()
            .map(|c| c.name.as_str())
            == Some(pack_owner.as_str())
}

fn numeric_signature(_context: &ContextBundle, pack: &Value, inference: &str) -> String {
    let mut metrics = BTreeMap::new();
    if let Some(obj) = pack["deterministic_metrics"].as_object() {
        for (key, value) in obj {
            if value.as_f64().is_some() {
                metrics.insert(key.clone(), value.clone());
            }
        }
    }
    let summary = pack["announcement"]["summary"].as_str().unwrap_or_default();
    let excerpt = pack["evidence"][0]["excerpt"].as_str().unwrap_or_default();
    let evidence = Evidence {
        event_id: pack["announcement"]["event_id"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
        excerpt: excerpt.to_string(),
        ..Default::default()
    };
    let facts = facts_from_sources(FactSources {
        metrics: Some(&metrics),
        metric_unit: "亿元",
        summary: Some(summary),
        evidence: Some(&evidence),
        fact_text: None,
    });
    format!(
        "{:?}",
        check_with_facts(inference, &facts, &Default::default())
    )
}

fn disclosed_title(subject: &str, owner: &str) -> String {
    format!("{subject} 2026Q4 传导观察简报（传导自：{owner}）")
}

fn csv_field(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

#[test]
fn evaluate_transmission_metadata_and_mutants() {
    let manifest =
        read_json(std::path::Path::new(ROOT).join("report(2)/report/manifest_full.json"));
    let tasks = manifest["tasks"].as_array().expect("tasks");
    assert_eq!(tasks.len(), 66);

    let mut rows = Vec::new();
    let mut bases = Vec::new();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for task in tasks {
        let task_id = task["task_id"].as_str().unwrap();
        let pack = read_json(pack_path(task_id));
        assert_eq!(
            task["object_company"].as_str(),
            pack["company"]["name"].as_str(),
            "manifest subject differs from frozen pack: {task_id}"
        );
        assert_eq!(
            task["announcement_company"].as_str(),
            pack["announcement"]["title"].as_str(),
            "manifest owner differs from frozen pack: {task_id}"
        );
        let context = context_for(task, &pack);
        assert!(reference_matches(&context, &pack));
        let title = brief_title(task_id);
        let report = check_entity_frame(&context, &title);
        let verdict = format!("{:?}", report.verdict);
        *counts.entry(verdict.clone()).or_default() += 1;
        rows.push([
            task_id.to_string(),
            task["arm"].as_str().unwrap_or_default().to_string(),
            context.company.name.clone(),
            context
                .announcement_company
                .as_ref()
                .map(|c| c.name.clone())
                .unwrap_or_default(),
            verdict,
            report.reason.to_string(),
            title.clone(),
        ]);
        let inference = brief_inference(task_id);
        let signature = numeric_signature(&context, &pack, &inference);
        bases.push((task.clone(), pack, context, title, signature));
    }

    assert_eq!(counts.get("DirectConsistent"), Some(&27));
    assert_eq!(counts.get("TransmissionOpaque"), Some(&39));
    assert_eq!(counts.get("TransmissionDisclosed"), None);

    let mut mutant_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut mutant_failures = Vec::new();
    for (task, pack, base, title, base_signature) in &bases {
        let task_id = task["task_id"].as_str().unwrap();
        let arm = base.arm.unwrap_or(ResearchArm::Unknown);
        let subject = base.company.name.clone();
        let owner = base
            .announcement_company
            .as_ref()
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let inference = brief_inference(task_id);
        let mut cases: Vec<(&str, ContextBundle, String, MetadataVerdict)> = Vec::new();

        let mut no_arm = base.clone();
        no_arm.arm = None;
        cases.push(("omit_arm", no_arm, title.clone(), MetadataVerdict::Unknown));

        let mut no_owner = base.clone();
        no_owner.announcement_company = None;
        cases.push((
            "omit_owner",
            no_owner,
            title.clone(),
            MetadataVerdict::Unknown,
        ));

        match arm {
            ResearchArm::Direct => {
                let mut wrong_arm = base.clone();
                wrong_arm.arm = Some(ResearchArm::Transmission);
                cases.push((
                    "direct_marked_transmission",
                    wrong_arm,
                    title.clone(),
                    MetadataVerdict::MetadataConflict,
                ));
            }
            ResearchArm::Transmission => {
                let mut wrong_arm = base.clone();
                wrong_arm.arm = Some(ResearchArm::Direct);
                cases.push((
                    "transmission_marked_direct",
                    wrong_arm,
                    title.clone(),
                    MetadataVerdict::MetadataConflict,
                ));

                let disclosed = disclosed_title(&subject, &owner);
                cases.push((
                    "disclosed_control",
                    base.clone(),
                    disclosed.clone(),
                    MetadataVerdict::TransmissionDisclosed,
                ));
                cases.push((
                    "remove_disclosure",
                    base.clone(),
                    format!("{subject} 2026Q4 财报研究简报"),
                    MetadataVerdict::TransmissionOpaque,
                ));
                cases.push((
                    "wrong_source_in_title",
                    base.clone(),
                    format!("{subject} 传导观察简报（传导自：不存在公司）"),
                    MetadataVerdict::MetadataConflict,
                ));

                let mut wrong_owner = base.clone();
                wrong_owner.announcement_company = Some(EntityRef {
                    id: None,
                    name: "不存在公司".into(),
                });
                assert!(!reference_matches(&wrong_owner, pack));
                cases.push((
                    "wrong_owner_metadata",
                    wrong_owner,
                    disclosed_title(&subject, "不存在公司"),
                    MetadataVerdict::TransmissionDisclosed,
                ));
            }
            ResearchArm::Unknown => {}
        }

        for (class, context, mutant_title, expected) in cases {
            assert_eq!(
                numeric_signature(&context, pack, &inference),
                base_signature.as_str(),
                "metadata mutant changed numeric output: {task_id} {class}"
            );
            let actual = check_entity_frame(&context, &mutant_title).verdict;
            *mutant_counts.entry(class.to_string()).or_default() += 1;
            if actual != expected {
                mutant_failures.push(format!(
                    "{task_id} {class}: expected {expected:?}, got {actual:?}"
                ));
            }
        }
    }
    assert!(mutant_failures.is_empty(), "{}", mutant_failures.join("\n"));
    assert_eq!(mutant_counts.values().sum::<usize>(), 354);

    let mut csv =
        vec!["task_id,arm,research_subject,number_owner,verdict,reason,title".to_string()];
    for row in rows {
        csv.push(
            row.iter()
                .map(|s| csv_field(s))
                .collect::<Vec<_>>()
                .join(","),
        );
    }
    std::fs::write(
        format!("{ROOT}workbench/eval/transmission-results.csv"),
        csv.join("\n") + "\n",
    )
    .unwrap();

    let mut md = vec![
        "# Transmission-aware metadata evaluation".into(),
        String::new(),
        "Source: `report(2)/report/manifest_full.json`, frozen packs and authoritative brief titles.".into(),
        "This is an advisory entity-frame audit; it does not change numeric Value or Binding verdicts.".into(),
        String::new(),
        "## Historical corpus".into(),
        String::new(),
        "| Verdict | Tasks |".into(),
        "|---|---:|".into(),
    ];
    for (verdict, count) in counts {
        md.push(format!("| {verdict} | {count} |"));
    }
    md.push(String::new());
    md.push("All 39 historical transmission titles are opaque. This is a disclosure finding, not a numeric error.".into());
    md.push(String::new());
    md.push("## Planted metadata mutants".into());
    md.push(String::new());
    md.push("| Class | Cases |".into());
    md.push("|---|---:|".into());
    for (class, count) in mutant_counts {
        md.push(format!("| {class} | {count} |"));
    }
    md.push(String::new());
    md.push("Intrinsic frame checks are supplemented by frozen-pack reference checks for wrong-owner metadata.".into());
    std::fs::write(
        format!("{ROOT}workbench/eval/transmission-results.md"),
        md.join("\n") + "\n",
    )
    .unwrap();
}
