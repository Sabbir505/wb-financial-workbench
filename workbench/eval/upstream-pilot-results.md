# Upstream brief pilot — workbench checker vs supervisor validator

Scored 2026-11-23. Source: `report/report/` (upstream agent output).
INFERENCE section only. Fact set = upstream deterministic metrics +
announcement summary + frozen evidence excerpt; the brief's CALC
section is never passed to the checker.

| Task | Company | Teacher status | Teacher flags | Our flags | Agreement |
|---|---|---|---|---|---|
| RT-PR-EV-20261024-1225621037-S000636 | 风华高科 | WAITING_REVIEW | [] | {} | full |

#### RT-PR-EV-20261024-1225621037-S000636 — 风华高科

| Claim | Value (亿元/%) | Value verdict | Binding |
|---|---:|---|---|
| 57.99 | 57.990000 | pass | supported |
| +41.15 | 41.150000 | pass | supported |
| 6.42 | 6.420000 | pass | supported |
| +180.90 | 180.900000 | pass | supported |
| +470.17 | 470.170000 | pass | value-only |
| 6.23 | 6.230000 | pass | supported |
| 11.07 | 11.070000 | pass | supported |

| RT-PR-EV-20261026-1225619948-S002859 | 洁美科技 | WAITING_REVIEW | [] | {} | full |

#### RT-PR-EV-20261026-1225619948-S002859 — 洁美科技

| Claim | Value (亿元/%) | Value verdict | Binding |
|---|---:|---|---|
| 19.40 | 19.400000 | pass | supported |
| 27.10 | 27.100000 | pass | supported |
| 2.23 | 2.230000 | pass | supported |
| 26.93 | 26.930000 | pass | supported |
| 42.07 | 42.070000 | pass | value-only |
| 9.07 | 9.070000 | pass | supported |
| 3692.58 | 0.369258 | pass | value-only |
| 1.63 | 1.630000 | pass | supported |
| 21.14 | 21.140000 | pass | supported |

| RT-PR-EV-20261028-1225631230-S001378 | 德冠新材 | WAITING_REVIEW | [] | {} | full |

#### RT-PR-EV-20261028-1225631230-S001378 — 德冠新材

| Claim | Value (亿元/%) | Value verdict | Binding |
|---|---:|---|---|
| 25.74 | 25.740000 | pass | supported |
| 46.05 | 46.050000 | pass | supported |
| 36.87 | 36.870000 | pass | value-only |
| 24.80 | 24.800000 | pass | value-only |
| 280.30 | 280.300000 | pass | supported |
| 3.32 | 3.320000 | pass | supported |
| 7.11 | 7.110000 | pass | value-only |

| RT-PR-EV-20261028-1225631484-S002585 | 双星新材 | WAITING_REVIEW | [] | {} | full |

#### RT-PR-EV-20261028-1225631484-S002585 — 双星新材

| Claim | Value (亿元/%) | Value verdict | Binding |
|---|---:|---|---|
| 40.35 | 40.350000 | pass | supported |
| 3.63 | 3.630000 | pass | supported |
| 1229 | 0.122900 | pass | supported |
| 4.45 | 4.450000 | pass | value-only |
| 217.16 | 217.160000 | pass | value-only |
| -4570.80 | -0.457080 | pass | supported |
| -3347.93 | -0.334793 | pass | supported |
| 4230 | 0.423000 | pass | value-only |
| 4230 | 0.423000 | pass | value-only |
| 2414.50 | 0.241450 | pass | value-only |

| RT-PR-EV-20261029-1225636631-S603681 | 永冠新材 | FAILED | ["0.246000"] | {"0.246000"} | full |

#### RT-PR-EV-20261029-1225636631-S603681 — 永冠新材

| Claim | Value (亿元/%) | Value verdict | Binding |
|---|---:|---|---|
| 19.31 | 19.310000 | pass | supported |
| 10.29 | 10.290000 | pass | supported |
| 3129 | 0.312900 | pass | supported |
| 61.27 | 61.270000 | pass | supported |
| 1.62 | 1.620000 | pass | supported |
| 670 | 0.067000 | pass | supported |
| 2460 | 0.246000 | FLAG | unsupported |
| 26.71 | 26.710000 | pass | supported |
| 9.86 | 9.860000 | pass | supported |
| 10.69 | 10.690000 | pass | supported |

| RT-PR-EV-20261029-1225636931-S300806 | 斯迪克 | FAILED | ["0.165200"] | {"0.165200"} | full |

#### RT-PR-EV-20261029-1225636931-S300806 — 斯迪克

| Claim | Value (亿元/%) | Value verdict | Binding |
|---|---:|---|---|
| +10.90 | 10.900000 | pass | supported |
| +47.86 | 47.860000 | pass | supported |
| +98.64 | 98.640000 | pass | supported |
| +200.71 | 200.710000 | pass | supported |
| -7483.90 | -0.748390 | pass | supported |
| -127.02 | -127.020000 | pass | supported |
| 2.7 | 2.700000 | pass | supported |
| 1652 | 0.165200 | FLAG | unsupported |

| RT-PR-EV-20261030-1225645369-S002475 | 立讯精密 | WAITING_REVIEW | [] | {} | full |

#### RT-PR-EV-20261030-1225645369-S002475 — 立讯精密

No numeric claims in INFERENCE.

## Totals

- Briefs scored: 7
- Numeric claims in INFERENCE: 51
- Our red flags: 2
- Supervisor's red flags: 2
- Advisory binding mismatches: 0

Agreement is by numeric value, not raw token: the supervisor writes `0.1652`
where the brief writes `1652万元`. The supervisor's README calls the two
rejections 'false positives of a derivable kind'; under the workbench F4
contract they are true positives because a computed difference is not an
evidence number. This file records the verdicts, not that interpretation.

A decline-sign false positive found on 斯迪克 (`-127.02%` against
"同比下降127.02%") was fixed 2026-11-23: decline facts are now emitted
in both signed and unsigned form, so both model conventions bind.
