# Experiment §2.4b — quadrant vs FIFO

Queue: 5 reviewable fixtures of 7 listed tasks. Fixed `now` = 2026-11-24T00:00:00.
Service time = 1 second per numeric claim in INFERENCE (declared
simulation assumption, not measured human review time).

| Mode | Mean cycle (s) | Flagged mean cycle (s) | Unflagged mean cycle (s) |
|---|---:|---:|---:|
| fifo | 25.00 | 34.00 | 11.50 |

#### fifo order

| Rank | Task | Priority | Flagged | Claims | Completion (s) |
|---:|---|---|---|---:|---:|
| 1 | RT-PR-EV-20261024-1225621037-S000636 | P3 | false | 7 | 7 |
| 2 | RT-PR-EV-20261026-1225619948-S002859 | P3 | false | 9 | 16 |
| 3 | RT-PR-EV-20261029-1225636631-S603681 | P1 | true | 10 | 26 |
| 4 | RT-PR-EV-20261029-1225636931-S300806 | P1 | true | 8 | 34 |
| 5 | RT-PR-EV-20261029-1225645718-S002475 | P1 | true | 8 | 42 |

| quadrant | 25.80 | 18.00 | 37.50 |

#### quadrant order

| Rank | Task | Priority | Flagged | Claims | Completion (s) |
|---:|---|---|---|---:|---:|
| 1 | RT-PR-EV-20261029-1225636631-S603681 | P1 | true | 10 | 10 |
| 2 | RT-PR-EV-20261029-1225636931-S300806 | P1 | true | 8 | 18 |
| 3 | RT-PR-EV-20261029-1225645718-S002475 | P1 | true | 8 | 26 |
| 4 | RT-PR-EV-20261024-1225621037-S000636 | P3 | false | 7 | 33 |
| 5 | RT-PR-EV-20261026-1225619948-S002859 | P3 | false | 9 | 42 |

Interpretation: this is a deterministic ordering comparison on a fixed
snapshot. It shows which policy moves flagged briefs forward and what
that costs the rest of the queue. It is not evidence about real review
time or reviewer behaviour.
