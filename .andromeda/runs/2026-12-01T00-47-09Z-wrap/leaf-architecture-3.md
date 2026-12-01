@leaf_group group=architecture-3
@leaf_read leaf=.claude/docs/services/viola.md lines=58
last: - `doc:architecture` · `.claude/rules/api.md` · `.claude/rul
@leaf_read leaf=.claude/docs/stack.md lines=66
last: 5. Commit as `chore: bump {tool} to {version}`
@leaf_read leaf=.claude/docs/workflow.md lines=67
last: This project uses a **reference-based** CLAUDE.md architectu
@leaf_edit n=1 leaf=.claude/docs/services/viola.md line=11 class=omission
leaf-text: viola-core, viola-pty, viola-agent-claude, viola-state, viola-channel and viola-mcp and viola-hyprland,
source: dec-lsinj3df «viola-agent, the agent adapter contract crate, is sync and std-only and depends only on viola-core and third-party crates; the root bin, viola-agent-claude and viola-mcp depend on it.»
replace-with: viola-core, viola-agent (the agent adapter contract crate), viola-pty, viola-agent-claude, viola-state, viola-channel and viola-mcp and viola-hyprland,
@leaf_edit n=2 leaf=.claude/docs/stack.md line=23 class=omission
leaf-text: are the five ratified exceptions); anyhow (bin edge only)
source: dec-u7nytkih «Ratified: `viola-pty`'s hand-written `PtyError`; `viola-mcp`'s `ServeError`; `viola-state`'s `StampsError`, `PinError`, `StampsReadError` and `Refused`. `viola-agent-claude` declares none of its own.»
replace-with: are the five ratified exceptions; `viola-agent-claude` declares none of its own); anyhow (bin edge only)
