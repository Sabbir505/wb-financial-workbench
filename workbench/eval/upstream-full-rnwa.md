# Paired value/binding verdicts and RNWA

Source: `upstream-full-sheet.csv`, 141 claims from 16 LLM-written upstream briefs.
V=1 means value pass; B=1 means binding supported or value-only (abstained).
B=0 means mismatch or unsupported. Entity is derived from frozen upstream
metadata and brief titles; it is not part of the current binding verdict.

## 2x2 table

| | B=1 | B=0 | Total |
|---|---:|---:|---:|
| V=1 | 135 | 0 | 135 |
| V=0 | 0 | 6 | 6 |
| Total | 135 | 6 | 141 |

RNWA count (V=1,B=0): 0
RNWA rate r_hat: 0.0000
Selective risk q_hat = RNWA / value-pass: 0.0000

## Entity field

Scored written briefs with brief subject != announcement company: 9/16
Claims affected: 82/141
Value-pass claims in entity-mismatched briefs: 80
Across the full 66-brief package, 41 briefs have this association defect.

## Interpretation

The paired table contains no RNWA cells. This is structural: `check_with_facts`
returns Unsupported when no value match exists, so binding is not independent of
value as it is in NumTrace. A zero RNWA here is not evidence that wrong-account
errors are absent. The entity field shows that 9 of the 16 scored written
briefs (80 value-pass claims) carry a company-association defect, while 41 of
all 66 briefs do. Company identity is currently outside the binding contract,
so those claims pass value and binding even though their brief subject names
a different company from the frozen announcement.

No claim about reviewer behaviour follows from this table. No human labels,
no guardrail-on/off baseline, and no Support verdict are present.
