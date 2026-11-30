# Guardrail on/off LLM-reviewer baseline

Reference: unanimous five-adjudicator labels on 141 claims (135 pass, 6 flag).
This is an LLM-reviewer simulation, not a human-subject experiment.

| Condition | TP | FP | FN | TN | Recall | Precision | False-flag rate | Accuracy |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| off | 12 | 25 | 0 | 245 | 1.000 | 0.324 | 0.093 | 0.911 |
| on | 12 | 0 | 0 | 270 | 1.000 | 1.000 | 0.000 | 1.000 |
| baseline-off-analyst-a.csv | 6 | 10 | 0 | 125 | 1.000 | 0.375 | 0.074 | 0.929 |
| baseline-off-auditor-b.csv | 6 | 15 | 0 | 120 | 1.000 | 0.286 | 0.111 | 0.894 |
| baseline-on-compliance-a.csv | 6 | 0 | 0 | 135 | 1.000 | 1.000 | 0.000 | 1.000 |
| baseline-on-editor-b.csv | 6 | 0 | 0 | 135 | 1.000 | 1.000 | 0.000 | 1.000 |

OFF false-flag accounting: 10 unanimous, 5 split-vote, 15 in the any-reviewer union.
ON reviewers removed all 15 claims in the OFF false-flag union.

Interpretation: this compares model reviewers with and without visible checker flags.
It does not estimate human reviewer behaviour or automation bias.
