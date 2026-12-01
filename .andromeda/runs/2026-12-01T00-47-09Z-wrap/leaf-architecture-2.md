@leaf_group group=architecture-2
@leaf_read leaf=.claude/docs/services/viola-mcp.md lines=39
last: - `doc:architecture` [MCP] · `.claude/rules/api.md`
@leaf_read leaf=.claude/docs/services/viola-pty.md lines=48
last: - `doc:architecture` [PTY] · `.claude/docs/gotchas.md` (ConP
@leaf_read leaf=.claude/docs/services/viola-state.md lines=49
last: - `doc:architecture` §Standard Contracts (snapshot envelope,
@leaf_edit n=1 leaf=.claude/docs/services/viola-mcp.md line=11 class=stale
leaf-text: `viola-core`, `viola-channel[tokio]`, `viola-state`, `viola-agent-claude`;
source: dec-utywhvbc «viola-mcp depends on viola-channel with its tokio feature, on tokio and on the agent contract crate viola-agent, has no normal dependency on the Claude adapter crate viola-agent-claude, and takes no serde.»
replace-with: `viola-core`, `viola-channel[tokio]`, `viola-state`, `viola-agent` (the agent contract crate; no normal dependency on `viola-agent-claude`);
@leaf_stands n=1 leaf=.claude/docs/services/viola-state.md line=14
because: The line names viola-mcp only as a consumer of viola-state and says viola-agent-claude takes no viola-state dependency, neither of which the amended mcp-dependencies row (viola-mcp on viola-channel[tokio], tokio and viola-agent, not on viola-agent-claude, no serde) contradicts.
