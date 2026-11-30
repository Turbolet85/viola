@leaf_group group=architecture-4
@leaf_read leaf=.claude/rules/events.md lines=40
last: - 2026-10-16: A snapshot field that a reader expects once an
@leaf_edit n=1 leaf=.claude/rules/events.md line=31 class=omission
leaf-text: CLI `send` / `wait` / `last` / `answer` / `pause` / `release` / `link` / `unlink`,
source: ctr-wzinpktt «On send, wait, last, answer, pause, release, link, unlink and switch a refused socket directory exits 21 and writes one process-exit line at WARN with exit_code 21, detail socket-dir-refused and during connect»
replace-with: CLI `send` / `wait` / `last` / `answer` / `pause` / `release` / `link` / `unlink` / `switch`,
@leaf_edit n=2 leaf=.claude/rules/events.md line=21 class=omission
leaf-text: At most one dialog pending per instance.
source: dec-xjyi7ke2 «At most one dialog is pending per instance; a dialog hook arriving while another is pending is answered null at once so it renders for the human, and its event is still logged with its own dialog_id.»
replace-with: At most one dialog pending per instance: a dialog hook arriving while another is pending is answered `null` at once, so it renders for the human, and its event is still logged with its own `dialog_id`.
