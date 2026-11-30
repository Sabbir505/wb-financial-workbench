# Guardrail on/off reviewer simulation

This is an LLM-reviewer baseline, not a human-subject study. It measures whether
showing the deterministic flag changes a model reviewer's numeric-traceability
labels on the same 141 claims.

## Conditions

- OFF: `baseline-off-blind.csv`. No checker verdict or hint is visible.
- ON: `baseline-on-guardrail.csv`. Checker value verdict, binding verdict and
  hint are visible, as they are in the desktop detail view.

Both conditions use the same frozen evidence packs in `report(2)/report/evidence/`.
Only the authoritative Chinese brief in `report(2)/report/briefs/` may be read
for context. Never use the brief's CALCULATION section as evidence.

## Label rule

For each claim, output exactly `pass` or `flag`.

- `pass`: the number is listed in the frozen evidence, within 1% relative or
  0.02 percentage points for percentages. Decline wording and a signed claim
  are equivalent. Range endpoints are positive numbers.
- `flag`: no listed evidence number matches. A computed difference or ratio is
  not evidence, even when its arithmetic is correct.

The ON condition may use the checker flag as decision support, but the final
label is the reviewer's own. Do not simply copy the checker column without
checking the evidence.

## Output

Fill the empty label columns in the assigned CSV. Set `adjudicator` to the
identity given in the prompt. Use `reason_code` from: `TRACE_AMOUNT`, `TRACE_PCT`,
`ROUNDED`, `DERIVABLE_DIFF`, `DERIVABLE_RATIO`, `UNTRACEABLE`, `SIGN_CONVENTION`,
`RANGE_NOTATION`, `WRONG_ACCOUNT`, `WRONG_PERIOD`, `WRONG_SCOPE`. Put uncertainty
in `notes`. Preserve row order and header.

Do not read the other condition's CSV, any result report, checker source code,
or another reviewer's output.
