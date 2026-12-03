//! wb-mock: a stand-in KG-Palantir research service for WB development and e2e.
//!
//! Serves the vendored `vendor/api_mock` real-run samples and implements the
//! I3 MCP tools with live state transitions (WAITING_REVIEW → SUCCEEDED /
//! CANCELLED, 409 conflicts, idempotency, 修改后通过 version bumps that write
//! brief v2 into the I2 vault). Test hooks (`/__test/*`) drive webhook emission
//! and state resets from the e2e suite.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use tiny_http::{Header, Method, Request, Response, Server};
use wb_core::binding::{facts_from_sources, FactSources};
use wb_core::guardrail::check_with_facts;
use wb_core::model::{EntityRef, Evidence, HistoryEntry, ResearchArm, TaskDetail, TaskSummary};
use wb_core::vault::{render_brief_md, Brief, SectionKind, Vault};
use wb_core::{model::Frontmatter, state::TaskState};

#[derive(Clone, Debug)]
pub struct MockConfig {
    /// 0 = ephemeral port (e2e).
    pub port: u16,
    /// Directory holding the api_mock JSON samples.
    pub api_mock_dir: PathBuf,
    /// I2 vault root; briefs are seeded here on startup.
    pub vault_root: PathBuf,
    /// Where to forward I1 webhooks when /__test/emit_webhook fires.
    pub webhook_target: Option<String>,
}

impl MockConfig {
    pub fn new(api_mock_dir: impl Into<PathBuf>, vault_root: impl Into<PathBuf>) -> MockConfig {
        MockConfig {
            port: 0,
            api_mock_dir: api_mock_dir.into(),
            vault_root: vault_root.into(),
            webhook_target: None,
        }
    }
}

struct TaskRecord {
    detail: TaskDetail,
    explanation: Value,
    evidence: Evidence,
    methodology: Value,
    /// Frozen announcement row for `/financial/reports/{object_id}`.
    report: Value,
    /// Deterministic metrics for `/financial/indicators/{object_id}`.
    indicators: Value,
    priority: &'static str,
    arm: Option<ResearchArm>,
    announcement_company: Option<EntityRef>,
    /// Set by 修改后通过; served on the explanation endpoint until reset.
    revised_inference: Option<String>,
}

struct StoredReceipt {
    request: Value,
    receipt: Value,
}

struct State {
    vault_root: PathBuf,
    tasks: BTreeMap<String, TaskRecord>,
    idempotency: BTreeMap<(String, String), StoredReceipt>,
    review_counter: usize,
    webhook_target: Option<String>,
    /// Fixture state and v1 markdown, used by /__test/reset.
    initial_details: BTreeMap<String, TaskDetail>,
    initial_briefs: BTreeMap<String, String>,
}

pub struct MockServer {
    pub addr: SocketAddr,
    pub base_url: String,
    stop: Arc<AtomicBool>,
    vault_root: PathBuf,
}

