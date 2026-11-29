@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=47
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=45
last: - `doc:architecture` §Standard Contracts (Wrapper channel fr
@leaf_read leaf=.claude/docs/services/viola-core.md lines=43
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` · 
@leaf_edit n=1 leaf=.claude/docs/conventions.md line=40 class=omission
leaf-text: the revive places its window on the workspace a real snapshot recorded)
source: ctr-fgftcrwe «under it the revive places its window on the workspace a real snapshot recorded, else none; without it there is no window step and the revive records, unplaced, the window its start reads.»
replace-with: the revive places its window on the workspace a real snapshot recorded, else none; without it there is no window step and the revive records, unplaced, the window its start reads)
@leaf_edit n=2 leaf=.claude/docs/services/viola-core.md line=20 class=stale
leaf-text: one line after `launch` only when started under `--origin`
source: ctr-t3m4inxx «The wrapper appends one `window` line with `source: wrapper` after the `launch` line, only when started under --origin or when a start's read found its window, and again after a switch's `launch` line»
replace-with: one line after `launch` only when started under `--origin` or when a start's read found its window
