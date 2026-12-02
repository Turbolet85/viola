@leaf_group group=architecture-2
@leaf_read leaf=.claude/docs/services/viola-mcp.md lines=39
last: - `doc:architecture` [MCP] · `.claude/rules/api.md`
@leaf_read leaf=.claude/docs/services/viola-pty.md lines=48
last: - `doc:architecture` [PTY] · `.claude/docs/gotchas.md` (ConP
@leaf_read leaf=.claude/docs/services/viola-state.md lines=49
last: - `doc:architecture` §Standard Contracts (snapshot envelope,
@leaf_edit n=1 leaf=.claude/docs/services/viola-state.md line=6 class=omission
leaf-text: shared by CLI `send` / `wait` / `last` / `answer` / `pause` / `release` / `link` / `unlink` and `viola-mcp`'s frame tools
source: ctr-wzinpktt «On send, wait, last, answer, pause, release, link, unlink and switch a refused socket directory exits 21 and writes one process-exit line at WARN with exit_code 21»
replace-with: shared by CLI `send` / `wait` / `last` / `answer` / `pause` / `release` / `link` / `unlink` / `switch` and `viola-mcp`'s frame tools
@leaf_edit n=2 leaf=.claude/docs/services/viola-state.md line=22 class=omission
leaf-text: the CLI frame verbs `send` / `wait` / `last` / `answer` / `pause` / `release` and `link` / `unlink` through `client::refuse_untrusted`
source: dec-torhci5x «A CLI or MCP frame call runs the strict-modes check, the liveness pre-check, the socket-directory check, the peer euid decision and then the server identity check, in that order»
replace-with: the CLI frame verbs `send` / `wait` / `last` / `answer` / `pause` / `release` / `switch` and `link` / `unlink` through `client::refuse_untrusted`
