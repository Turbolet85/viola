@leaf_group group=architecture-3
@leaf_read leaf=.claude/docs/services/viola.md lines=58
last: - `doc:architecture` · `.claude/rules/api.md` · `.claude/rules/
@leaf_read leaf=.claude/docs/stack.md lines=67
last: 5. Commit as `chore: bump {tool} to {version}`
@leaf_read leaf=.claude/docs/workflow.md lines=68
last: This project uses a **reference-based** CLAUDE.md architecture
@leaf_edit n=1 leaf=.claude/docs/services/viola.md line=20 class=stale
leaf-text: only when started under the hidden `--origin`, one log-only `window` line
source: ctr-t3m4inxx «The wrapper appends one `window` line with `source: wrapper` after the `launch` line, only when started under --origin or when a start's read found its window»
replace-with: only when started under the hidden `--origin` or when a start's read found its window, one log-only `window` line
@leaf_edit n=2 leaf=.claude/docs/services/viola.md line=21 class=omission
leaf-text: and under the hidden `--origin` the recorded workspace,
source: ctr-fgftcrwe «under it the revive places its window on the workspace a real snapshot recorded, else none; without it there is no window step and the revive records, unplaced, the window its start reads.»
replace-with: and under the hidden `--origin` the recorded workspace (without it no window step: it records, unplaced, the window its start reads),
@leaf_edit n=3 leaf=.claude/docs/services/viola.md line=21 class=omission
leaf-text: keeps the parent, the role and the model and effort pair its real snapshot records
source: ctr-navndiay «a replay rebuilds it from the log, the last `window` line after the last `launch` line winning and a later `launch` line clearing it; a start reading no window keeps a real snapshot's record.»
replace-with: keeps the parent, the role and the model and effort pair its real snapshot records, and, when its start reads no window, that snapshot's window record
