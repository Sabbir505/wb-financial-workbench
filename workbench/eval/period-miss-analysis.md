# Period mutant misses — classification, 2026-11-24

Eight of 17 period mutants remain undetected after clause-level period
inheritance. Each was inspected against the mutated clause, the claim cue and
the matched fact period.

| Task suffix | Claim | Verdict | Classification |
|---|---|---|---|
| S001378 | 24.80 | value-only | Checker gap: matched fact period unknown, so Q2 is not comparable |
| S300566 | -24.80 | supported | Checker gap: matched fact period unknown |
| S300806 | 24.80 | supported | Checker gap: matched fact period unknown |
| S603681 | 670 | supported | Checker gap: matched value is a rounded 669.78 fact whose period is unknown |
| S002859 | 5.57 | supported | Mutant artifact: claim cue still resolves Q3 although the clause text was changed to Q2 |
| S002859 | 4.41 | supported | Mutant artifact: claim cue still resolves Q3 |
| S300566 | 5.6 | supported | Mutant artifact: claim cue still resolves Q3 |
| S300566 | 4.4 | supported | Mutant artifact: claim cue still resolves Q3 |

## Why the announcement fallback was reverted

A fallback period derived from announcement metadata was implemented and
tested. It raised period detection to 13/17 but introduced 37 false binding
mismatches on the real 141 claims, because a single reporting period cannot be
applied to prose facts that mix cumulative M9 and single-quarter Q3 figures.
A narrower version still left 17 false mismatches. The fallback was removed.
The stable code keeps only clause-level inheritance: 9/17 period mutants
detected, with value and binding agreement still 141/141.

## Consequence

The four checker gaps are real coverage limits: facts with no period cue cannot
be checked against a changed period. They are documented as threats to validity.
The four artifacts show that the mutant generator can edit a Q3 token that is
not the cue the checker ultimately uses; those rows are not evidence of checker
failure.
