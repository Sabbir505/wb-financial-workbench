# Experiment §2.4c — six-scenario replay

Each scenario ran against a fresh mock service over real HTTP.

| Scenario | Expected | Observed | Result |
|---|---|---|---|
| normal | WAITING_REVIEW → SUCCEEDED receipt | WAITING_REVIEW → SUCCEEDED | PASS |
| duplicate | replay identical receipt; new key on SUCCEEDED → 409 | same_receipt=true, conflict=true | PASS |
| correction | v2 receipt, v1 preserved, revised text clean | version=Some(2), v1_preserved=true, flags=[] | PASS |
| missing data | WAITING_DATA loaded, not reviewable, review → 409 | status=WAITING_DATA, reviewable=false, conflict=true | PASS |
| out of scope | IGNORED loaded, not reviewable, review → 409 | status=IGNORED, reviewable=false, conflict=true | PASS |
| injected numeric error | 1652万 model-computed difference flagged | ["-127.02", "1652"] | PASS |

Passed 6/6 scenarios.
