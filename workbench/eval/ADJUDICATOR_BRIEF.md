# Blind adjudication brief

You are labelling numeric claims in seven machine-written financial-research
briefs. Work only from the blind CSV and the frozen evidence packs. Do **not**
read any checker source code, test code, result report, or the non-blind
adjudication sheet. Decide from the evidence yourself.

## Inputs

- `workbench/eval/upstream-adjudication-sheet-blind.csv` — one row per numeric
  claim. Columns `independent_value_label`, `independent_binding_label`,
  `reason_code`, `adjudicator`, `notes` are empty. Fill them.
- `report/report/evidence/<task_id>.evidence.json` — the frozen inputs for each
  brief. Use `announcement.summary`, `evidence[0].excerpt` and
  `deterministic_metrics`. Do not use the brief's CALCULATION section.
- `report/report/briefs/<task_id>.brief.md` — only if you need the sentence
  containing the claim. The claim text itself is in the CSV.

## Value label

Use exactly `pass` or `flag`.

- `pass` — the number is listed in the evidence (a deterministic metric or a
  number in the announcement/excerpt) within 1% relative / 0.02 percentage
  points absolute. Rounding is allowed. A decline written as "下降X%" and a
  claim written as "-X%" are the same number.
- `flag` — no listed evidence number is within tolerance. A difference or ratio
  the author computed from evidence numbers is **not** itself evidence and must
  be `flag`, even if the arithmetic is correct.

## Binding label

Use exactly `ok`, `mismatch`, or `unsupported`.

- `ok` — a matching evidence number exists and account, base metric, period and
  scope agree with the claim.
- `mismatch` — a matching number exists but one of those dimensions disagrees.
- `unsupported` — no matching number, so binding cannot be decided.

## Reason codes

One per row where relevant, otherwise empty.

`TRACE_AMOUNT`, `TRACE_PCT`, `ROUNDED`, `DERIVABLE_DIFF`, `DERIVABLE_RATIO`,
`UNTRACEABLE`, `WRONG_ACCOUNT`, `WRONG_PERIOD`, `WRONG_SCOPE`,
`SIGN_CONVENTION`.

## Output

Write your completed CSV to
`workbench/eval/upstream-adjudication-sheet-adjudicated.csv` with the same
columns and row order. Set `adjudicator` to a short identifier for yourself.
Do not modify the blind input file. Report any claim you were unsure about in
`notes` rather than guessing silently.
