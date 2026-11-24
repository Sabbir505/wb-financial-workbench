# Full upstream package — checker vs supervisor validator

Scored 2026-11-24 from `report(1)/report/`. 16 llm_written briefs scored;
50 explicit_blank briefs asserted to carry no numeric claims.
Facts come from the frozen inputs only; CALC is never passed in.

| Task | Status | Claims | Our flags | Supervisor flags | Missing | Extra |
|---|---|---:|---:|---:|---|---|
| RT-PR-EV-20261024-1225621037-S000636 | WAITING_REVIEW | 7 | 0 | 0 | [] | [] |
| RT-PR-EV-20261026-1225619948-S002859 | WAITING_REVIEW | 9 | 0 | 0 | [] | [] |
| RT-PR-EV-20261028-1225631230-S001378 | WAITING_REVIEW | 7 | 0 | 0 | [] | [] |
| RT-PR-EV-20261028-1225631230-S300566 | WAITING_REVIEW | 9 | 0 | 0 | [] | [] |
| RT-PR-EV-20261028-1225631230-S300806 | WAITING_REVIEW | 11 | 0 | 0 | [] | [] |
| RT-PR-EV-20261028-1225631484-S002585 | WAITING_REVIEW | 10 | 0 | 0 | [] | [] |
| RT-PR-EV-20261028-1225631484-S300806 | WAITING_REVIEW | 8 | 0 | 0 | [] | [] |
| RT-PR-EV-20261029-1225636631-S300806 | WAITING_REVIEW | 6 | 0 | 0 | [] | [] |
| RT-PR-EV-20261029-1225636631-S603681 | FAILED | 10 | 1 | 1 | [] | [] |
| RT-PR-EV-20261029-1225636931-S001378 | FAILED | 10 | 1 | 1 | [] | [] |
| RT-PR-EV-20261029-1225636931-S002585 | FAILED | 8 | 0 | 1 | [-5.57] | [] |
| RT-PR-EV-20261029-1225636931-S002859 | FAILED | 10 | 0 | 1 | [-5.57] | [] |
| RT-PR-EV-20261029-1225636931-S300566 | FAILED | 10 | 1 | 1 | [] | [] |
| RT-PR-EV-20261029-1225636931-S300806 | FAILED | 8 | 1 | 1 | [] | [] |
| RT-PR-EV-20261029-1225636931-S603681 | WAITING_REVIEW | 10 | 0 | 0 | [] | [] |
| RT-PR-EV-20261029-1225645718-S002475 | FAILED | 8 | 2 | 4 | [-199.2, -20.0, -16.71, -44.0] | [25.0, 44.0] |

## Totals

- Briefs scored: 16
- Numeric claims in INFERENCE: 141
- Our flags: 6
- Supervisor flags: 10
- Tasks in full agreement: 13/16
- Tasks with any disagreement: 3

The supervisor's validator is set-membership only; this checker has a
binding layer and both-signed decline facts. Agreement is by normalised
value, not raw token. The 50 explicit_blank briefs are excluded from
detection-rate denominators: they contain no numeric claims.
