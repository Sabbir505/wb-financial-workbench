# Full upstream package — agreement analysis, 2026-11-24

Source: `report(1)/report/` (66 briefs). Scorer:
`crates/wb-e2e/tests/eval_upstream_full.rs`. Results:
`upstream-full-results.md`, `upstream-full-sheet.csv`.

## What was scored

16 `llm_written` briefs contain 141 numeric claims in INFERENCE. The 50
`explicit_blank` briefs were asserted to contain zero numeric claims and are
excluded from every detection-rate denominator. Facts come from the frozen
inputs only: the scored set contains 6 `.evidence.json` packs and 10 bundles, and
all 16 supply deterministic metrics plus announcement summary/excerpt text. The
brief's CALCULATION section is never passed to the checker.

## Result

| Measure | Count |
|---|---:|
| Briefs scored | 16 |
| Numeric claims | 141 |
| Our red flags | 6 |
| Supervisor's red flags | 10 |
| Tasks in full agreement | 13 / 16 |

The three disagreements are all explained and none requires a change to the
workbench:

1. **Two `降至` tasks** (S002585, S002859, each `-5.57`). The supervisor's
   set-membership validator treats "增速降至5.57%" as a signed decline and
   flags a number that is not in the evidence. The workbench emits both signed
   and unsigned facts for decline wording, so the level claim binds. Regression
   `level_after_zhi_is_not_flagged` pins this on the real text. These are
   false alarms of the supervisor's validator, not workbench misses.
2. **立讯精密 S002475** annual forecast. The supervisor flags four range
   artifacts (`-199.2`, `-20.0`, `-16.71`, `-44.0`), produced by parsing the
   second endpoint of `190.90～199.20亿元`-style ranges as negative. The
   workbench fixed range-hyphen scanning and does not flag them. It does flag
   `25` and `44` from "两者差额约25-44亿元", a computed difference absent from
   the evidence — a true flag under F4, and one the set-membership validator
   missed.

After accounting for those two validator-side failure modes, workbench and
validator agree on every reportable value across the 16 written briefs.

## What this supports

A pilot on 16 real model-written briefs from one workflow, with the supervisor's
own validator as comparator. This is not a human-adjudicated corpus and not a
system-level precision estimate. The 50 explicit-blank briefs are evidence of
the no-fabrication failure path, not of numeric checking.
