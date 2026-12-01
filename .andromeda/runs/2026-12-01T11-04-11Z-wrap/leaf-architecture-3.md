@leaf_group group=architecture-3
@leaf_read leaf=.claude/docs/services/viola.md lines=58
last: - `doc:architecture` · `.claude/rules/api.md` · `.claude/rules
@leaf_read leaf=.claude/docs/stack.md lines=66
last: 5. Commit as `chore: bump {tool} to {version}`
@leaf_read leaf=.claude/docs/workflow.md lines=67
last: This project uses a **reference-based** CLAUDE.md architectu
@leaf_edit n=1 leaf=.claude/docs/services/viola.md line=33 class=omission
leaf-text: The hook fails open (exit 0, silent), and `SessionEnd` appends directly.
source: dec-hielejn6 «A spine-tier or SessionEnd hook sends hook.event as a request and waits, inside its one hook deadline, for the wrapper's null reply written after the event line is appended»
replace-with: The hook fails open (exit 0, silent), and `SessionEnd` appends directly, only when its frame was never sent. A spine-tier or SessionEnd hook that reaches the wrapper sends `hook.event` as a request and waits, inside its one hook deadline, for the wrapper's `null` reply written after the event line is appended, so sequential spine hooks land in order; an async-tier hook keeps the id-less unanswered notification.
