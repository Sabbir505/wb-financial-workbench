# Answers to Your Four Questions (EN)

## 1. The samples are now served upstream via the API — no local files needed

- All 66 real briefs were converted into wb-mock fixtures by
  `tools_wb_fixtures.py` (66 × `analysis_task.<task_id>.json`), and the mock
  loader gained a wildcard load path (`analysis_task.RT-*.json`; the hardcoded
  storylines win on duplicate task_id). `GET /api/analysis/history` now lists
  **66 tasks**.
- Verified live: `get_context`, the evidence endpoint, and `submit_review` on a
  newly ingested task all pass — `submit_review` returns
  `{"ok": true, "status": "SUCCEEDED"}`.
- One real bug found and fixed along the way: the 49 newly generated tasks had
  carried their pre-run production status (`WAITING_DATA`) into the fixtures;
  status is now derived from the workflow's actual outcome (check line contains
  "未通过" → FAILED, else WAITING_REVIEW), matching `wf.run()`'s transitions.
- Current API tunnel (note: quick-tunnel hostnames change on restart):
  `https://thursday-stage-media-chosen.trycloudflare.com` (`/api` + `/mcp`).
  `Ref/External-Access-EN.md` is updated to match.

## 2. Keep your rule — a derivable difference is not evidence

Agreed: **keep the strict rule**. Three reasons:

1. The validator's job is "can this be *verified automatically*", not "is the
   content actually correct". Values like 0.1652 are arithmetically derivable
   (0.669378 − 0.504206), but the checker cannot verify the semantic validity
   of the derivation — units, period, and scope may mismatch (a difference of
   cumulative vs. single-quarter figures would be wrong arithmetic done right).
   Allowing differences means asking the checker to prove semantics — a problem
   of a different order.
2. A rejection routes to **human review**, not to a verdict of "wrong". A strict
   rule plus a human fallback is the right cost/risk trade-off. Loosening it
   saves review effort and pays with a tail risk of hallucinated derivations
   slipping through.
3. For your thesis, "a strict rule with four documented false-positive modes"
   (derivable difference / level-vs-decline sign flip / range notation /
   explicit blank) is a *defensible design*, not a defect. My README phrase
   "false positives of a derivable kind" describes the **outcome-level**
   false-alarm rate; your contract counts **rule-level** true flags. Both stand:
   the rule fires correctly per contract (true flag), while some flagged numbers
   are in fact derivable (outcome-level false positive). Write it up exactly as
   these two layers and both sides hold.

If you ever loosen it, the right extension is not "allow differences" but
**require the model to state the derivation explicitly** (e.g. "X = A − B"),
with the validator checking that A and B are evidence and share unit/period —
a new rule, not a change to the old one.

## 3. Fact ids are a convention, not a standard — keep your normalization

- `metric_id` vocabulary is a producer/consumer convention. My live pack uses
  self-describing ids (`revenue_yoy`, `net_profit_yoy`, …) with
  `base_metric_id` linking back to the base metric; your client normalizes
  `<base>_yoy` onto `yoy_first + base_metric_id` — which happens to be
  isomorphic to the upstream `compute_metrics` vocabulary (`yoy_first` /
  `pct_change_event`). Your normalization is correct and complete; keep it.
- The two forms carry identical information (both set `base_metric_id`), and
  your normalization consumes my 8 distinct ids losslessly. No client change
  needed. If we ever unify, I would move the producer to
  `yoy_first + base_metric_id` too — a convention-level change, not a blocker.

## 4. Authoritative period: numbers bind to 2026M9, "2026Q4" is the task label

There is a genuine naming ambiguity in our data; authority splits by field:

| Field | Meaning | Authoritative value |
|---|---|---|
| facts `period` / announcement content | **Reporting period** — the window the numbers describe | `2026M9` (nine-month cumulative) / 2026 Q3 single quarter |
| task `period: 2026Q4` / brief title | **Processing period** — when the disclosure was published and the workflow ran | 2026Q4 (disclosed late Oct, processed in Nov) |

Bind numbers to **2026M9**. `2026Q4` only marks "this task was researched in
Q4". Our facts use `2026M9`, which is correct; the brief titles saying
"2026Q4" inherited the processing-period label — an upstream naming laxity,
not a parsing problem on your side. If your client does period-consistency
checks, the rule should be: `facts.period` ∈ reporting-period enumerations
consistent with the announcement date — never compare it against
`task.period`.

---

Package note: this document ships inside `report.zip` together with the full
66-brief set (`briefs/`, `briefs_en/`, `evidence/`, manifests). The same 66
tasks are also live on the mock API (see question 1) — fetch whichever way
suits the chapter; the content is identical.

---

## 5. Title subject ≠ announcement company (41 of 66) — transmission arms, with an upstream fix

**Root cause (verified in code).** Research tasks are created **per
prediction**, not per announcement (`run_anchor.py` / `run_morning.py`: one
task per Prediction). Rule firings include transmission arms — e.g. Deguan's
Q3 beat fires R4 ("earnings-surprise propagation") onto same-segment peers
(Jizhi, SDIC…), producing one task per (event × related company). So those 41
briefs are *transmission-arm tasks*: the title company is the research
subject; the evidence pack holds the event's company. The mechanism is
intended (one event drives research across the chain) — **but titling them
"激智科技 财报研究简报" while the numbers are Deguan's was a genuine upstream
naming flaw. You read it correctly.**

**Fix shipped upstream.** Future transmission-arm briefs are explicitly titled
"X 公司 传导观察简报（传导自：Y 公司…)" and carry `arm: transmission` in
frontmatter (`research.py`; all 152 tests green). Existing artifacts stay
as-is — they are authentic records, and re-titling them would falsify the
run history.

**For your evaluation:**

- Keep checking numbers against the evidence pack exactly as now — the numbers
  always belong to the announcement's company; nothing changes numerically.
- The 41 (my recount via manifest parsing: 39) briefs form a ready-made
  metadata-consistency class: `manifest_full.json` now carries `arm`,
  `object_company`, `announcement_company` per task (27 direct / 39
  transmission — the small count difference vs. your 41 is title-parsing
  edge cases; the phenomenon is identical).

**Should company identity join workbench verification?** Yes — as a
**metadata check, not a numeric acceptance criterion**. Suggested rule: *if
the title subject ≠ the evidence announcement's company, the transmission
frame must be explicit; otherwise flag.* That verifies "the brief is honest
about whose data it carries" — a different property from numeric grounding,
and worth discussing separately in the chapter rather than merging into one
acceptance metric.

One-line version for the thesis: *The title is a processing label for 39 of
66 briefs; numbers always belong to the evidence's company — company identity
belongs in metadata verification, not numeric acceptance.*