impl MockServer {
    /// Load fixtures, seed the vault, bind and start serving.
    pub fn spawn(cfg: MockConfig) -> Result<MockServer, String> {
        let state = Arc::new(Mutex::new(load_state(&cfg)?));
        let server = Server::http(("127.0.0.1", cfg.port)).map_err(|e| e.to_string())?;
        let addr = server
            .server_addr()
            .to_ip()
            .unwrap_or_else(|| SocketAddr::from(([127, 0, 0, 1], cfg.port)));
        let stop = Arc::new(AtomicBool::new(false));
        let stop2 = stop.clone();
        let state2 = state.clone();
        std::thread::Builder::new()
            .name("wb-mock".into())
            .spawn(move || loop {
                if stop2.load(Ordering::SeqCst) {
                    break;
                }
                match server.recv_timeout(std::time::Duration::from_millis(200)) {
                    Ok(Some(request)) => handle(&state2, request),
                    _ => continue,
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(MockServer {
            addr,
            base_url: format!("http://{addr}"),
            stop,
            vault_root: cfg.vault_root,
        })
    }

    pub fn vault_root(&self) -> &Path {
        &self.vault_root
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

// ---------------------------------------------------------------------------
// Fixture loading
// ---------------------------------------------------------------------------

fn read_json(dir: &Path, name: &str) -> Result<Value, String> {
    let text = std::fs::read_to_string(dir.join(name))
        .map_err(|e| format!("missing fixture {name}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("bad fixture {name}: {e}"))
}

fn metadata_override(
    dir: &Path,
    task_id: &str,
) -> Result<Option<(ResearchArm, Option<EntityRef>)>, String> {
    let path = dir.join("transmission_metadata.json");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let map: Value = serde_json::from_str(&text).map_err(|e| format!("bad metadata override: {e}"))?;
    let Some(entry) = map.get(task_id) else { return Ok(None) };
    let arm = match entry.get("arm").and_then(Value::as_str) {
        Some("direct") => ResearchArm::Direct,
        Some("transmission") => ResearchArm::Transmission,
        _ => ResearchArm::Unknown,
    };
    let owner = entry.get("announcement_company").and_then(Value::as_str).map(|name| EntityRef {
        id: entry
            .get("announcement_company_id")
            .and_then(Value::as_str)
            .map(str::to_string),
        name: name.to_string(),
    });
    Ok(Some((arm, owner)))
}

/// The 修改后通过 target: the real 永冠新材 fixture (S603681) whose v1 inference
/// carries the model-invented difference "约2460万" (0.312934 − 0.066978 ≈ 0.246亿).
/// Per the revise sample, the task returns to WAITING_REVIEW for human re-review.
fn rework_failed_as_reviewable(mut detail: TaskDetail) -> TaskDetail {
    detail.status = "WAITING_REVIEW".into();
    detail.history.push(HistoryEntry {
        at: detail.updated_at.clone(),
        from: Some("FAILED".into()),
        to: "WAITING_REVIEW".into(),
        note: "数字校验未通过转人工：重新提交人工审核（护栏复检）".into(),
    });
    detail
}

fn load_state(cfg: &MockConfig) -> Result<State, String> {
    let dir = &cfg.api_mock_dir;
    let mut tasks: BTreeMap<String, TaskRecord> = BTreeMap::new();

    let put = |detail: TaskDetail,
               priority: &'static str,
               explanation: Value,
               report_file: &str,
               arm: ResearchArm,
               announcement_company: Option<EntityRef>,
               tasks: &mut BTreeMap<String, TaskRecord>| {
        let tid = detail.task_id.clone();
        let (arm, announcement_company) = metadata_override(dir, &tid)?.unwrap_or((arm, announcement_company));
        let announcement_company = announcement_company.or_else(|| {
            let name = detail
                .sections
                .fact
                .0
                .first()
                .and_then(|line| line.split('：').next())
                .unwrap_or(&detail.object_name)
                .to_string();
            Some(EntityRef {
                id: Some(detail.object_id.clone()),
                name,
            })
        });
        let evidence = if tid == "RT-PR-EV-20261029-1225636931-S300806" {
            let raw = read_json(dir, "audit_evidence.response.json")?;
            serde_json::from_value::<Evidence>(raw).map_err(|e| e.to_string())?
        } else {
            evidence_from_report(dir, report_file)?
        };
        let mut methodology = read_json(dir, "audit_methodology.response.json")?;
        methodology["task_id"] = json!(tid.clone());
        let report = read_json(dir, report_file)?;
        let indicators_file = report_file.replace("financial_reports", "financial_indicators");
        let indicators = read_json(dir, &indicators_file).unwrap_or(Value::Null);
        tasks.insert(
            tid,
            TaskRecord {
                detail,
                explanation,
                evidence,
                methodology,
                report,
                indicators,
                priority,
                arm: Some(arm),
                announcement_company,
                revised_inference: None,
            },
        );
        Ok::<(), String>(())
    };

    // S300806 斯迪克 — the main storyline (WAITING_REVIEW, guardrail case 1652万)
    let sdic: TaskDetail = serde_json::from_value(read_json(dir, "analysis_task.response.json")?)
        .map_err(|e| e.to_string())?;
    let sdic_expl = read_json(dir, "analysis_explanation.response.json")?;
    put(
        sdic,
        "P1",
        sdic_expl,
        "financial_reports.response.json",
        ResearchArm::Direct,
        None,
        &mut tasks,
    )?;

    // Static WAITING_REVIEW samples without dedicated explanation files.
    for (file, priority, report_file) in [
        ("analysis_task.fenghua.json", "P1", "financial_reports.fenghua.json"),
        ("analysis_task.jiemei.json", "P2", "financial_reports.jiemei.json"),
    ] {
        let detail: TaskDetail =
            serde_json::from_value(read_json(dir, file)?).map_err(|e| e.to_string())?;
        let expl = synthesize_explanation(&detail, true);
        put(
            detail,
            priority,
            expl,
            report_file,
            ResearchArm::Direct,
            None,
            &mut tasks,
        )?;
    }
    // 永冠新材: the revise sample's target — FAILED at numeric check, re-submitted
    // to human review with the v1 violation ("约2460万") intact.
    {
        let detail: TaskDetail =
            serde_json::from_value(read_json(dir, "analysis_task.yongguan_failed.json")?)
                .map_err(|e| e.to_string())?;
        let detail = rework_failed_as_reviewable(detail);
        let expl = synthesize_explanation(&detail, false);
        put(
            detail,
            "P2",
            expl,
            "financial_reports.yongguan_failed.json",
            ResearchArm::Direct,
            None,
            &mut tasks,
        )?;
    }
    // Static FAILED sample (stays FAILED → exercises the 409 path).
    {
        let detail: TaskDetail =
            serde_json::from_value(read_json(dir, "analysis_task.luxshare_failed.json")?)
                .map_err(|e| e.to_string())?;
        let expl = read_json(dir, "analysis_explanation.luxshare_failed.json")?;
        put(
            detail,
            "P3",
            expl,
            "financial_reports.luxshare_failed.json",
            ResearchArm::Direct,
            None,
            &mut tasks,
        )?;
    }
    // Terminal, sectionless samples (supervisor spec §2.4c replay scenarios):
    // WAITING_DATA = context missing key data, IGNORED = routine/non-target event.
    // Neither produces a brief, so `synthesize_evidence`/`synthesize_explanation`
    // would fabricate one from empty sections — load them without a payload.
    for (file, priority) in [
        ("analysis_task.waiting_data.json", "P3"),
        ("analysis_task.ignored.json", "P4"),
    ] {
        let detail: TaskDetail =
            serde_json::from_value(read_json(dir, file)?).map_err(|e| e.to_string())?;
        let tid = detail.task_id.clone();
        let mut methodology = read_json(dir, "audit_methodology.response.json")?;
        methodology["task_id"] = json!(tid.clone());
        tasks.insert(
            tid,
            TaskRecord {
                detail,
                explanation: Value::Null,
                evidence: Evidence::default(),
                methodology,
                report: Value::Null,
                indicators: Value::Null,
                priority,
                arm: None,
                announcement_company: None,
                revised_inference: None,
            },
        );
    }

    // Normalize brief coordinates: every task points at its I2 vault file at v1.
    for rec in tasks.values_mut() {
        if rec.detail.object_name.is_empty() {
            // Sectionless tasks (WAITING_DATA / IGNORED) have no fact line to
            // derive a name from; fall through to the object id below.
            // Fixtures without object_name: derive from "永冠新材：上海永冠…" fact line.
            rec.detail.object_name = rec
                .detail
                .sections
                .fact
                .0
                .first()
                .and_then(|l| l.split('：').next())
                .unwrap_or(&rec.detail.object_id)
                .to_string();
        }
        if !has_brief(rec) {
            // No brief artifact exists for this state: leave brief_path None and
            // the version unset rather than pointing at a file that cannot exist.
            continue;
        }
        let ym = rec.detail.created_at.get(..7).unwrap_or("1970-01");
        rec.detail.brief_path = Some(format!("research/{ym}/{}.md", rec.detail.task_id));
        rec.detail.brief_version.get_or_insert(1);
    }

    // Seed missing v1 briefs, then reconcile service state from any canonical
    // vault files left by an earlier run. A restart must not resurrect a reviewed
    // task as WAITING_REVIEW or back up v2 text over the real v1.
    let vault = Vault::new(&cfg.vault_root);
    let sdic_brief = std::fs::read_to_string(dir.join("i2_brief_sample.md")).unwrap_or_default();
    let mut initial_briefs = BTreeMap::new();
    for (tid, rec) in &tasks {
        if !has_brief(rec) {
            continue;
        }
        let md = if tid == "RT-PR-EV-20261029-1225636931-S300806" && !sdic_brief.is_empty() {
            sdic_brief.clone()
        } else {
            render_task_brief(rec)
        };
        initial_briefs.insert(tid.clone(), md.clone());
        if vault.find_brief_path(tid).is_none() {
            vault
                .write_brief(&md, tid, &rec.detail.created_at)
                .map_err(|e| format!("vault seed failed: {e}"))?;
        }
    }

    let initial_details = tasks
        .iter()
        .map(|(k, v)| (k.clone(), v.detail.clone()))
        .collect();

    for (tid, rec) in tasks.iter_mut() {
        let Some(path) = vault.find_brief_path(tid) else {
            continue;
        };
        let brief = wb_core::vault::parse_brief(&path)
            .map_err(|e| format!("invalid canonical brief {tid}: {e}"))?;
        // Only review-owned fields come from the canonical brief. FACT and
        // CALC remain the independent service fixtures; copying them from the
        // brief would let model-written prose launder itself into evidence.
        rec.detail.sections.inference = brief
            .section(SectionKind::Inference)
            .map(|s| s.body.clone())
            .unwrap_or_default();
        rec.detail.sections.check = brief
            .section(SectionKind::Check)
            .map(|s| s.body.clone())
            .unwrap_or_default();
        rec.detail.status = status_from_frontmatter(&brief.frontmatter.status);
        rec.detail.brief_version = Some(preserved_version_count(&vault, tid) + 1);
        rec.detail.brief_path = Some(format!(
            "research/{}/{tid}.md",
            rec.detail.created_at.get(..7).unwrap_or("1970-01")
        ));
    }

    Ok(State {
        vault_root: cfg.vault_root.clone(),
        initial_details,
        initial_briefs,
        tasks,
        idempotency: BTreeMap::new(),
        review_counter: 0,
        webhook_target: cfg.webhook_target.clone(),
    })
}

fn frontmatter_of(rec: &TaskRecord) -> Frontmatter {
    let d = &rec.detail;
    Frontmatter {
        task_id: d.task_id.clone(),
        trace_id: d.trace_id.clone(),
        event_ref: event_ref_of(&d.trace_id),
        object_id: d.object_id.clone(),
        object_version: object_version_of(&d.trace_id),
        period: d.period.clone(),
        workflow_version: d.workflow_version.clone(),
        status: fm_status(&d.status),
        review_comment: String::new(),
        reviewer: String::new(),
        created_at: d.created_at.clone(),
        data_cutoff: d.data_cutoff.clone(),
        source_version: d.source_version.clone(),
    }
}

/// `PR-EV-20261029-1225636931-S300806` → `EV-20261029-1225636931`: the event
/// reference drops the `PR-` channel prefix and the trailing `-S<object>` id
/// (matches the I2 sample brief and the `EV-*` fixture event ids).
fn event_ref_of(trace_id: &str) -> String {
    let parts: Vec<&str> = trace_id.split('-').collect();
    if parts.len() >= 4 && parts[0] == "PR" {
        parts[1..parts.len() - 1].join("-")
    } else {
        trace_id.to_string()
    }
}

/// `PR-EV-20261029-1225636931-S300806` → `20261029-1225636931`.
fn object_version_of(trace_id: &str) -> String {
    let parts: Vec<&str> = trace_id.split('-').collect();
    if parts.len() >= 4 && parts[0] == "PR" {
        parts[2..parts.len() - 1].join("-")
    } else {
        trace_id.to_string()
    }
}

fn fm_status(status: &str) -> String {
    match status {
        "WAITING_REVIEW" => "待审核",
        "SUCCEEDED" => "已通过",
        "CANCELLED" => "已驳回",
        "FAILED" => "已失败",
        _ => "进行中",
    }
    .to_string()
}

/// Whether this task produced a brief artifact. WAITING_DATA and IGNORED stop
/// before generation (`sections: null` in the fixtures), so they must not get a
/// seeded vault file, a `brief_path`, or a brief version.
fn has_brief(rec: &TaskRecord) -> bool {
    !rec.detail.sections.inference.trim().is_empty()
}

fn render_task_brief(rec: &TaskRecord) -> String {
    let d = &rec.detail;
    let title = if rec.arm == Some(ResearchArm::Transmission) {
        let owner = rec
            .announcement_company
            .as_ref()
            .map(|c| c.name.as_str())
            .unwrap_or("未知来源公司");
        format!(
            "{} {} 传导观察简报（传导自：{owner}）",
            d.object_name, d.period
        )
    } else {
        format!("{} {} 财报研究简报", d.object_name, d.period)
    };
    render_brief_md(&frontmatter_of(rec), &title, &d.sections)
}

fn sections_from_brief(brief: &Brief) -> wb_core::model::BriefSections {
    let fact = brief
        .section(SectionKind::Fact)
        .map(|s| {
            s.body
                .lines()
                .map(|line| line.trim_start_matches("- ").to_string())
                .collect()
        })
        .unwrap_or_default();
    wb_core::model::BriefSections {
        fact: wb_core::model::FactList(fact),
        calculation: brief.calc_values_raw(),
        inference: brief
            .section(SectionKind::Inference)
            .map(|s| s.body.clone())
            .unwrap_or_default(),
        check: brief
            .section(SectionKind::Check)
            .map(|s| s.body.clone())
            .unwrap_or_default(),
    }
}

fn status_from_frontmatter(status: &str) -> String {
    match status {
        "已通过" => "SUCCEEDED",
        "已驳回" => "CANCELLED",
        "已失败" => "FAILED",
        "待审核" => "WAITING_REVIEW",
        _ => "WAITING_REVIEW",
    }
    .to_string()
}

fn preserved_version_count(vault: &Vault, task_id: &str) -> u64 {
    let mut count = 0;
    for version in 1..=1000 {
        if vault
            .read_brief_at(&format!("{task_id}.v{version}.md"))
            .is_none()
        {
            break;
        }
        count += 1;
    }
    count
}

fn evidence_from_report(dir: &Path, file: &str) -> Result<Evidence, String> {
    let report = read_json(dir, file)?;
    let excerpt = report
        .get("content_excerpt")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    if excerpt.trim().is_empty() {
        return Err(format!(
            "evidence fixture {file} has an empty content_excerpt"
        ));
    }
    Ok(Evidence {
        event_id: report
            .get("event_id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        source_url: report
            .get("source_url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        excerpt,
        locator: "公告原文主要会计数据".into(),
        fetched_at: report
            .get("event_date")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        facts: Vec::new(),
    })
}

fn synthesize_explanation(detail: &TaskDetail, ok: bool) -> Value {
    json!({
        "task_id": detail.task_id,
        "explanation": {
            "inference_text": detail.sections.inference,
            "numeric_check": {
                "ok": ok,
                "violations": if ok { vec![] } else { vec![0.24] },
                "checked_values": [],
                "tolerance_pct": 1.0
            },
            "generated_by": "kimi-k3",
            "discipline": "模型只生成可被数字校验的叙述；方向性结论不来自模型"
        }
    })
}

// ---------------------------------------------------------------------------
// Request handling
// ---------------------------------------------------------------------------

fn json_response(request: Request, code: u16, body: Value) {
    let payload = serde_json::to_string(&body).unwrap_or_default();
    let header = Header::from_bytes(
        &b"Content-Type"[..],
        &b"application/json; charset=utf-8"[..],
    )
    .unwrap();
    let _ = request.respond(
        Response::from_string(payload)
            .with_status_code(code)
            .with_header(header),
    );
}

fn handle(state: &Arc<Mutex<State>>, mut request: Request) {
    let method = request.method().clone();
    let url = request.url().to_string();
    let (path, query) = match url.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (url.clone(), String::new()),
    };
    let mut body = String::new();
    if method == Method::Post {
        let _ = request.as_reader().read_to_string(&mut body);
    }
    let body_json: Value = if body.is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&body).unwrap_or(Value::Null)
    };

    match (&method, path.as_str()) {
        (Method::Post, "/mcp") => handle_mcp(state, body_json, request),
        (Method::Get, p) if p.starts_with("/api/analysis/history") => {
            let s = state.lock().unwrap();
            let filter = query_param(&query, "status");
            let list: Vec<TaskSummary> = queue(&s, filter.as_deref());
            json_response(request, 200, serde_json::to_value(list).unwrap());
        }
        (Method::Get, p) if p.starts_with("/api/financial/indicators/") => {
            let oid = p.trim_start_matches("/api/financial/indicators/");
            let s = state.lock().unwrap();
            match s
                .tasks
                .values()
                .find(|r| r.detail.object_id == oid && !r.indicators.is_null())
            {
                Some(rec) => json_response(request, 200, rec.indicators.clone()),
                None => json_response(
                    request,
                    404,
                    json!({"ok": false, "status": 404, "message": "indicators not found"}),
                ),
            }
        }
        (Method::Get, p) if p.starts_with("/api/financial/reports/") => {
            let oid = p.trim_start_matches("/api/financial/reports/");
            let s = state.lock().unwrap();
            match s
                .tasks
                .values()
                .find(|r| r.detail.object_id == oid && !r.report.is_null())
            {
                Some(rec) => {
                    let body = if rec.report.is_array() {
                        rec.report.clone()
                    } else {
                        json!([rec.report.clone()])
                    };
                    json_response(request, 200, body)
                }
                _ => json_response(
                    request,
                    404,
                    json!({"ok": false, "status": 404, "message": "reports not found"}),
                ),
            }
        }
        (Method::Get, p) if p.starts_with("/api/analysis/") && p.ends_with("/explanation") => {
            let tid = p
                .trim_start_matches("/api/analysis/")
                .trim_end_matches("/explanation");
            let s = state.lock().unwrap();
            match s.tasks.get(tid) {
                Some(rec) => {
                    let mut expl = rec.explanation.clone();
                    if let Some(rev) = &rec.revised_inference {
                        expl["explanation"]["inference_text"] = json!(rev);
                        expl["explanation"]["numeric_check"] = json!({"ok": true, "violations": [], "checked_values": [], "tolerance_pct": 1.0});
                    }
                    json_response(request, 200, expl);
                }
                None => json_response(
                    request,
                    404,
                    json!({"ok": false, "status": 404, "message": "task not found"}),
                ),
            }
        }
        (Method::Get, p) if p.starts_with("/api/analysis/") => {
            let tid = p.trim_start_matches("/api/analysis/");
            let s = state.lock().unwrap();
            match s.tasks.get(tid) {
                Some(rec) => {
                    json_response(request, 200, serde_json::to_value(&rec.detail).unwrap())
                }
                None => json_response(
                    request,
                    404,
                    json!({"ok": false, "status": 404, "message": "task not found"}),
                ),
            }
        }
        (Method::Get, p) if p.starts_with("/api/audit/") && p.ends_with("/evidence") => {
            let tid = p
                .trim_start_matches("/api/audit/")
                .trim_end_matches("/evidence");
            let s = state.lock().unwrap();
            match s.tasks.get(tid) {
                Some(rec) => {
                    json_response(request, 200, serde_json::to_value(&rec.evidence).unwrap())
                }
                None => json_response(
                    request,
                    404,
                    json!({"ok": false, "status": 404, "message": "task not found"}),
                ),
            }
        }
        (Method::Get, p) if p.starts_with("/api/audit/") && p.ends_with("/methodology") => {
            let tid = p
                .trim_start_matches("/api/audit/")
                .trim_end_matches("/methodology");
            let s = state.lock().unwrap();
            match s.tasks.get(tid) {
                Some(rec) => json_response(request, 200, rec.methodology.clone()),
                None => json_response(
                    request,
                    404,
                    json!({"ok": false, "status": 404, "message": "task not found"}),
                ),
            }
        }
        (Method::Get, p) if p.starts_with("/api/audit/") => {
            let tid = p.trim_start_matches("/api/audit/");
            let s = state.lock().unwrap();
            match s.tasks.get(tid) {
                Some(rec) => json_response(
                    request,
                    200,
                    json!({
                        "task_id": tid,
                        "status": rec.detail.status,
                        "history": rec.detail.history,
                        "audit_chain": {"ok": true, "length": rec.detail.history.len()}
                    }),
                ),
                None => json_response(
                    request,
                    404,
                    json!({"ok": false, "status": 404, "message": "task not found"}),
                ),
            }
        }
        (Method::Get, p) if p.starts_with("/api/stocks/search") => {
            let s = state.lock().unwrap();
            // The WB client percent-encodes q (Chinese names); decode before matching.
            let q = percent_decode(&query_param(&query, "q").unwrap_or_default());
            let mut list: Vec<Value> = Vec::new();
            for rec in s.tasks.values() {
                let d = &rec.detail;
                if q.is_empty()
                    || d.object_name.contains(&q)
                    || d.object_id.contains(&q)
                    || d.object_id.trim_start_matches('S').contains(&q)
                {
                    list.push(json!({
                        "object_id": d.object_id, "name": d.object_name,
                        "ticker": d.object_id.trim_start_matches('S'),
                        "exchange": "SZ", "sector": "功能涂层材料（锚）", "listed": true
                    }));
                }
            }
            json_response(request, 200, json!(list));
        }
        (Method::Get, "/api/system/status")
        | (Method::Get, "/api/health")
        | (Method::Get, "/health") => {
            let s = state.lock().unwrap();
            let waiting = s
                .tasks
                .values()
                .filter(|r| r.detail.status == "WAITING_REVIEW")
                .count();
            let failed = s
                .tasks
                .values()
                .filter(|r| r.detail.status == "FAILED")
                .count();
            json_response(
                request,
                200,
                json!({
                    "ok": true,
                    "uptime_hours": 26.5,
                    "stores": {"anchor": {"events": 57, "predictions": 64, "backtests": 40}, "icg": {"events": 105, "predictions": 118, "backtests": 68}},
                    "research": {"waiting_review": waiting, "context_ready": 7, "failed": failed},
                    "last_pipeline_run": {"anchor": "2026-11-02T07:12:00", "morning": "2026-11-02T06:57:00"}
                }),
            );
        }
        (Method::Post, "/__test/emit_webhook") => {
            let task_id = body_json
                .get("task_id")
                .and_then(|v| v.as_str())
                .map(String::from);
            let s = state.lock().unwrap();
            let Some(tid) = task_id.or_else(|| {
                s.tasks
                    .values()
                    .find(|r| r.detail.status == "WAITING_REVIEW")
                    .map(|r| r.detail.task_id.clone())
            }) else {
                drop(s);
                json_response(request, 404, json!({"ok": false, "message": "no task"}));
                return;
            };
            let target = s.webhook_target.clone();
            let payload = match s.tasks.get(&tid) {
                Some(rec) => json!({
                    "kind": "brief_ready",
                    "task_id": tid,
                    "object_id": rec.detail.object_id,
                    "period": rec.detail.period,
                    "title": format!("{} {} 财报研究简报", rec.detail.object_name, rec.detail.period),
                    "vault_path": rec.detail.brief_path.clone().unwrap_or_default(),
                    "emitted_at": now_iso()
                }),
                None => {
                    drop(s);
                    json_response(
                        request,
                        404,
                        json!({"ok": false, "message": "unknown task_id"}),
                    );
                    return;
                }
            };
            drop(s);
            let Some(target) = target else {
                json_response(
                    request,
                    503,
                    json!({"ok": false, "message": "no webhook target configured"}),
                );
                return;
            };
            match forward_webhook(&target, &payload) {
                Ok(code) => json_response(
                    request,
                    200,
                    json!({"ok": true, "forwarded": code, "task_id": tid}),
                ),
                Err(e) => json_response(request, 502, json!({"ok": false, "message": e})),
            }
        }
        (Method::Post, "/__test/reset") => {
            let mut s = state.lock().unwrap();
            let vault = Vault::new(s.vault_root.clone());
            for (tid, md) in &s.initial_briefs {
                let Some(path) = vault.find_brief_path(tid) else {
                    continue;
                };
                if let Err(e) = vault.write_brief_path(&path, md) {
                    json_response(
                        request,
                        500,
                        json!({"ok": false, "message": format!("vault reset failed: {e}")}),
                    );
                    return;
                }
                for version in 1..=1000 {
                    let backup = path.with_file_name(format!("{tid}.v{version}.md"));
                    if !backup.exists() {
                        break;
                    }
                    if let Err(e) = std::fs::remove_file(&backup) {
                        json_response(
                            request,
                            500,
                            json!({"ok": false, "message": format!("backup reset failed: {e}")}),
                        );
                        return;
                    }
                }
            }
            for (tid, detail) in s.initial_details.clone() {
                if let Some(rec) = s.tasks.get_mut(&tid) {
                    rec.detail = detail;
                    rec.revised_inference = None;
                }
            }
            s.idempotency.clear();
            s.review_counter = 0;
            json_response(request, 200, json!({"ok": true}));
        }
        _ => json_response(
            request,
            404,
            json!({"ok": false, "message": format!("no route: {method} {path}")}),
        ),
    }
}

fn handle_mcp(state: &Arc<Mutex<State>>, body: Value, request: Request) {
    let name = body
        .pointer("/params/name")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let args = body
        .pointer("/params/arguments")
        .cloned()
        .unwrap_or(json!({}));

    let result: Result<Value, Value> = match name.as_str() {
        "list_pending" => {
            let filter = args
                .get("status")
                .and_then(|v| v.as_str())
                .map(String::from);
            let s = state.lock().unwrap();
            let list: Vec<TaskSummary> = queue(&s, filter.as_deref());
            Ok(serde_json::to_value(list).unwrap())
        }
        "get_task" => {
            let tid = args.get("task_id").and_then(|v| v.as_str()).unwrap_or("");
            let s = state.lock().unwrap();
            match s.tasks.get(tid) {
                Some(rec) => Ok(serde_json::to_value(&rec.detail).unwrap()),
                None => Err(
                    json!({"ok": false, "error": "not_found", "status": 404, "message": format!("task not found: {tid}")}),
                ),
            }
        }
        "get_context" => {
            let tid = args.get("task_id").and_then(|v| v.as_str()).unwrap_or("");
            let s = state.lock().unwrap();
            match s.tasks.get(tid) {
                Some(rec) => Ok(build_context(rec)),
                None => Err(
                    json!({"ok": false, "error": "not_found", "status": 404, "message": format!("task not found: {tid}")}),
                ),
            }
        }
        "submit_review" => submit_review(state, &args),
        other => Err(
            json!({"ok": false, "error": "unknown_tool", "status": 400, "message": format!("unknown tool: {other}")}),
        ),
    };

    // Both Ok payloads and the error-convention payloads ride inside a normal
    // JSON-RPC result (isError stays false); the client inspects `ok`/`error`.
    let payload = match result {
        Ok(payload) | Err(payload) => payload,
    };
    let envelope = json!({
        "jsonrpc": "2.0", "id": body.get("id").cloned().unwrap_or(json!(1)),
        "result": {"content": [{"type": "text", "text": serde_json::to_string(&payload).unwrap()}], "isError": false}
    });
    json_response(request, 200, envelope);
}

fn build_context(rec: &TaskRecord) -> Value {
    let d = &rec.detail;
    let fact_title = d.sections.fact.0.first().cloned().unwrap_or_default();
    let title = fact_title
        .split('（')
        .next()
        .unwrap_or(&fact_title)
        .to_string();
    let summary = d
        .sections
        .fact
        .0
        .iter()
        .find(|l| l.starts_with("摘要："))
        .map(|l| l.trim_start_matches("摘要：").to_string())
        .unwrap_or_default();
    let source_url = d
        .sections
        .fact
        .0
        .iter()
        .find(|l| l.starts_with("原文："))
        .map(|l| l.trim_start_matches("原文：").trim().to_string())
        .unwrap_or_default();
    let event_date = d
        .sections
        .fact
        .0
        .first()
        .and_then(|l| l.rsplit('（').next())
        .and_then(|s| s.trim_end_matches('）').to_string().into())
        .unwrap_or_else(|| "2026-10-29".to_string());
    let pct_change = d
        .sections
        .calculation
        .0
        .get("pct_change_event")
        .and_then(|v| v.as_f64());
    json!({
        "task_id": d.task_id,
        "data_cutoff": d.data_cutoff,
        "source_version": d.source_version,
        "announcement": {
            "event_id": event_ref_of(&d.trace_id),
            "title": title,
            "event_date": event_date,
            "event_type": "earnings",
            "source_url": source_url,
            "summary": summary,
            "pct_change": pct_change
        },
        "company": {
            "object_id": d.object_id,
            "name": d.object_name,
            "ticker": d.object_id.trim_start_matches('S'),
            "exchange": "SZ",
            "sector": "功能涂层材料（锚）"
        },
        "arm": rec.arm,
        "announcement_company": rec.announcement_company.clone(),
        "metrics": serde_json::to_value(&d.sections.calculation).unwrap(),
        "unit": "亿元",
        "_comment": "ContextBundle 为固化快照：简报生成后不可变，任何复核/回放都还原同一份证据"
    })
}

fn submit_review(state: &Arc<Mutex<State>>, args: &Value) -> Result<Value, Value> {
    let tid = args
        .get("task_id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let verdict = args
        .get("verdict")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let reviewer = args
        .get("reviewer")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let comment = args
        .get("comment")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let key = args
        .get("idempotency_key")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if tid.is_empty() || reviewer.is_empty() || key.is_empty() {
        return Err(json!({
            "ok": false, "error": "bad_request", "status": 400,
            "message": "task_id、reviewer 和 idempotency_key 均为必填"
        }));
    }

    let mut s = state.lock().unwrap();
    let idem = (tid.clone(), key.clone());
    if let Some(stored) = s.idempotency.get(&idem) {
        if stored.request != *args {
            let status = s
                .tasks
                .get(&tid)
                .map(|r| r.detail.status.clone())
                .unwrap_or_default();
            return Err(json!({
                "ok": false, "error": "conflict", "status": 409,
                "message": "同一 idempotency_key 对应的请求内容不一致",
                "task_id": tid, "current_status": status
            }));
        }
        return Ok(stored.receipt.clone());
    }

    let rec = s.tasks.get(&tid).ok_or_else(|| {
        json!({"ok": false, "error": "not_found", "status": 404,
               "message": format!("task not found: {tid}")})
    })?;
    if rec.detail.status != "WAITING_REVIEW" {
        return Err(json!({
            "ok": false, "error": "conflict", "status": 409,
            "message": format!("任务当前状态为 {}，不可审核（需 WAITING_REVIEW）", rec.detail.status),
            "task_id": tid, "current_status": rec.detail.status
        }));
    }

    let revised_inference = if verdict == "修改后通过" {
        let inference = args
            .pointer("/revised_sections/inference")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if inference.trim().is_empty() {
            return Err(json!({
                "ok": false, "error": "bad_request", "status": 400,
                "message": "修改后通过需要非空 revised_sections.inference 修改稿"
            }));
        }
        if inference
            .lines()
            .any(|line| line.trim_start().starts_with("## "))
        {
            return Err(json!({
                "ok": false, "error": "bad_request", "status": 400,
                "message": "修改稿不能包含固定简报节标题"
            }));
        }
        let facts = facts_for_record(rec);
        let guardrail = check_with_facts(&inference, &facts, &Default::default());
        if !guardrail.ok() {
            return Err(json!({
                "ok": false, "error": "bad_request", "status": 400,
                "message": format!("修改稿仍含无证据数字: {}", guardrail.violation_tokens().join(", "))
            }));
        }
        Some(inference)
    } else if verdict == "通过" || verdict == "驳回" {
        None
    } else {
        return Err(json!({
            "ok": false, "error": "bad_request", "status": 400,
            "message": format!("未知 verdict: {verdict}")
        }));
    };

    let old_version = rec.detail.brief_version.unwrap_or(1);
    let new_version = old_version + 1;
    let reviewed_at = now_iso();
    persist_review(
        &s.vault_root,
        &tid,
        old_version,
        new_version,
        &verdict,
        &reviewer,
        &comment,
        revised_inference.as_deref(),
        &reviewed_at,
    )
    .map_err(|e| {
        json!({"ok": false, "error": "data_missing", "status": 503,
               "message": format!("vault 写入失败: {e}")})
    })?;

    s.review_counter += 1;
    let review_id = format!("RV-20261102-{:04}", s.review_counter);
    let rec = s.tasks.get_mut(&tid).expect("existence checked above");
    let from = rec.detail.status.clone();
    let new_state = if verdict == "驳回" {
        TaskState::Cancelled
    } else {
        TaskState::Succeeded
    };
    let mut receipt = json!({
        "ok": true,
        "review_id": review_id,
        "status": new_state.as_str(),
        "trace_id": rec.detail.trace_id,
        "reviewed_at": reviewed_at
    });

    match verdict.as_str() {
        "通过" => {
            rec.detail.history.push(HistoryEntry {
                at: reviewed_at.clone(),
                from: Some(from),
                to: "SUCCEEDED".into(),
                note: format!("人工审核通过（{reviewer}）"),
            });
        }
        "驳回" => {
            rec.detail.history.push(HistoryEntry {
                at: reviewed_at.clone(),
                from: Some(from),
                to: "CANCELLED".into(),
                note: format!("人工审核驳回：{comment}（{reviewer}）"),
            });
        }
        "修改后通过" => {
            let inference = revised_inference.expect("validated above");
            rec.detail.brief_version = Some(new_version);
            rec.revised_inference = Some(inference.clone());
            rec.detail.sections.inference = inference;
            rec.detail.sections.check = format!(
                "数字校验通过：修改稿已引用公告原始数字（护栏复检 0 违例）；审核人 {reviewer}；v{new_version}"
            );
            rec.detail.history.push(HistoryEntry {
                at: reviewed_at.clone(),
                from: Some(from),
                to: "SUCCEEDED".into(),
                note: format!("修改后通过：简报升 v{new_version}，原稿保留可查（{reviewer}）"),
            });
            receipt["brief_version"] = json!(new_version);
            receipt["note"] = json!(format!("原稿（version {old_version}）保留可查，修改稿升 version={new_version} 落 artifacts"));
        }
        _ => unreachable!("validated above"),
    }
    rec.detail.status = new_state.as_str().to_string();
    rec.detail.updated_at = reviewed_at;
    s.idempotency.insert(
        idem,
        StoredReceipt {
            request: args.clone(),
            receipt: receipt.clone(),
        },
    );
    Ok(receipt)
}

fn facts_for_record(rec: &TaskRecord) -> Vec<wb_core::binding::EvidenceFact> {
    let summary = rec
        .detail
        .sections
        .fact
        .0
        .iter()
        .find(|line| line.starts_with("摘要："))
        .map(|line| line.trim_start_matches("摘要："));
    facts_from_sources(FactSources {
        metrics: Some(&rec.detail.sections.calculation.0),
        metric_unit: "亿元",
        summary,
        evidence: Some(&rec.evidence),
        fact_text: None,
    })
}

fn persist_review(
    vault_root: &Path,
    task_id: &str,
    old_version: u64,
    new_version: u64,
    verdict: &str,
    reviewer: &str,
    comment: &str,
    revised_inference: Option<&str>,
    reviewed_at: &str,
) -> Result<(), String> {
    let vault = Vault::new(vault_root);
    let path = vault
        .find_brief_path(task_id)
        .ok_or_else(|| format!("canonical brief not found: {task_id}"))?;
    let original = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let brief = wb_core::vault::parse_brief(&path).map_err(|e| e.to_string())?;
    let mut fm = brief.frontmatter.clone();
    fm.status = if verdict == "驳回" {
        "已驳回"
    } else {
        "已通过"
    }
    .into();
    fm.reviewer = reviewer.into();
    fm.review_comment = comment.into();
    let mut sections = sections_from_brief(&brief);

    if verdict == "修改后通过" {
        let backup = path.with_file_name(format!("{task_id}.v{old_version}.md"));
        if old_version > 1 && !backup.exists() {
            return Err(format!("missing preserved v{old_version} for {task_id}"));
        }
        if !backup.exists() {
            vault
                .write_brief_path(&backup, &original)
                .map_err(|e| e.to_string())?;
        }
        sections.inference = revised_inference.unwrap_or_default().to_string();
        sections.check = format!(
            "数字校验通过：修改稿已引用公告原始数字（护栏复检 0 违例）；审核人 {reviewer}；v{new_version}"
        );
    }

    let md = render_brief_md(&fm, &brief.title, &sections);
    vault
        .write_brief_path(&path, &md)
        .map_err(|e| e.to_string())?;
    let _ = reviewed_at;
    Ok(())
}

// The revise writer uses the per-server vault root carried in State.

fn queue(s: &State, status: Option<&str>) -> Vec<TaskSummary> {
    let mut out: Vec<TaskSummary> = s
        .tasks
        .values()
        .map(|rec| {
            let d = &rec.detail;
            TaskSummary {
                task_id: d.task_id.clone(),
                object_id: d.object_id.clone(),
                object_name: d.object_name.clone(),
                period: d.period.clone(),
                status: d.status.clone(),
                title: format!("{}：{}", d.object_name, d.period),
                priority: rec.priority.to_string(),
                created_at: d.created_at.clone(),
                updated_at: d.updated_at.clone(),
                fail_reason: d.fail_reason.clone(),
            }
        })
        .collect();
    if let Some(st) = status {
        out.retain(|t| t.status == st);
    }
    out.sort_by(|a, b| {
        a.priority
            .cmp(&b.priority)
            .then(b.updated_at.cmp(&a.updated_at))
    });
    out
}

fn query_param(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then(|| v.to_string())
    })
}

/// Minimal percent-decoding for query values (`%XX` and `+` as space), the
/// inverse of the client's `urlencode`.
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                match std::str::from_utf8(&bytes[i + 1..i + 3])
                    .ok()
                    .and_then(|hex| u8::from_str_radix(hex, 16).ok())
                {
                    Some(b) => {
                        out.push(b);
                        i += 3;
                    }
                    None => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

static COUNTER: AtomicUsize = AtomicUsize::new(0);
static INIT_TIME: std::sync::OnceLock<std::time::SystemTime> = std::sync::OnceLock::new();

fn now_iso() -> String {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let base = INIT_TIME.get_or_init(std::time::SystemTime::now);
    let secs = base
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Rough local ISO timestamp; ordering is what matters for mock history.
    let (y, mo, d, h, mi, s) = civil_from_unix(secs + n as u64);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}")
}

fn civil_from_unix(secs: u64) -> (u64, u64, u64, u64, u64, u64) {
    let days = secs / 86400;
    let rem = secs % 86400;
    let (h, mi, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // civil_from_days (Howard Hinnant's algorithm), UTC — good enough for mock data.
    let z = days as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as u64, m, d, h, mi, s)
}

fn forward_webhook(target: &str, payload: &Value) -> Result<u16, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(5))
        .build();
    let resp = agent
        .post(target)
        .set("Content-Type", "application/json")
        .send_string(&serde_json::to_string(payload).unwrap_or_default())
        .map_err(|e| e.to_string())?;
    Ok(resp.status())
}
