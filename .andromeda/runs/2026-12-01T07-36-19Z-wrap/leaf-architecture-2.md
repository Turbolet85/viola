@leaf_group group=architecture-2
@leaf_read leaf=.claude/docs/services/viola-mcp.md lines=39
last: - `doc:architecture` [MCP] · `.claude/rules/api.md`
@leaf_read leaf=.claude/docs/services/viola-pty.md lines=48
last: - `doc:architecture` [PTY] · `.claude/docs/gotchas.md` (ConP
@leaf_read leaf=.claude/docs/services/viola-state.md lines=49
last: - `doc:architecture` §Standard Contracts (snapshot envelope,
@leaf_edit n=1 leaf=.claude/docs/services/viola-state.md line=28 class=stale
leaf-text: `launch` (`{model, effort}`, the last `launch` line replacing the held value, a line with a non-string member reading none)
source: ctr-wjadxiye «`launch` is `{model, effort, agent?}`, the pair and kind the start or the latest switch wrote, omitted when absent with no snapshot `v` move; a replay rebuilds it from the log, the last `launch` line»
replace-with: `launch` (`{model, effort, agent?}`, the last `launch` line replacing the held value, a non-string model or effort reading none, a non-string agent left out)
