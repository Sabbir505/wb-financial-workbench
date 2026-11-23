# Blind adjudication agreement — upstream pilot, 2026-11-23 (final)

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
| Checker ok | 49 | 0 |
| Checker mismatch | 0 | 0 |

Checker `unsupported` 2 and independent `unsupported` 2 agree on the two
computed-difference claims. Agreement 51/51.

The first score on this sheet had 11 checker false mismatches. They were fixed
2026-11-23 in `wb-core/src/binding.rs`: prose growth facts now inherit the base
account from the same clause, falling back to the preceding clause at a
sentence boundary; the growth cues `增` and `降` are recognised; and the alias
`归母` maps to net profit. Regression:
`guardrail::tests::growth_fact_inherits_account_from_preceding_clause` was red
with 4 false mismatches and is green. Full suite 142 tests green.

## What this supports

Agreement on 51 value and binding verdicts from one workflow and one model run,
with a model adjudicator. This is a pilot, not a human-adjudicated corpus and
not a system-level precision estimate. Report the agreement with that
limitation attached. The 7 briefs and 51 claims are still far short of the
50–100 brief independent corpus Chapter 6 needs.
