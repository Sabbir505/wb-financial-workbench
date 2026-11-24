# Error-class detection on subtle mutants

400 mutants from 141 upstream claims. Evidence packs unchanged.
Each mutant changes value, period, scope, unit/scale or sign of one claim.
Detection means the mutated claim is a value violation or a binding mismatch.

| Class | Mutants | Detected | Rate | Value flags | Binding mismatches | Token not scanned |
|---|---:|---:|---:|---:|---:|---:|
| period | 17 | 9 | 52.9% | 0 | 9 | 0 |
| scope | 41 | 26 | 63.4% | 2 | 24 | 0 |
| sign | 141 | 117 | 83.0% | 117 | 0 | 4 |
| unit_scale | 60 | 37 | 61.7% | 37 | 0 | 0 |
| value | 141 | 126 | 89.4% | 125 | 1 | 2 |

## Misses by class (first five)

### period

- claim 24.80 -> 24.80, binding value-only
  task RT-PR-EV-20261028-1225631230-S001378 (row 50)
- claim -24.80 -> -24.80, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (row 72)
- claim 24.80 -> 24.80, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (row 106)
- claim 670 -> 670, binding supported
  task RT-PR-EV-20261029-1225636631-S603681 (row 207)
- claim 5.57 -> 5.57, binding supported
  task RT-PR-EV-20261029-1225636931-S002859 (row 283)

### scope

- claim 26.93 -> 26.93, binding supported
  task RT-PR-EV-20261026-1225619948-S002859 (row 27)
- claim +25.74 -> +25.74, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (row 59)
- claim +46.05 -> +46.05, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (row 65)
- claim +36.87 -> +36.87, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (row 69)
- claim 36.87 -> 36.87, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (row 103)

### sign

- claim 21.14 -> -21.14, binding supported
  task RT-PR-EV-20261026-1225619948-S002859 (row 41)
- claim 24.80 -> -24.80, binding value-only
  task RT-PR-EV-20261028-1225631230-S001378 (row 51)
- claim 7.11 -> -7.11, binding value-only
  task RT-PR-EV-20261028-1225631230-S001378 (row 57)
- claim -24.80 -> 24.80, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (row 74)
- claim -7.11 -> 7.11, binding value-only
  task RT-PR-EV-20261028-1225631230-S300566 (row 82)

### unit_scale

- claim 21.14 -> 21.14, binding supported
  task RT-PR-EV-20261026-1225619948-S002859 (row 40)
- claim -7.11 -> -7.11, binding value-only
  task RT-PR-EV-20261028-1225631230-S300566 (row 81)
- claim 25.74 -> 25.74, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (row 89)
- claim 30.60 -> 30.60, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (row 97)
- claim 7.11 -> 7.11, binding value-only
  task RT-PR-EV-20261028-1225631230-S300806 (row 115)

### value

- claim +470.17 -> +472.17, binding supported
  task RT-PR-EV-20261024-1225621037-S000636 (row 11)
- claim 6.23 -> 6.42, binding supported
  task RT-PR-EV-20261024-1225621037-S000636 (row 14)
- claim 280.30 -> 282.30, binding supported
  task RT-PR-EV-20261028-1225631230-S001378 (row 52)
- claim +280.30 -> +282.30, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (row 83)
- claim 280.30 -> 282.30, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (row 117)

Interpretation. These are deterministic coverage probes, not human-error accuracy.
Period detection improved after adding clause-level period inheritance to
prose facts, but 8 of 17 swaps remain undetected; those cases need per-claim
review and are not claimed as covered. Sign misses are expected where
both-signed decline facts make
the flip equivalent by design. Several value misses occur because the mutated
number equals another number already present in the evidence pack, for example
6.23 changed to 6.42 where 6.42 is a listed net-profit value; the checker then
reports a value match. Scope and unit misses largely occur where the fact or
the claim gives no comparable cue and binding abstains with value-only.
No claim about human detection follows from these rates.
