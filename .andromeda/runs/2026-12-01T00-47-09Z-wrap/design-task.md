@task_prose part=session
The session put one agent adapter contract behind run, revive, up, adopt, open, focus, send, answer, the hook side and the MCP server, with Claude the only adapter built (Part 1 of a provisional split).
A new contract crate holds the adapter trait and the moved dialog, response and typed-text items: the dialog kinds, the permission and plan verdicts, the answer response parse, the typed-text line-ending rule, and the agent error enum with its six fixed messages, all byte-equal.
The Claude adapter crate implements the trait by delegating to its existing items and re-exports every moved item at its old path; the root binary takes one adapter handle and every start-side caller reads the agent program, launch flags, model and effort pair, resume flag and session-id check through it.
The MCP server now depends on the contract crate and no longer on the Claude adapter; its call-deadline test moved, unchanged, into its own integration binary.
No IPC method, event, socket, env var, CLI flag, exit code, refusal message or output wording was added or changed; the sync crate list went 5 to 6 and two census root lists 8 to 9.
The operator's recorded word on the switch refusal order lands at this wrap; the pre-push hook turn-end order red is pinned open as a carry, not this session's.
@task_file n=1 path=crates/viola-agent/Cargo.toml
what: added — the manifest of the new agent contract crate, a sync crate with the fake-agent feature
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: added — the agent adapter contract: the adapter trait, the strip plan, the agent error enum and its fixed messages, the dialog kinds, the permission and plan verdicts, the answer response, and the typed-text line-ending rule
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: added — the Claude adapter answering the contract with its own program, flags, default model and effort pair and session-id rule
@task_file n=4 path=src/agent.rs
what: added — the root binary's one handle to the agent adapter
@task_file n=5 path=tests/contract_agent_seam.rs
what: added — the census that only the named files name the Claude adapter, and the check that the MCP server depends on the contract, not the Claude adapter
@task_file n=6 path=tests/contract_mcp_deadline.rs
what: added — the MCP call deadline check, between the wrapper bounds and the client read, moved out of the MCP server
@task_file n=7 path=Cargo.toml
what: edited — the workspace members list, gaining the contract crate
@task_file n=8 path=Cargo.lock
what: edited — the locked dependency graph, gaining the contract crate
@task_file n=9 path=scripts/sync-crates.txt
what: edited — the list of sync crates, tokio-free, gaining the contract crate
@task_file n=10 path=crates/viola-agent-claude/Cargo.toml
what: edited — the Claude adapter crate's manifest, gaining its edge to the contract
@task_file n=11 path=crates/viola-agent-claude/src/lib.rs
what: edited — the Claude adapter crate root, re-exporting the moved error, search and strip items and the adapter
@task_file n=12 path=crates/viola-agent-claude/src/dialog.rs
what: edited — the Claude dialog mapping, its dialog kinds and answer response now re-exported from the contract
@task_file n=13 path=crates/viola-agent-claude/src/hook.rs
what: edited — the Claude hook parsing, its typed-text rule and submit trim now re-exported from the contract
@task_file n=14 path=crates/viola-mcp/Cargo.toml
what: edited — the MCP server's manifest, its edge moved from the Claude adapter to the contract
@task_file n=15 path=crates/viola-mcp/src/tools.rs
what: edited — the MCP server's tools, reading the dialog response from the contract; its deadline test moved out
@task_file n=16 path=crates/viola-state/src/stamps.rs
what: edited — the verification stamps store, its module doc reworded only
@task_file n=17 path=src/main.rs
what: edited — the CLI entry point, declaring the adapter handle module
@task_file n=18 path=src/run/mod.rs
what: edited — the viola run wrapper, starting the agent child through the adapter
@task_file n=19 path=src/run/launch.rs
what: edited — the agent launch for run and revive: the program, plugin arguments, model and effort flags and resume arguments, read through the adapter
@task_file n=20 path=src/run/switch.rs
what: edited — the model and effort switch with its refusal order, its effort-level and session-id checks read through the adapter
@task_file n=21 path=src/run/window.rs
what: edited — the wrapped session's terminal window placement, its agent program read through the adapter
@task_file n=22 path=src/cmd/run.rs
what: edited — the viola run verb, its argument strip and start read through the adapter
@task_file n=23 path=src/cmd/revive.rs
what: edited — the viola revive verb with its refusals and --json refusal codes, its resume, effort and session-id checks read through the adapter
@task_file n=24 path=src/cmd/adopt.rs
what: edited — the viola adopt verb, its resume read through the adapter
@task_file n=25 path=src/cmd/up.rs
what: edited — the viola up verb, its fleet start read through the adapter
@task_file n=26 path=src/cmd/open.rs
what: edited — the viola open verb, its argument strip read through the adapter
@task_file n=27 path=src/cmd/focus.rs
what: edited — the viola focus verb, its argument strip read through the adapter
@task_file n=28 path=src/cmd/answer.rs
what: edited — the viola answer verb, its dialog response taken from the contract
@task_file n=29 path=src/cmd/send.rs
what: edited — the viola send verb, its typed-text rule taken from the contract
@task_file n=30 path=src/console/action.rs
what: edited — the fleet console actions that run the CLI verbs, reading the agent through the adapter
@task_file n=31 path=tests/contract_error_bodies.rs
what: edited — the error-body census over the product roots, now reading the contract crate
@task_file n=32 path=tests/contract_bounded_readers.rs
what: edited — the bounded-readers census over the product roots, now reading the contract crate
@task_item n=1 part=touches
The run and revive start refusals and their fixed message: the start side now reads the agent program, plugin arguments, model and effort flags and resume through the adapter contract; the six agent error messages moved crate byte-equal, so a row over start refusal wording stands but its home moved.
@task_item n=2 part=touches
The viola revive refusals, their order and the --json exit-1 refusal codes: the effort-level and session-id checks behind them now answer through the adapter.
@task_item n=3 part=touches
The model and effort switch refusal order: the operator's recorded word lands at this wrap, the row's state provisional to standing; its checks now read through the adapter.
@task_item n=4 part=touches
The viola up output and outcome words and the viola adopt refusals: both verbs now resume or start the agent through the adapter, wording unchanged.
@task_item n=5 part=touches
The viola open and viola focus verb output and exit-1 codes, and the placement words: the argument strip and the window's agent program are read through the adapter.
@task_item n=6 part=touches
The viola send readback, the send mirror and the typed-text rule: the typed-text line-ending normalisation and submit trim now live in the contract crate.
@task_item n=7 part=touches
The viola answer verb output, the dialog-pending display and the permission-request question held for an answer: the dialog kinds, permission and plan verdicts and the answer response parse now live in the contract crate.
@task_item n=8 part=touches
The mcp verb, mcp as a hidden verb and its stdout: the MCP server now depends on the contract crate, not the Claude adapter; its call-deadline check moved to its own binary.
@task_item n=9 part=touches
The fleet console actions that run the CLI verbs and the console result rows: the console's actions read the agent through the adapter.
@task_item n=10 part=touches
Rules over errors and hints showing no internals, no path or pid in start refusals: the agent error enum and its fixed messages moved to the contract crate unchanged.
@task_item n=11 part=touches
The hook verb's exit code and stderr: the hook parsing's moved items are re-exported at their old paths; the hook turn-end order red is a carry on the next entry, not this session's.
@task_item n=12 part=touches
The viola run output once the child started and run silent while wrapped: the wrapper starts the child through the adapter, its output unchanged.
@task_item n=1 part=untouched
Brand identity, colour palette, typography, spacing, depth, border radius and iconography: no colour token, glyph, column, font or density rule moved.
@task_item n=2 part=untouched
The viola list board and table, its columns, NAME cut, skip counts and stale-row dimming: no list output changed.
@task_item n=3 part=untouched
The viola verify output and refusals and the CLI verification states: no verify step, summary or stamps wording changed.
@task_item n=4 part=untouched
The viola link and unlink output, the viola wait output and viola last output: none of those verbs was reached.
@task_item n=5 part=untouched
CLI exit codes, the exit 21 causes, the colour decision order and colour depth, and the help verb groups: no exit code, cause word, flag or verb was added or changed.
@task_item n=6 part=untouched
The web surface absence and the rendered page absence: viola still renders no page.
