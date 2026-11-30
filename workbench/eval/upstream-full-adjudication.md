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
range. The supervisor's validator flags ten manifest values; its six extra flags
are the `降至` sign convention (two) and four range-notation artifacts, all
already documented in `upstream-full-agreement.md`. Only four of those ten appear
as positive claim-level labels in the scorer sheet; the other six are negative
parser artifacts.

## Binding verdict (advisory, not in the acceptance metric)

| | Independent ok | Independent mismatch |
|---|---:|---:|
| Checker ok | 135 | 0 |
| Checker mismatch | 0 | 0 |

Checker `unsupported` 6 and independent `unsupported` 6 agree on the six
computed differences. Agreement 141/141.

The first run had two checker false mismatches in base-account attribution:
`82.47` on S300806, where the evidence fact was labelled with the growth word
instead of 扣非净利润, and `+10.90` on S001378, where a compressed "two
accounts, two rates" clause paired the first rate to the wrong account. Both
were fixed 2026-11-24 in `binding.rs` (ordinal pairing within a sentence, and
identity comparison through a growth fact's base account). Regressions
`narrowing_rate_binds_to_its_account_on_both_sides` and
`paired_rates_bind_to_accounts_in_order` were red then green.

## What this supports

On 141 claims from 16 real model-written briefs, checker and blind adjudicator
agree on every value verdict. The initial binding disagreement was two false
mismatches from compressed prose; none remains after the fixes. This is still a
pilot: model adjudicator, one workflow, no human labels. Four of five adjudicators
agree on the collapsed binding labels; the checker's 135 non-mismatch claims
include 17 ValueOnly abstentions.
