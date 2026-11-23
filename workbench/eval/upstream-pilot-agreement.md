# Blind adjudication agreement — upstream pilot, 2026-11-23

Adjudicator: `blind-subagent-v1`, a fresh-context agent with no access to the
checker source, the result report, or the non-blind sheet. It worked from
`ADJUDICATOR_BRIEF.md`, the blind CSV and the frozen evidence packs only. This
is a model adjudicator, not a human; report it as such.

Input: 51 numeric claims in 7 model-written briefs.
Labelled sheet: `upstream-adjudication-sheet-labeled.csv`.

## Value verdict

| | Independent pass | Independent flag |
|---|---:|---:|
| Checker pass | 49 | 0 |
| Checker flag | 0 | 2 |

Agreement 51/51. Both flagged claims are computed differences absent from the
evidence: 斯迪克 `1652` (6693.78 − 5042.06 万元) and 永冠 `2460`
(3129.34 − 669.78 万元). Both are `DERIVABLE_DIFF`. Under the F4 rule they are
true positives; the supervisor's README calls them false positives.

## Binding verdict (advisory, not in the acceptance metric)

| | Independent ok | Independent mismatch |
|---|---:|---:|
| Checker ok | 38 | 0 |
| Checker mismatch | 11 | 0 |

Checker `unsupported` 2 and independent `unsupported` 2 agree on the two
computed-difference claims.

All 11 disagreements are checker false mismatches. In every case the evidence
fact label is the growth word "同比增长" instead of the account named in the
same clause. The claim resolves to the account (营业收入, 归母净利润, 扣非净利润,
在建工程, 经营活动现金流量净额), the fact resolves to `yoy_first` with no base
metric, and the resolver reports an account mismatch. The claim is correct in
all 11 cases; the independent adjudicator marked them `ok`. This is a defect in
the advisory binding layer on prose-derived growth facts, not a finding about
the value check.

## What this supports

Agreement on the value verdict over 51 claims from one workflow and one model
run. This is a pilot with a model adjudicator, not a human-adjudicated corpus
and not a system-level precision estimate. The 49/49 value agreement should be
reported with that limitation attached. The binding disagreement must be fixed
or documented before any binding-recall figure is quoted.
