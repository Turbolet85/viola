# Journal — implement 2026-11-30-version-done-check

- 2026-11-30T19:36:43Z — P2 firing 1: `gate.py run --only 1,2,3,4,5,6,7,8,9` (lint, the structural probe, targeted unit and integration entries, relied-row read and pin, host read), backgrounded; waiting on its completion notice.
- 2026-11-30T19:38:08Z — firing 1 read: entries 1-5, 7, 8 green, 9 recorded, 6 red (console_answer_plan_by_y: a plan approve on PermissionRequest has no body by design, decision_body; moved the case onto PreToolUse.plan-1.json). Firing 2: `--only 6`, waiting on its notice.
- 2026-11-30T19:38:34Z — firing 2 read: entry 6 green (6.2.log). Control firing: control-1.toml (switch-busy, console-busy, wait-end on entry 4; switch-busy-cli on entry 6) in the tool's clone, backgrounded; waiting on its notice.
- 2026-11-30T19:40:05Z — controls read: 4 holds (evidence/control-1.txt). Firing 3: `--only 9,10,11,12` (host read, then the harness unit, integration and e2e layers), backgrounded; waiting on its notice.
- 2026-11-30T19:42:00Z — firing 3 read: 9 recorded, 10/11/12 green. Firing 4: the bare block (every non-operator entry) on the final tree, backgrounded; waiting on its notice.
- 2026-11-30T19:44:51Z — firing 4 read: block green (11 green, 9 recorded). Operator entries 15/16/17 green (evidence/operator-readings.txt). Firing 5: `--operator 13` (pre-push: coverage run + gate), backgrounded; waiting on its notice.
- 2026-11-30T19:46:49Z — firing 5 read: entry 13 pre-push green (coverage 4691 passed, 0 failed, gate ok). Firing 6: `--operator 14` (profraw census, 40 runs on 4 workers), backgrounded; waiting on its notice.
