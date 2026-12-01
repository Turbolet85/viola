@task_prose part=session
The session put one agent adapter contract behind run, hook, revive, up and the MCP server: a new internal sync crate viola-agent holds the trait Agent, and the Claude adapter crate implements it as Claude, the only adapter built.
The dialog response shapes (Response, DialogKind, Permit, Verdict), the strip plan, the AgentError enum with its six fixed messages byte-equal, Search and typed_text with SUBMIT_TRIM moved into viola-agent unchanged; the old paths stay by re-export.
The MCP server no longer depends on the Claude adapter crate, only on the contract; its call-deadline test moved, token-equal, into its own integration binary.
A new census test pins the 21 files outside the Claude crate and viola-e2e that may name the Claude adapter; the error-body and bounded-reader censuses read the new crate (product roots 8 to 9); sync crates 5 to 6.
No IPC method, event, CLI flag, exit code, output wording, refusal line, hint or JSON document was added or changed; nothing was retired.
@task_file n=1 path=crates/viola-agent/Cargo.toml
what: the manifest of the new internal agent-contract crate, a sync crate with a code-free fake-agent feature
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract (trait Agent) and the moved dialog response parsing, the strip plan, the AgentError fixed messages and typed_text with their crate tests
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter implementing the contract over the Claude crate's literals, with its literal-oracle test
@task_file n=4 path=tests/contract_agent_seam.rs
what: the census check that only the named files name the Claude adapter, and that the MCP server depends on the contract
@task_file n=5 path=tests/contract_mcp_deadline.rs
what: the check that the MCP call deadline sits between the wrapper bounds and the client read, moved out of the MCP server crate
@task_file n=6 path=src/agent.rs
what: the root binary's single handle to the agent adapter
@task_file n=7 path=Cargo.toml
what: the workspace manifest, gaining the new crate as a member
@task_file n=8 path=Cargo.lock
what: the lockfile, gaining the new crate's entry and edges
@task_file n=9 path=scripts/sync-crates.txt
what: the list of sync crates kept tokio-free, gaining the agent-contract crate
@task_file n=10 path=crates/viola-agent-claude/Cargo.toml
what: the Claude adapter crate's manifest, gaining the edge to the contract crate
@task_file n=11 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate root, re-exporting the moved error enum, search and strip plan at their old paths
@task_file n=12 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude dialog mapping, its response shapes now re-exported from the contract crate
@task_file n=13 path=crates/viola-agent-claude/src/hook.rs
what: the Claude hook parsing, typed_text and the submit trim now re-exported from the contract crate
@task_file n=14 path=crates/viola-mcp/Cargo.toml
what: the MCP server's manifest, its edge moved from the Claude adapter crate to the contract crate
@task_file n=15 path=crates/viola-mcp/src/tools.rs
what: the MCP server's frame and wait tools, its call-deadline test moved out
@task_file n=16 path=crates/viola-state/src/stamps.rs
what: the state stamps module, its module doc reworded only
@task_file n=17 path=src/main.rs
what: the root binary entry, declaring the agent module
@task_file n=18 path=src/run/mod.rs
what: the viola run supervisor, taking the strip plan and launch through the adapter
@task_file n=19 path=src/run/launch.rs
what: the agent launch step of run and revive start, its program, plugin and model/effort flags through the adapter
@task_file n=20 path=src/run/switch.rs
what: viola switch's model/effort and session-id checks, now through the adapter
@task_file n=21 path=src/run/window.rs
what: the window step of run, its agent program through the adapter
@task_file n=22 path=src/cmd/run.rs
what: the viola run command, its strip and default pair through the adapter
@task_file n=23 path=src/cmd/revive.rs
what: the viola revive command, its resume flag, effort and session-id checks through the adapter
@task_file n=24 path=src/cmd/adopt.rs
what: the adopt command, its strip plan through the adapter
@task_file n=25 path=src/cmd/up.rs
what: the viola up command, its agent launch through the adapter
@task_file n=26 path=src/cmd/open.rs
what: the viola open command, its strip plan through the adapter
@task_file n=27 path=src/cmd/focus.rs
what: the focus command, its strip plan through the adapter
@task_file n=28 path=src/cmd/answer.rs
what: the viola answer command, its dialog response taken from the contract crate
@task_file n=29 path=src/cmd/send.rs
what: the viola send command, its typed-text rule taken from the contract crate
@task_file n=30 path=src/console/action.rs
what: the fleet console's actions, their agent calls through the adapter
@task_file n=31 path=tests/contract_error_bodies.rs
what: the error-body census over the product roots, now reading the contract crate
@task_file n=32 path=tests/contract_bounded_readers.rs
what: the bounded-reader census over the product roots, now reading the contract crate
@task_item n=1 part=touches
decision/no-assertions-for-internal-crates: a new internal crate, viola-agent, joins the crates with no output surface; where the row lists or counts the internal crates, it gains one.
@task_item n=2 part=touches
decision/thiserror-messages-interpolate-nothing and decision/fixed-cli-strings-pinned-by-literal: the AgentError enum with its six fixed messages moved, byte-equal, from the Claude adapter crate to viola-agent; a row naming the enum's home or its pinning tests' crate moves with it.
@task_item n=3 part=touches
decision/error-bodies-have-writer-and-witness: the error-body census's product roots grew 8 to 9 to read the contract crate; where a row holds that root count or list, it moved.
@task_item n=4 part=touches
contract/instance-unreachable-detail/call-deadline and contract/mcp-wait-tool/timeout-ms: the guard that the MCP call deadline sits between the wrapper bounds and the client read moved from the MCP server crate's unit tests to its own integration binary, same name, token-equal; a guard cell naming its old place is stale.
@task_item n=5 part=touches
decision/critical-path-dialog-answer and decision/dialog-hold-bounds-the-driver, indirectly: dialog response parsing (Response, DialogKind, Permit, Verdict) moved to the contract crate, its response_ tests with it under their names; answer behaviour and wording unchanged.
@task_item n=6 part=touches
decision/critical-path-send-readback and contract/send-refusal rows, indirectly: the typed_text line-ending rule and the submit trim moved to the contract crate with their typed_text_ tests and property; send behaviour and wording unchanged.
@task_item n=7 part=touches
decision/mutation-audit-covers-crate-invariants: invariants held in crate tests (response parsing, typed text) now live in viola-agent's tests, not the Claude adapter crate's; where the audit names the crate that holds them, it gains viola-agent.
@task_item n=8 part=touches
decision/boundary-check-never-inspects-claude-content and decision/claude-agents-read-fails-open, indirectly: the Claude-specific program, strip, plugin, launch and resume literals are now reached only through the Agent contract, the Claude adapter its sole implementation; the literals themselves are unchanged.
@task_item n=9 part=touches
contract/revive-json-refusal and contract/viola-switch-output rows, indirectly: revive and switch check effort words and session ids through the adapter; refusal codes, wording and exit codes are unchanged.
@task_item n=10 part=touches
contract/plugin-install rows, indirectly: the plugin files and plugin directory flag are reached through the adapter; install output unchanged.
@task_item n=11 part=touches
contract/mcp-frame-tool rows, indirectly: the MCP server no longer depends on the Claude adapter crate, only on the contract; its tool refusals are unchanged.
@task_item n=1 part=untouched
Colour and SGR rules (word beside every SGR span, no SGR off a terminal, amber DIALOG, bold NAME, dim stale rows, refusal words never coloured): no styling changed.
@task_item n=2 part=untouched
The viola list board, its caption, order, empty board and unwrapped separator: no list output changed.
@task_item n=3 part=untouched
viola link and unlink contracts, viola verify step and interrupted lines, viola wait waiting line and timed_out: none of those commands was reached.
@task_item n=4 part=untouched
Screen-reader targets, manual keyboard and Orca passes, and the cognitive rules on reading level and hints: no printed text, hint or label changed.
@task_item n=5 part=untouched
CI integration and SLO rows (the GitHub Actions workflow, no skips, zero flakiness, fail-fast gate, no own artifact): no CI step, gate or status shape changed.
@task_item n=6 part=untouched
The absences of a web or graphical frontend, a touch surface, internationalization, a rendered page and a user time limit: the session adds no such surface.
@task_item n=7 part=untouched
The CLI exit-code contracts and the usage-error exit 2: no exit code was added or changed.
