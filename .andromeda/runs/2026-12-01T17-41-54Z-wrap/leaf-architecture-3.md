@leaf_group group=architecture-3
@leaf_read leaf=.claude/docs/services/viola.md lines=58
last: - `doc:architecture` · `.claude/rules/api.md` · `.claude/rul
@leaf_read leaf=.claude/docs/stack.md lines=66
last: 5. Commit as `chore: bump {tool} to {version}`
@leaf_read leaf=.claude/docs/workflow.md lines=67
last: This project uses a **reference-based** CLAUDE.md architectu
@leaf_edit n=1 leaf=.claude/docs/services/viola.md line=33 class=omission
leaf-text: sends `hook.event` as a request and waits, inside its one hook deadline, for the wrapper's `null` reply
source: dec-hielejn6 «A spine-tier or SessionEnd hook writes hook.event as a request once connected and waits, inside its one hook deadline, for the wrapper's null reply written after the event line is appended»
replace-with: writes `hook.event` as a request once connected, always, even past the deadline (each blocked send moving no byte for 500 ms is cut, failing open with the `send-deadline` detail and no direct append), and waits, inside its one hook deadline, only for the wrapper's `null` reply
