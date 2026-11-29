@leaf_group group=architecture-2
@leaf_read leaf=.claude/docs/services/viola-mcp.md lines=39
last: - `doc:architecture` [MCP] · `.claude/rules/api.md`
@leaf_read leaf=.claude/docs/services/viola-pty.md lines=48
last: - `doc:architecture` [PTY] · `.claude/docs/gotchas.md` (ConPTY,
@leaf_read leaf=.claude/docs/services/viola-state.md lines=49
last: - `doc:architecture` §Standard Contracts (snapshot envelope,
@leaf_edit n=1 leaf=.claude/docs/services/viola-state.md line=30 class=stale
leaf-text: no type holds `endpoint`, `pinned_bin`, `cwd`, `pid` or `started_at`).
source: dec-unwpeqm6 «decision/board-read-model-shape · Board read model is sync and Claude-free — The board read model is sync and std only, carries no Claude shape, and none of its types holds endpoint, pinned_bin, cwd, pid or started_at.»
replace-with: no type holds `endpoint`, `pinned_bin`, `cwd`, `pid` or `started_at`, save that the gone instance the one gone reader returns carries the recorded `cwd`, so `viola up` keeps one snapshot read per instance).
@leaf_edit n=2 leaf=.claude/docs/services/viola-state.md line=30 class=omission
leaf-text: `read` gives one `Item` per live or stale instance,
source: dec-67j3bp7d «decision/one-gone-reader · One gone reader in the board read model — viola up's selection and the fleet console read gone instances through one gone reader of the board read model, and neither keeps a gone classification of its own.»
replace-with: `read` gives one `Item` per live or stale instance; `viola up`'s selection and the fleet console read gone instances through the board's one gone reader and keep no gone classification of their own;
