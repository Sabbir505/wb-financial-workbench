# Requirements ledger — WB thesis, verified 2026-12-06

This is the current authority for requirement status. `THESIS_SPEC_CONFORMANCE.md` is a dated
snapshot and `THESIS_INDEX.md` holds historical task registers; when they disagree with this file,
this file wins until it is corrected. Update it in the same session as any code or chapter change
that alters a status. Before writing "not implemented", "missing" or "partial" in a chapter, check
the row here and run the named test.

Status legend: **DONE** built, tested and wired · **MEASURED** built with a reported result ·
**LIMITED** built but below the proposal's target · **OUT OF SCOPE** assigned to the supervisor.

## Supervisor's four-part specification

| # | Requirement | Status | Code / evidence | Thesis section |
|---|---|---|---|---|
| 1.1 | Ontology entities Company, Event, Evidence, ResearchTask, ContextBundle, ReviewAction, versioned Artifact | OUT OF SCOPE (documented) | Seven entity shapes documented in `chapters/04-knowledge-model.md`; service owns the database | Ch4 |
| 1.2 | Relations: event→task, task→evidence, lineage v1→v2, review states, append-only **hash-chained** audit | DONE | `wb-core/src/vault.rs`, `state.rs`, `audit.rs` with `verify_chain()`; canonical JSON sorts keys at every level so the digest is identical in wb-core and wb-app regardless of serde_json's `preserve_order` feature; fixed-hash regression pins it; audit view shows the verdict in EN/中文 | Ch4 |
| 1.3 | cninfo collection, entity extraction, embedded SQLite, Neo4j comparison | OUT OF SCOPE | Supervisor's side since 2026-11-18; no SQLite in this repo | Ch1, Ch4 |
| 1.4 | Versioned Markdown briefs with FACT / CALCULATION / INFERENCE / CHECK | DONE | `wb-core/src/vault.rs`; e2e review-loop tests | Ch4 |
| 2.1 | Deterministic guardrail, 1% relative / 0.02pp, untraceable numbers flagged, model-computed values excluded | DONE | `wb-core/src/guardrail.rs`, `binding.rs`; CALC excluded from value evidence (advisory binding only) | Ch3, Ch4 |
| 2.2 | Approve / approve-as-revised with live diff and preserved v1 / reject; idempotent 409; audit + JSON export | DONE | `wb-core/src/diff.rs`, `audit.rs`; `wb-app/src/workspace.rs`; 8 e2e tests | Ch4 |
| 2.3 | P1–P4 priority = importance × urgency, deterministic, workbench-derived | DONE | `wb-core/src/state.rs:95-157` `priority_for`, `order_queue`; `wb-app/src/triage.rs:84-120`; UI grid now uses `Priority::quadrant()` (`workspace.rs:2770-2795`) | Ch3, Ch4 |
| 2.4a | Guardrail on/off on **50–100 labelled samples** | LIMITED | 16 LLM-written briefs, 141 claims, five LLM adjudicators; LLM reviewer simulation only. No human labels | Ch5 |
| 2.4b | Quadrant ordering vs FIFO review-cycle time | MEASURED | `workbench/eval/exp-2-4b-results.md`; 1 s per claim is a declared simulation assumption | Ch5 |
| 2.4c | Six-scenario replay | DONE | `workbench/eval/exp-2-4c-results.md` 6/6 PASS; `wb-e2e/tests/e2e_review_loop.rs` | Ch5 |
| 3.1 | Windows Rust+GPUI app: quadrant inbox, cutoff badge, red flags, diff modal, audit view, CJK IME, copy/paste | DONE | `wb-app`; `workbench/screenshots/`; audit view now shows chain status in EN/中文 | Ch4 |
| 3.2 | Local research service, I1 webhook / I2 vault / I3 MCP, read-only REST | DONE | `wb-mock/src/lib.rs`, `wb-core/src/research.rs`, `webhook.rs` | Ch4 |
| 3.3 | SQLite + Markdown vault + JSONL audit + offline mock | LIMITED | Vault, JSONL and mock DONE; SQLite belongs to the supervisor | Ch4 |
| 4.1 | All F1–F12 covered | DONE | See function table below | Ch3, Ch5 |
| 4.2 | ≥90% interception, zero false blocks | MEASURED | 49-case planted oracle: 14 TP / 0 FP / 0 FN / 35 TN; 141/141 value agreement with LLM adjudicators. Effective sample 7 base tasks; labels not human | Ch5 |
| 4.3 | Event → brief → review → audit reproducible offline | DONE | Tag `thesis-eval-v1`, mock fixtures, six-scenario replay | Ch5 |
| 4.4 | Thesis, runnable demo, privacy-scanned fixtures | LIMITED | Demo DONE; `check_privacy.py` passes (61 entries, 0 hits); thesis drafted, not submitted | Front matter, Ch5 |

## Function list F1–F12

| ID | Function | Status | Anchor |
|---|---|---|---|
| F1 | Brief library | DONE | `wb-core/src/vault.rs` |
| F2 | Four-section detail | DONE | `wb-app/src/detail.rs` |
| F3 | Cutoff and source-version badge | DONE | `wb-app/src/detail.rs:514-540` |
| F4 | Numeric guardrail + tooltips | DONE | `wb-core/src/guardrail.rs`, `binding.rs` |
| F5 | Review inbox | DONE | `wb-app/src/workspace.rs` |
| F6 | Approve-as-revised with diff | DONE | `wb-core/src/diff.rs`, e2e revise tests |
| F7 | Local hash-chained audit + JSON export | DONE | `wb-core/src/audit.rs:1-210` |
| F8 | MCP channel | DONE | `wb-core/src/research.rs` |
| F9 | Persistent new-brief reminders | DONE | `wb-core/src/reminders.rs` |
| F10 | Degraded-service display | DONE | `wb-app/src/workspace.rs`, e2e degraded test |
| F11 | Evidence drill-down, metrics, reports | DONE | `wb-core/src/research.rs:250-285`, `wb-app/src/detail.rs` |
| F12 | Quadrant ordering, app-computed priority | DONE | `wb-core/src/state.rs:95-157`, `wb-app/src/triage.rs` |

I1 webhook, I2 vault and I3 MCP are implemented. I4/I6 read-only REST endpoints are implemented.
I7, I8 and I9 are formally in contract v3 but removed in the final function list; do not report
them as missing work.

## Targeted verification run, 2026-12-06

`cargo test --offline -j 1 -p wb-core audit`: 6 passed (includes the fixed-hash canonicalization regression).
`cargo test --offline -j 1 -p wb-app triage`: 7 passed.
`cargo test --offline -j 1 -p wb-e2e --test e2e_review_loop`: 8 passed, re-run after the canonicalization fix.
`cargo test --offline -j 1 -p wb-app chain_status`: 1 passed, re-run after the fix.
Live UI check: `D:\artifect\gallery\WB-audit-chain-EN.png` and `WB-audit-chain-ZH.png` show the verified line in both languages using a two-record synthetic demo log at `D:\artifect\gallery\demo-wb-data\reviews.jsonl`. The service-offline banner is visible; real reviews were not fabricated for the capture.
The full suite was not re-run; do not quote a new total until it is.

## Maintenance rule

A claim changes status only when code and a test change with it. In the same session:
1. update this ledger and `THESIS_STATE.md`;
2. update the chapter that states the old status;
3. re-export `docs/WB-thesis-full-template.docx`;
4. name the targeted test that proves the new status.
