# Blind adjudication brief — full 66-brief package

You are labelling numeric claims in machine-written financial-research briefs.
Decide from the evidence yourself. Do **not** read any checker or scorer source
code, any test file, any result or agreement report, or any `*-labeled` /
`*-adjudicated` sheet.

## Inputs

- `workbench/eval/upstream-full-sheet-blind.csv` — one row per numeric claim.
  The five rightmost columns are empty; fill them.
- `report(1)/report/briefs/<task_id>.brief.md` — the brief. Only the INFERENCE
  section matters; do not use its CALCULATION section as evidence.
- `report(1)/report/evidence/<task_id>.evidence.json` for the original seven
  tasks, or `<task_id>.bundle.json` for the rest. These are the frozen inputs.
  Use `announcement.summary` and `evidence[0].excerpt`. Some packs also contain
  `deterministic_metrics`; most do not.

## Value label — `pass` or `flag`

- `pass` — the number is listed in the frozen evidence (a deterministic metric
  or a number in the announcement/excerpt) within 1% relative / 0.02 percentage
  points absolute. Rounding is allowed. A decline written "下降X%" and a claim
  written "-X%" are the same number. A level written "增速降至X%" is the
  positive number X, not -X. Range endpoints are positive numbers, not signed
  values from the separator.
- `flag` — no listed evidence number is within tolerance. A difference or ratio
  the author computed from evidence numbers is not itself evidence and must be
  `flag`, even if the arithmetic is correct.

## Binding label — `ok`, `mismatch`, or `unsupported`

- `ok` — a matching evidence number exists and account, base metric, period and
  scope agree with the claim.
- `mismatch` — a matching number exists but one of those dimensions disagrees.
- `unsupported` — no matching number, so binding cannot be decided.

## Reason codes

One per row where relevant, otherwise empty: `TRACE_AMOUNT`, `TRACE_PCT`,
`ROUNDED`, `DERIVABLE_DIFF`, `DERIVABLE_RATIO`, `UNTRACEABLE`, `WRONG_ACCOUNT`,
`WRONG_PERIOD`, `WRONG_SCOPE`, `SIGN_CONVENTION`, `RANGE_NOTATION`, `LEVEL_VS_DECLINE`.

## Output

Write completed CSV to `workbench/eval/upstream-full-sheet-adjudicated.csv`
with the same header and row order, UTF-8. Set `adjudicator` to
`blind-subagent-v2`. Put any uncertainty in `notes`; do not guess silently.
Report only the path, row count and a short summary of flagged claims. Do not
report agreement statistics — you have no access to checker verdicts.
