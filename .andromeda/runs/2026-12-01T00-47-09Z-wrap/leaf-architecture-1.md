@leaf_group group=architecture-1
@leaf_read leaf=.claude/docs/conventions.md lines=61
last: - For warnings and gotchas, see `.claude/docs/gotchas.md`
@leaf_read leaf=.claude/docs/services/viola-agent-claude.md lines=47
last: - `doc:architecture` [CLI Version Compatibility] · `.claude/
@leaf_read leaf=.claude/docs/services/viola-channel.md lines=45
last: - `doc:architecture` §Standard Contracts (Wrapper channel fr
@leaf_read leaf=.claude/docs/services/viola-core.md lines=43
last: - `.claude/docs/stack.md` · `.claude/docs/conventions.md` · 
@leaf_edit n=1 leaf=.claude/docs/services/viola-agent-claude.md line=6 class=retired
leaf-text: No adapter trait yet: a second agent arrives as a sibling `viola-agent-<name>` crate, at which point the adapter trait is extracted into `viola-core`.
source: dec-ycv6ekql «lives only in `viola-agent-claude`, which stays pure and is the one adapter of the agent contract; other layers speak normalised events. · why: The contract is drawn from the one built adapter; a second agent arrives as another adapter of it (v3-01).»
replace-with: It is the one adapter of the agent adapter contract (the contract crate `viola-agent`); a second agent arrives as another adapter of that contract (v3-01).
@leaf_edit n=2 leaf=.claude/docs/services/viola-agent-claude.md line=11 class=omission
leaf-text: As landed: `viola-core`, serde,
source: dec-lsinj3df «viola-agent, the agent adapter contract crate, is sync and std-only and depends only on viola-core and third-party crates; the root bin, viola-agent-claude and viola-mcp depend on it.»
replace-with: As landed: `viola-core`, `viola-agent` (the agent adapter contract crate), serde,
@leaf_edit n=3 leaf=.claude/docs/services/viola-agent-claude.md line=26 class=stale
leaf-text: `AgentError` sits at the crate root and also holds `resolve_program`'s one refusal, `ProgramNotFound`, with a fixed message (arch [Error Handling]).
source: dec-u7nytkih «`viola-agent-claude` declares none of its own.»
replace-with: The crate declares no error enum of its own; the `AgentError` it returns also holds `resolve_program`'s one refusal, `ProgramNotFound`, with a fixed message (arch [Error Handling]).
@leaf_edit n=4 leaf=.claude/docs/conventions.md line=15 class=stale
leaf-text: `viola-agent-claude`'s `AgentError` (crate root) holds `Malformed` (the hook payload), `StampsMalformed` (the stamps envelope) and `resolve_program`'s one refusal, `ProgramNotFound`, with a fixed message.
source: dec-zczfqzgt «Ratified exceptions: `ServeError` beside `McpError`, `StampsError` beside `StateError`, `PinError`, `StampsReadError` and `Refused`. `viola-agent-claude` declares none of its own.»
replace-with: `viola-agent-claude` declares no error enum of its own; the `AgentError` it returns holds `Malformed` (the hook payload), `StampsMalformed` (the stamps envelope) and `resolve_program`'s one refusal, `ProgramNotFound`, with a fixed message.
@leaf_edit n=5 leaf=.claude/docs/conventions.md line=54 class=omission
leaf-text: `viola-core` depends on no viola crate;
source: dec-lsinj3df «viola-agent, the agent adapter contract crate, is sync and std-only and depends only on viola-core and third-party crates; the root bin, viola-agent-claude and viola-mcp depend on it.»
replace-with: `viola-core` depends on no viola crate; `viola-agent`, the agent adapter contract crate, is sync and std-only and depends on `viola-core` alone among viola crates, and the root bin, `viola-agent-claude` and `viola-mcp` depend on it (`viola-mcp` with no normal dependency on `viola-agent-claude`);
