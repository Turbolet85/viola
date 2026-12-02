@leaf_group group=architecture-3
@leaf_read leaf=.claude/docs/services/viola.md lines=58
last: - `doc:architecture` · `.claude/rules/api.md` · `.claude/rules/
@leaf_read leaf=.claude/docs/stack.md lines=66
last: 5. Commit as `chore: bump {tool} to {version}`
@leaf_read leaf=.claude/docs/workflow.md lines=67
last: This project uses a **reference-based** CLAUDE.md architecture
@leaf_edit n=1 leaf=.claude/docs/services/viola.md line=33 class=omission
leaf-text: a cut write fails open with the `send-deadline` detail and no direct append)
source: ctr-wcemv65z «Sync within about 1 s: the channel, else, only when the frame was never sent, a direct try-lock append of the event, else nothing; its frame never blocks on the write, so it fails open as deadline or channel-unreachable, never send-deadline»
replace-with: a cut write fails open with the `send-deadline` detail and no direct append; a SessionEnd frame never blocks on the write, so it fails open as `deadline` or `channel-unreachable`, never `send-deadline`)
