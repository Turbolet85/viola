@leaf_group group=test-plan+obs-plan
@leaf_read leaf=.claude/rules/observability.md lines=47
last: - 2026-11-28: A new `ObsEvent` moves three lists, not two: b
@leaf_edit n=1 leaf=.claude/rules/observability.md line=40 class=stale
leaf-text: the eight CLI frame verbs (`send`, `wait`, `last`, `answer`, `pause`, `release`, `link`, `unlink`; `link` / `unlink` into the driven instance's `cli-<driven>.ndjson`)
source: ctr-aeg4yl52 «The nine CLI frame verbs write it at WARN with exit 21, during connect, on a server of another euid, not the recorded wrapper, or an unverifiable check, with no pid, start time, path or endpoint.»
replace-with: the nine CLI frame verbs (`send`, `wait`, `last`, `answer`, `pause`, `release`, `link`, `unlink`, `switch`; `link` / `unlink` into the driven instance's `cli-<driven>.ndjson`)
@leaf_edit n=2 leaf=.claude/rules/observability.md line=42 class=stale
leaf-text: never the key's bytes or any typed text and by the child verb's own `cli` process log.
source: dec-xthi4gwx «A console action opens no span of its own; it is observed by the console's console-action line and the child verb's own cli process log, the console running each verb as a child of its own executable, one at a time.»
replace-with: never the key's bytes or any typed text; a console action is also observed by the child verb's own `cli` process log.
