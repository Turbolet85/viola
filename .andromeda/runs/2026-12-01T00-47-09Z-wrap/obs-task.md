@task_prose part=session
The session put one agent adapter contract behind the start side (run, revive, adopt, up, open, focus, switch), the hook's parsing types and the MCP server: a new sync crate viola-agent holds the trait Agent and the moved agent types (StripPlan, AgentError, DialogKind, Permit, Verdict, Response, typed_text, SUBMIT_TRIM), bodies and messages unchanged.
viola-agent-claude gains the adapter Claude implementing Agent and re-exports the moved items at their old paths; the root binary reaches the agent only through one adapter handle.
viola-mcp drops its normal dependency on the Claude adapter crate and depends on the contract crate instead; the MCP deadline test moved to its own integration test binary, token-equal.
The sync crate list grows from 5 to 6 (viola-agent appended); viola-agent declares the fake-agent feature; the census arrays of product roots grow from 8 to 9; a new census allows 21 files outside the Claude crate to name it.
No IPC method, event, log line, log field, log target, span, detail code, exit code, CLI flag, env var or output wording was added or changed; the new crate emits no telemetry.
@task_file n=1 path=crates/viola-agent/Cargo.toml
what: the manifest of the new agent contract crate viola-agent: a sync, Tokio-free crate on viola-core, serde_json, thiserror and veil, with a code-free fake-agent feature
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract: the Agent trait, the R8 CLAUDE environment strip plan, the agent error enum with fixed messages, the dialog kinds and dialog responses, and the typed-text line-ending normalisation of sent text
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter answering the agent contract with the claude CLI's program, flags, plugin files, default model and effort pair and session-id check
@task_file n=4 path=crates/viola-agent-claude/Cargo.toml
what: the manifest of the Claude adapter crate, now depending on the agent contract crate
@task_file n=5 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate root: the claude program resolution, launch and resume arguments, the R8 strip, re-exporting the contract's error enum and strip plan
@task_file n=6 path=crates/viola-agent-claude/src/dialog.rs
what: the claude dialog mapping, its dialog kinds and responses now re-exported from the contract crate
@task_file n=7 path=crates/viola-agent-claude/src/hook.rs
what: the claude hook stdin parsing, its typed-text normalisation and submit trim now re-exported from the contract crate
@task_file n=8 path=crates/viola-mcp/Cargo.toml
what: the manifest of the viola mcp stdio server, now depending on the agent contract instead of the Claude adapter crate
@task_file n=9 path=crates/viola-mcp/src/tools.rs
what: the viola mcp stdio server tools (wait, last, list, send, answer), now taking the dialog response from the contract crate; the call-deadline test moved out
@task_file n=10 path=crates/viola-state/src/stamps.rs
what: the capability ledger stamps module, its module doc reworded only
@task_file n=11 path=Cargo.toml
what: the workspace manifest, gaining the viola-agent member
@task_file n=12 path=Cargo.lock
what: the workspace lock file, gaining the viola-agent package and its edges
@task_file n=13 path=scripts/sync-crates.txt
what: the list of sync crates that must build without Tokio, read by the CI sync check and the sole-root Tokio ban
@task_file n=14 path=src/agent.rs
what: the root binary's single handle to the agent adapter
@task_file n=15 path=src/main.rs
what: the root binary entry, gaining the agent module
@task_file n=16 path=src/run/mod.rs
what: the viola run wrapper of the claude child, now launching through the agent adapter
@task_file n=17 path=src/run/launch.rs
what: the claude child spawn with the R8 CLAUDE environment strip and the launch and plugin arguments, now taken from the agent adapter
@task_file n=18 path=src/run/switch.rs
what: the viola switch path with its refusal order, the model and effort and session-id checks now asked of the agent adapter
@task_file n=19 path=src/run/window.rs
what: the run window step, its agent program name now taken from the agent adapter
@task_file n=20 path=src/cmd/run.rs
what: the viola run start verb, its strip plan and launch arguments taken from the agent adapter
@task_file n=21 path=src/cmd/revive.rs
what: the viola revive verb and its preflight, the resume arguments and session-id check now asked of the agent adapter
@task_file n=22 path=src/cmd/adopt.rs
what: the viola adopt verb, its start now through the agent adapter
@task_file n=23 path=src/cmd/up.rs
what: the viola up verb, its start now through the agent adapter
@task_file n=24 path=src/cmd/open.rs
what: the viola open verb, its R8 strip plan taken from the agent adapter
@task_file n=25 path=src/cmd/focus.rs
what: the viola focus verb, its R8 strip plan taken from the agent adapter
@task_file n=26 path=src/cmd/answer.rs
what: the viola answer verb, its dialog response type now from the contract crate
@task_file n=27 path=src/cmd/send.rs
what: the viola send verb, its typed-text normalisation now from the contract crate
@task_file n=28 path=src/console/action.rs
what: the console actions, their dialog and start types now from the agent adapter
@task_file n=29 path=tests/contract_agent_seam.rs
what: the agent seam census: only the named files name the Claude adapter, and the MCP server depends on the contract, not the Claude adapter
@task_file n=30 path=tests/contract_mcp_deadline.rs
what: the MCP call-deadline check: the deadline sits between the wrapper bounds and the client read
@task_file n=31 path=tests/contract_error_bodies.rs
what: the error-body census over the product roots, now reading the contract crate too
@task_file n=32 path=tests/contract_bounded_readers.rs
what: the bounded-readers census over the product roots, now reading the contract crate too
@task_item n=1 part=touches
The sync-instrumentation and Tokio-free rules over the sync crates (sync crates build without Tokio, sync instrumentation without Tokio, obs dependencies Tokio-free and C-free): a sixth sync crate, viola-agent, now falls under them; a row whose cell lists the sync crates or counts them (5) is stale.
@task_item n=2 part=touches
The rule that viola-core emits no telemetry and the rules on which crates log at INFO and which log targets are listed: a new viola crate, viola-agent, exists and emits no line and no span; the listed targets are unchanged.
@task_item n=3 part=touches
The R8 CLAUDE environment strip rows (strip logged as names only, stripped values never logged, identity floor always stripped, claude-child process-start env fields): the strip plan now lives in the agent contract crate and reaches the start side through the adapter; its names, counts and kept names are unchanged.
@task_item n=4 part=touches
The typed-text and sent-text rows (sent text never logged, send text confined to instance diagnostics): the line-ending normalisation of sent text now lives in the contract crate; behaviour unchanged.
@task_item n=5 part=touches
The dialog rows (dialog content never logged, dialog log fields, dialog-raised and dialog-answered): the dialog kinds and dialog responses, including the free-text walk, moved to the contract crate with bodies unchanged.
@task_item n=6 part=touches
The fixed-error-message rules (typed errors with fixed Display messages, error messages interpolate nothing, one error enum per crate): the agent error enum moved to viola-agent with its six fixed messages byte-equal; the Claude adapter crate declares none of its own.
@task_item n=7 part=touches
The MCP server rows (rmcp stdio MCP server, MCP server on stdio with Tokio allowed, hook and MCP instrumented at the boundary, the MCP log sink): the MCP server no longer depends on the Claude adapter crate, only on the agent contract.
@task_item n=8 part=touches
The rows treating claude as the wrapped agent (wrapped claude internals are not a contract, boundary-only instrumentation of claude, claude agents CLI instrumented at spawn, exit and parse): claude is now reached through an adapter behind one agent contract, Claude the only adapter built.
@task_item n=9 part=touches
The fake-agent rows (CI verify against the fake agent only, real-CLI verify never in CI): the new contract crate declares the fake-agent feature beside the named members.
@task_item n=10 part=touches
The veil redaction rows (veil derives redaction, veil redacts payload types, veil toggle feature banned): the moved payload types now take veil from the new contract crate.
@task_item n=11 part=touches
The start-side rows over run, revive, adopt, up, open, focus and switch (revive start logs as run, adopt start logs as run, revive preflight order, run start spans): their launch, resume and strip inputs now come from the agent adapter; no line, span or order changed.
@task_item n=12 part=touches
The error-body and bounded-reader census rows and the source allow-list rows: the product roots read by the census grow from 8 to 9 with the contract crate; a row whose cell holds that count is stale.
@task_fact n=1 slug=1-obs-scope-summary
fact: The agent contract crate viola-agent is a sync, Tokio-free crate that emits no telemetry: no log line, no span and no log target of its own.
@task_fact n=2 slug=1-obs-scope-summary
fact: The root binary and the MCP server reach the agent only through the agent contract; the Claude adapter is its only implementation and is named only by an allow-listed set of files.
@task_item n=1 part=untouched
The log line schema, the process log fields, corr and conn propagation and the event enum: no field, event or correlation key changed.
@task_item n=2 part=untouched
The exit codes, detail codes, refusal words and stderr pairs of every verb: no code, cause word or output wording changed.
@task_item n=3 part=untouched
Panic capture, the panic line and panic outcome by role: no catch site or panic path moved.
@task_item n=4 part=untouched
Metric derivation, SLO budgets, hook perf budgets and heartbeat staleness: no budget, threshold or gate changed.
@task_item n=5 part=untouched
The CI gates, secret scan, artifact upload and retention rows: no CI step or gate shape changed.
@task_item n=6 part=untouched
The diagnostics files, their paths, modes, sinks and the log level rules: no sink, path or level changed.
@task_item n=7 part=untouched
The hook output streams, hook fail-open and hook-decision lines: the hook binary path and its lines are unchanged.
@task_item n=8 part=untouched
The absences (OTel exporter, Sentry, network egress, database, gRPC, hosted deployment): none is added or removed.
