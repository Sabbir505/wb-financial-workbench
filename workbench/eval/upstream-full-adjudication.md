# Blind adjudication — full upstream package, 2026-11-24

Adjudicator: `blind-subagent-v2`, a fresh-context agent with no access to the
checker, scorer, result reports or the non-blind sheet. It worked from
`ADJUDICATOR_BRIEF_FULL.md`, the blind CSV and the frozen inputs in
`report(1)/report/` only. This is a model adjudicator, not a human.

Files: `upstream-full-sheet-blind.csv` (input),
`upstream-full-sheet-adjudicated.csv` (returned labels),
`upstream-full-sheet-labeled.csv` (merged with checker and supervisor verdicts).

## Value verdict

| | Independent pass | Independent flag |
|---|---:|---:|
| Checker pass | 135 | 0 |
| Checker flag | 0 | 6 |

Agreement 141/141. The six flags are all `DERIVABLE_DIFF`: `0.246`, `0.1652`
(×2), `0.165`, and the two endpoints `25` and `44` of the 立讯精密 difference
range. The supervisor's validator flags ten values; its four extra flags are
the `降至` sign convention (two) and the range-notation artifacts (two of the
four range values), all already documented in `upstream-full-agreement.md`.

## Binding verdict (advisory, not in the acceptance metric)

| | Independent ok | Independent mismatch |
|---|---:|---:|
| Checker ok | 133 | 0 |
| Checker mismatch | 2 | 0 |

Checker `unsupported` 6 and independent `unsupported` 6 agree on the six
computed differences. Agreement 139/141.

The two disagreements are both checker defects in base-account attribution from
prose, not genuine account mismatches:

- `RT-PR-EV-20261028-1225631484-S300806`, claim `82.47`: the brief writes
  "扣非亏损收窄82.47%" and the evidence writes "扣非净利润-4570.80万元，亏损
  同比收窄82.47%". Same account; the checker labels the evidence fact with the
  growth word instead of 扣非净利润.
- `RT-PR-EV-20261029-1225636931-S001378`, claim `+10.90`: the brief compresses
  two accounts and two rates into one clause — "营收24.83亿元、归母净利6693.78
  万元，同比+10.90%、+47.86%". The checker attributes +10.90 to 归母净利润;
  the evidence attributes it to 营业收入. The adjudicator's pairing is correct.

Both are advisory only; the value verdict is unaffected. Fix before quoting any
binding-recall figure.

## What this supports

On 141 claims from 16 real model-written briefs, checker and blind adjudicator
agree on every value verdict. The remaining binding disagreement is two false
mismatches from compressed prose. Still a pilot: model adjudicator, one
workflow, no human labels.
