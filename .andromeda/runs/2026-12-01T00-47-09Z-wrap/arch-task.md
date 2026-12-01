@task_prose part=session
The session put one agent adapter contract behind the start side: a new sync workspace crate viola-agent holds the trait Agent, and the Claude crate gains a struct Claude that implements it by delegating to its existing free items, Claude the only adapter built.
The root bin reaches the agent through one handle that returns the Claude adapter as a static trait object; run, revive, adopt, up, open, focus, answer, send, switch, the start-side launch and the console's actions now take program, strip, plugin args and files, default pair, effort check, launch and resume args and the session id check through it.
The agent-neutral items moved out of the Claude crate unchanged into viola-agent: StripPlan, AgentError, Search, DialogKind, Permit, Verdict, Response and typed_text with SUBMIT_TRIM; the Claude crate re-exports them at their old paths and declares no error enum of its own.
The MCP server crate drops its normal dependency on the Claude adapter crate and depends on viola-agent instead; its call-deadline test moved, token-equal, to an integration test.
viola-agent joined the sync crate list (5 to 6) and declares a code-free fake-agent feature; a new census test holds the 21 files outside the Claude crate and the e2e crate that may name the Claude adapter, and the error-body and bounded-reader censuses read one more product root (8 to 9).
No IPC method, event, env var, CLI flag, output wording or dependency was added or changed; nothing was retired; this is Part 1 of a provisional split, hook parsing and readiness not yet behind the seam.
@task_file n=1 path=crates/viola-agent/Cargo.toml
what: the manifest of the new agent-contract crate viola-agent: a sync, std-only crate taking viola-core, serde_json, thiserror and veil, with a code-free fake-agent feature and the workspace lints
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract: the trait Agent and the agent-neutral types every adapter shares (strip plan, the agent error enum, dialog kinds, permission and plan verdicts, the dialog answer response, typed text normalisation)
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter, the one implementation of the agent contract, answering with the Claude crate's literals
@task_file n=4 path=src/agent.rs
what: the root bin's single handle to the agent adapter, the one place that picks the Claude adapter
@task_file n=5 path=tests/contract_agent_seam.rs
what: the agent seam census: only the named files outside the Claude crate and the e2e crate name the Claude adapter, and the MCP server depends on the contract, not the Claude adapter
@task_file n=6 path=tests/contract_mcp_deadline.rs
what: the check that the MCP call deadline sits between the wrapper's bounds and the client's read
@task_file n=7 path=Cargo.toml
what: the workspace manifest: its member crates and the root bin's dependencies
@task_file n=8 path=Cargo.lock
what: the workspace lockfile
@task_file n=9 path=scripts/sync-crates.txt
what: the list of sync crates that must compile and pass the dependency bans without tokio
@task_file n=10 path=crates/viola-agent-claude/Cargo.toml
what: the manifest of the Claude agent crate, now depending on the agent contract crate
@task_file n=11 path=crates/viola-agent-claude/src/lib.rs
what: the Claude agent crate's root: its Claude literals, program resolution, environment strip, plugin files, launch pair and resume args, now re-exporting the moved contract items
@task_file n=12 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude dialog payload mapping, now taking the dialog kinds and answer response from the contract crate
@task_file n=13 path=crates/viola-agent-claude/src/hook.rs
what: the Claude hook payload parsing, now taking typed text normalisation from the contract crate
@task_file n=14 path=crates/viola-mcp/Cargo.toml
what: the MCP server crate's manifest and its crate dependencies
@task_file n=15 path=crates/viola-mcp/src/tools.rs
what: the MCP server's tool handlers, now taking agent-neutral types from the contract crate; its deadline test left it
@task_file n=16 path=crates/viola-state/src/stamps.rs
what: the ledger stamps store, its module doc reworded only
@task_file n=17 path=src/main.rs
what: the root bin's module list
@task_file n=18 path=src/run/mod.rs
what: the wrapper's start path, now reaching the agent through the adapter handle
@task_file n=19 path=src/run/launch.rs
what: the child launch: program resolution, environment strip, plugin dir and launch pair on the child's command line, through the adapter
@task_file n=20 path=src/run/switch.rs
what: the in-place model and effort switch, its effort and session id checks through the adapter
@task_file n=21 path=src/run/window.rs
what: the start side's window step for a started instance, naming the agent program through the adapter
@task_file n=22 path=src/cmd/run.rs
what: the run verb, its start of a wrapped agent through the adapter
@task_file n=23 path=src/cmd/revive.rs
what: the revive verb's resume in place, its program, resume args, effort and session id checks through the adapter
@task_file n=24 path=src/cmd/adopt.rs
what: the adopt verb, its start of an adopted session through the adapter
@task_file n=25 path=src/cmd/up.rs
what: the up verb's re-open of gone instances through the adapter
@task_file n=26 path=src/cmd/open.rs
what: the open verb, its environment strip through the adapter
@task_file n=27 path=src/cmd/focus.rs
what: the focus verb, its environment strip through the adapter
@task_file n=28 path=src/cmd/answer.rs
what: the answer verb, taking the dialog answer response from the contract crate
@task_file n=29 path=src/cmd/send.rs
what: the send verb, taking typed text and the agent error from the contract crate
@task_file n=30 path=src/console/action.rs
what: the fleet console's actions, their agent calls through the adapter
@task_file n=31 path=tests/contract_error_bodies.rs
what: the error-body census over the product's source roots
@task_file n=32 path=tests/contract_bounded_readers.rs
what: the bounded-reader census over the product's source roots
@task_item n=1 part=touches
decision/claude-first-no-adapter-trait is broken: an adapter trait now exists in its own crate and the Claude crate implements it; the row must be rewritten or retired.
@task_item n=2 part=touches
decision/second-agent-sibling-crate is contradicted: the contract trait now lives in a separate crate viola-agent with the Claude adapter as one implementation; its amendment is a provisional proposal held for the operator's own word, so the row stands with the contradiction named.
@task_item n=3 part=touches
The crate name viola-agent is now occupied by the agent-contract crate, beside name/crate/viola-agent-claude.
@task_item n=4 part=touches
decision/fake-agent-feature-on-named-members: the new crate viola-agent declares a code-free fake-agent feature and joins the named members.
@task_item n=5 part=touches
decision/sync-crates-tokio-free: its listed sync crates gain viola-agent (and viola-hyprland, which the code's list already held); the sync crate count moved 5 to 6.
@task_item n=6 part=touches
Indirect: the rules over the sync crates (decision/no-tokio-in-sync-crates, decision/sync-crates-compile-without-tokio, decision/sync-core-tokio-only-in-mcp, decision/tokio-containment) now cover viola-agent through the sync crate list.
@task_item n=7 part=touches
decision/mcp-dependencies: viola-mcp now depends on viola-agent and no longer on viola-agent-claude in its normal graph.
@task_item n=8 part=touches
decision/one-error-enum-per-crate, decision/thiserror-one-enum-per-crate and decision/typed-errors-per-crate: AgentError is now viola-agent's enum, re-exported by viola-agent-claude, which declares none of its own.
@task_item n=9 part=touches
decision/claude-shapes-in-one-crate and decision/claude-shapes-isolated: the dialog kinds, the answer response with its permit and plan verdicts, and the strip plan moved out of the Claude crate into the agent-neutral contract crate; Claude literals and payload parsing stay in the Claude crate.
@task_item n=10 part=touches
decision/agent-claude-pure and the crate-direction rows: the Claude crate gains an edge to viola-agent and an adapter module; viola-agent depends only on viola-core and third-party crates and does no file I/O.
@task_item n=11 part=touches
decision/core-depends-on-no-viola-crate and decision/root-bin-consumes-normalised-events: the root bin and the Claude crate now depend on viola-agent, which depends on viola-core; the root bin reaches agent behaviour only through the adapter handle.
@task_item n=12 part=touches
decision/cargo-workspace-flat-crates, decision/flat-cargo-workspace and decision/crate-naming: a new flat member crate viola-agent under crates/.
@task_item n=13 part=touches
decision/workspace-dependency-pins: viola-agent is taken as a path dependency where used, like every viola crate; no viola crate stands in the workspace dependency table.
@task_item n=14 part=touches
decision/typed-text-normalisation, decision/send-text-line-endings and decision/send-never-types-trailing-newline: the normalisation's home moved to viola_agent::typed_text, re-exported at the Claude crate's old path; behaviour unchanged.
@task_item n=15 part=touches
decision/claude-flag-literals-in-agent-crate: the flag literals stay in the Claude crate, now reached by the root bin through the adapter's launch flags, launch args, resume flag and resume args.
@task_item n=16 part=touches
decision/child-program-resolution and decision/revive-program-resolution: program resolution is now called through the adapter's resolve_program.
@task_item n=17 part=touches
decision/default-launch-pair, decision/recorded-pair-on-child-argv and decision/revive-pair-from-record: the default pair and launch args come through the adapter; the pair is unchanged.
@task_item n=18 part=touches
decision/child-env-claude-strip, decision/claude-env-stripped-from-child and decision/env-strip-names-only: the strip runs through the adapter's strip, the strip plan type moved to the contract crate.
@task_item n=19 part=touches
decision/plugin-embedded-in-binary, decision/plugin-compiled-into-binary and contract/child-argv/plugin-dir: plugin files and the plugin dir argument now come through the adapter; bytes unchanged.
@task_item n=20 part=touches
decision/switch-in-place, decision/revive-in-place and decision/logged-session-id-on-child-argv: the effort level and session id checks now go through the adapter.
@task_item n=21 part=touches
decision/mcp-call-deadline: its check moved out of the MCP crate's unit tests into its own integration test, token-equal; a guard cell naming the old site moves.
@task_item n=22 part=touches
decision/bounded-readers and decision/sanitised-error-surfaces: the bounded-reader and error-body censuses read one more product root, viola-agent (8 to 9); where a row holds that root count or list it moved.
@task_item n=23 part=touches
decision/event-kinds-agent-neutral: the dialog kinds that map to viola-core event kinds now live in the agent-neutral contract crate.
@task_item n=24 part=touches
decision/hook-output-one-crate: the submit trim and typed text helpers the hook output uses moved to the contract crate; hook parsing itself stays in the Claude crate.
@task_item n=25 part=touches
decision/deny-bans-proven and decision/cargo-deny-dependency-policy: viola-agent is checked by the sync dependency ban loop through the sync crate list.
@task_fact n=1 slug=occupied-resources
fact: The crate name viola-agent is occupied: the agent adapter contract crate.
@task_fact n=2 slug=established-decisions
fact: Agent behaviour sits behind one adapter contract, the trait Agent in viola-agent, held as a static trait object; Claude is the only adapter, and the root bin reaches it only through one adapter handle.
@task_fact n=3 slug=crate-dependency-direction
fact: viola-agent is a sync, std-only crate depending only on viola-core and third-party crates; the root bin, viola-agent-claude and viola-mcp depend on it.
@task_fact n=4 slug=crate-dependency-direction
fact: viola-mcp depends on the agent contract crate and has no normal dependency on the Claude adapter crate.
@task_fact n=5 slug=conventions
fact: Only a named allow-list of files outside the Claude crate and the e2e crate may name the Claude adapter crate, held by a census test; any other namer is fixed, never listed.
@task_fact n=6 slug=crate-dependency-direction
fact: The agent-neutral types (strip plan, agent error, search, dialog kinds, permit and plan verdicts, the answer response, typed text) live in viola-agent; the Claude crate re-exports them at their old paths and declares no error enum of its own.
@task_item n=1 part=untouched
The channel wire protocol: frames, JSON-RPC methods, fault codes, protocol version and refusal details; no method, event or wording changed.
@task_item n=2 part=untouched
Environment variable names, the VIOLA_ and AGENT_RUN_ namespaces, config.json keys and configuration precedence; no variable or key added.
@task_item n=3 part=untouched
CI workflow rows: action pinning, workflow permissions, fuzzing, mutation testing, perf, release and advisory jobs; no workflow or harness step changed.
@task_item n=4 part=untouched
Dependency source and licence policy, banned features and rmcp features; no dependency added or bumped.
@task_item n=5 part=untouched
Toolchain, MSRV and lint ban rows; no toolchain or lint changed.
@task_item n=6 part=untouched
viola verify's probes, fixtures, refusals and exit details; the verify path was not edited.
@task_item n=7 part=untouched
Session liveness, the board and list read model and their payloads; nothing in that read path changed.
@task_item n=8 part=untouched
The absences (daemon, database, graphical frontend, network port, hosting, model API calls); none was reached.
@task_item n=9 part=untouched
The PTY seam and the channel crate's tokio feature; neither crate was touched.
