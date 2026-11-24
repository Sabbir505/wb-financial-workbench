# Four independent adjudicators on the 141-claim sheet, 2026-11-24

Each adjudicator was a fresh subagent with a distinct specialty identity, no
access to checker or scorer code, no result reports, and no visibility of the
other adjudicators' outputs. All worked from `ADJUDICATOR_BRIEF_FULL.md`, the
blind CSV and the frozen inputs in `report(1)/report/`.

| Identity | Output file | Value flags |
|---|---|---:|
| Forensic Accounting Auditor | `upstream-full-sheet-adjudicated-auditor.csv` | 6 |
| Financial Disclosure Compliance Reviewer | `upstream-full-sheet-adjudicated-compliance.csv` | 6 |
| Data Provenance Engineer | `upstream-full-sheet-adjudicated-provenance.csv` | 6 |
| Bilingual Financial Analyst | `upstream-full-sheet-adjudicated-bilingual.csv` | 6 |
| (earlier) blind-subagent-v2 | `upstream-full-sheet-adjudicated.csv` | 6 |

## Value verdict

All five adjudicators and the checker produce **identical** value labels on all
141 claims: 135 pass, 6 flag. The six flags are the derived differences
`2460`, `1652` Ã—2, `1650`, `25` and `44`. Unanimity on value labelling is strong
evidence that the F4 rule is being applied consistently.

## Binding verdict

Four of the five adjudicators and the checker agree on all 141 binding labels
(135 ok, 6 unsupported). The Data Provenance Engineer disagrees on 80 rows in
9 briefs, marking them `mismatch` / `WRONG_ACCOUNT` because the brief subject
company differs from the company named in the frozen announcement.

That adjudicator applied a company-identity dimension that the workbench
contract does not define. Binding covers metric, base metric, period, scope and
unit. Company identity is not one of them, so the checker's `ok` is correct per
spec. The dissent is nonetheless valuable: it surfaced a real data defect.

## Upstream data defect found during the check

41 of the 66 briefs have a subject company that differs from the company named
in their own frozen announcement. Examples: brief `...S300566` is titled
æ¿€æ™ºç§‘æŠ€ while its evidence announcement is å¾·å† æ–°æ; brief `...S001378` is
titled å¾·å† æ–°æ while its evidence announcement is æ–¯è¿ªå…‹. This looks like a
fan-out association error in the upstream export, where one event's
announcement was paired with several company tasks.

Consequences:

- The numeric claims still trace to the numbers in the frozen evidence, so the
  value verdicts above stand.
- The brief titles and company profiles cannot be trusted for entity-level
  claims. Report this as an upstream data-quality limitation and ask the
  supervisor to confirm the intended association before any entity-level
  analysis.
- The workbench has no company-identity binding dimension; adding one would be
  a contract change, not a bug fix.

## What this supports

Five independent labellings agree unanimously on every value verdict across
141 real model-written claims. This is the strongest label agreement available
here, but all adjudicators are language models, not humans. It replaces the
single-adjudicator pilot with a multi-rater check; it does not replace human
adjudication.

