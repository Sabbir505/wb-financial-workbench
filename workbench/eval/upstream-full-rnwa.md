# Paired value/binding verdicts and RNWA

Source: `upstream-full-sheet.csv`, 141 claims from 16 LLM-written upstream briefs.
V=1 means value pass; B=1 means no binding mismatch (supported or value-only).
Binding is positively established only for Supported; ValueOnly is an abstention.
B=0 means mismatch or unsupported. Entity is derived from frozen upstream
metadata and brief titles; it is not part of the current binding verdict.

## 2x2 table

| | B=1 | B=0 | Total |
|---|---:|---:|---:|
| V=1 | 135 | 0 | 135 |
| V=0 | 0 | 6 | 6 |
| Total | 135 | 6 | 141 |

Observed RNWA count (V=1,B=0): 0/135 value-pass claims
Observed RNWA proportion among value-pass claims: 0.0000
Positively Supported among value-pass claims: 118/135 (87.4%)
ValueOnly abstentions among value-pass claims: 17/135 (12.6%)
The zero is an observed mismatch proportion, not an independently estimated selective risk.

## Entity field

Scored written briefs with brief subject != announcement company: 9/16
Claims affected: 82/141
Value-pass claims in entity-mismatched briefs: 80
The updated upstream manifest classifies 39/66 briefs as transmission arms.

## Interpretation

The paired table contains no RNWA cells. This is structural: `check_with_facts`
returns Unsupported when no value match exists, so binding is not independent of
value as it is in NumTrace. A zero RNWA here is not evidence that wrong-account
errors are absent. The entity field shows that 9 of the 16 scored written
briefs (80 value-pass claims) have a research subject different from the
announcement company. The supervisor confirms these are intended transmission
arms: the numbers belong to the announcement company, and the old titles did
not disclose the frame. The new manifest carries arm metadata (39/66
transmission); a naive title parser counted 41 because of title edge cases.
Company identity is a metadata-verification question, not a numeric acceptance
criterion.

No claim about reviewer behaviour follows from this table. No human labels,
no human guardrail-on/off baseline, and no Support verdict are present. An LLM
reviewer on/off simulation is reported separately in baseline-results.md.
