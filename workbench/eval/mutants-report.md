# Error-class detection on subtle mutants

399 mutants from 141 upstream claims. Evidence packs unchanged.
Each mutant changes value, period, scope, unit/scale or sign of one claim.
Detection means the mutated claim is a value violation or a binding mismatch.

| Class | Mutants | Detected | Rate | Value flags | Binding mismatches | Token not scanned |
|---|---:|---:|---:|---:|---:|---:|
| period | 17 | 9 | 52.9% | 0 | 9 | 0 |
| scope | 40 | 26 | 65.0% | 2 | 24 | 0 |
| sign | 141 | 119 | 84.4% | 119 | 0 | 2 |
| unit_scale | 60 | 37 | 61.7% | 37 | 0 | 0 |
| value | 141 | 128 | 90.8% | 127 | 1 | 0 |

## Misses by class (first five)

### period

- claim 24.80 -> 24.80, binding value-only
  task RT-PR-EV-20261028-1225631230-S001378 (CSV line 51)
- claim -24.80 -> -24.80, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (CSV line 73)
- claim 24.80 -> 24.80, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (CSV line 107)
- claim 670 -> 670, binding supported
  task RT-PR-EV-20261029-1225636631-S603681 (CSV line 208)
- claim 5.57 -> 5.57, binding supported
  task RT-PR-EV-20261029-1225636931-S002859 (CSV line 284)

### scope

- claim 26.93 -> 26.93, binding supported
  task RT-PR-EV-20261026-1225619948-S002859 (CSV line 28)
- claim +25.74 -> +25.74, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (CSV line 60)
- claim +46.05 -> +46.05, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (CSV line 66)
- claim +36.87 -> +36.87, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (CSV line 70)
- claim 36.87 -> 36.87, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (CSV line 104)

### sign

- claim 21.14 -> -21.14, binding supported
  task RT-PR-EV-20261026-1225619948-S002859 (CSV line 42)
- claim 24.80 -> -24.80, binding value-only
  task RT-PR-EV-20261028-1225631230-S001378 (CSV line 52)
- claim 7.11 -> -7.11, binding value-only
  task RT-PR-EV-20261028-1225631230-S001378 (CSV line 58)
- claim -24.80 -> 24.80, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (CSV line 75)
- claim -7.11 -> 7.11, binding value-only
  task RT-PR-EV-20261028-1225631230-S300566 (CSV line 83)

### unit_scale

- claim 21.14 -> 21.14, binding supported
  task RT-PR-EV-20261026-1225619948-S002859 (CSV line 41)
- claim -7.11 -> -7.11, binding value-only
  task RT-PR-EV-20261028-1225631230-S300566 (CSV line 82)
- claim 25.74 -> 25.74, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (CSV line 90)
- claim 30.60 -> 30.60, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (CSV line 98)
- claim 7.11 -> 7.11, binding value-only
  task RT-PR-EV-20261028-1225631230-S300806 (CSV line 116)

### value

- claim +470.17 -> +472.17, binding supported
  task RT-PR-EV-20261024-1225621037-S000636 (CSV line 12)
- claim 6.23 -> 6.42, binding supported
  task RT-PR-EV-20261024-1225621037-S000636 (CSV line 15)
- claim 280.30 -> 282.30, binding supported
  task RT-PR-EV-20261028-1225631230-S001378 (CSV line 53)
- claim +280.30 -> +282.30, binding supported
  task RT-PR-EV-20261028-1225631230-S300566 (CSV line 84)
- claim 280.30 -> 282.30, binding supported
  task RT-PR-EV-20261028-1225631230-S300806 (CSV line 118)

## Miss binding verdicts

| Class | Misses | Supported | Value-only |
|---|---:|---:|---:|
| period | 8 | 7 | 1 |
| scope | 14 | 14 | 0 |
| sign | 22 | 14 | 6 |
| unit_scale | 23 | 17 | 6 |
| value | 13 | 11 | 2 |

Interpretation. These are deterministic coverage probes, not human-error accuracy.
Sign misses can occur where both-signed decline facts make the flip equivalent
by design. Value misses can occur when the mutated number equals another number
already present in the evidence pack. Scope and unit misses must be interpreted
from the binding-verdict table above; they are not assumed to be abstentions.
No claim about human detection follows from these rates.
