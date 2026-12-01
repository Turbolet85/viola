@task_prose part=session
Added the agent adapter seam: a new sync workspace crate viola-agent holds one object-safe adapter contract (trait Agent) and the Claude adapter crate implements it as Claude; run, revive, adopt, up, open, focus, switch and the console reach the agent only through one adapter handle.
Moved, bodies and messages unchanged, out of the Claude adapter crate into viola-agent: StripPlan, AgentError (six fixed messages byte-equal), Search, DialogKind, Permit, Verdict, Response (parse, kind, free_text, to_value), typed_text and SUBMIT_TRIM; the old paths kept by re-export, nothing retired.
The MCP server crate drops its dependency on the Claude adapter crate and takes the contract crate instead; no IPC method, endpoint, event, socket, env var, CLI flag or output wording changed; no dependency added or bumped, cargo deny and the sync-crate tokio ban green.
Measured: sync crates 5 to 6; product roots read by the error-body and bounded-reader censuses 8 to 9; a new census holds the files outside the Claude crate that name it to 21 entries; the MCP deadline test moved token-equal to its own integration test.
At this wrap the operator's recorded word on the switch refusal order lands as his: that row goes from provisional to standing.
@task_file n=1 path=crates/viola-agent/Cargo.toml
what: manifest of the new agent contract crate, a sync crate with a code-free fake-agent feature and workspace lints
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract and the shared dialog response parsing, closed dialog kind and answer behaviour enums, the crate's fixed-message error enum and the typed-text line-ending normalisation
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter implementing the agent contract by delegating to the Claude crate's literals (program, PATH resolution, env strip, plugin files, launch pair flags, effort check, resume flag, session id check)
@task_file n=4 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate root, now re-exporting the moved error enum, strip plan and search from the contract crate
@task_file n=5 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude adapter's dialog mapping, its response types now re-exported from the contract crate
@task_file n=6 path=crates/viola-agent-claude/src/hook.rs
what: the Claude adapter's hook payload parsing, its typed-text normalisation now re-exported from the contract crate
@task_file n=7 path=crates/viola-agent-claude/Cargo.toml
what: manifest of the Claude adapter crate, gaining the edge to the contract crate
@task_file n=8 path=crates/viola-mcp/Cargo.toml
what: manifest of the MCP server crate, its Claude adapter dependency replaced by the contract crate
@task_file n=9 path=crates/viola-mcp/src/tools.rs
what: the MCP server's tool handlers and answer-argument parsing, now through the contract crate's response type
@task_file n=10 path=crates/viola-state/src/stamps.rs
what: the verify stamps file store, module doc reworded only
@task_file n=11 path=Cargo.toml
what: the workspace manifest and its member list, gaining the contract crate
@task_file n=12 path=Cargo.lock
what: the root lockfile of the deny-gated dependency graph
@task_file n=13 path=scripts/sync-crates.txt
what: the list of sync crates held to the tokio ban and the sync check
@task_file n=14 path=src/agent.rs
what: the binary's single adapter handle returning the Claude adapter behind the agent contract
@task_file n=15 path=src/main.rs
what: the binary's module tree, gaining the adapter handle module
@task_file n=16 path=src/run/mod.rs
what: the wrapper start: child program resolution, inherited credential strip and plugin files written at start
@task_file n=17 path=src/run/launch.rs
what: the wrapper's claude child launch: argv with the launch pair, resume flag and session id, PATH and env
@task_file n=18 path=src/run/switch.rs
what: the wrapper's switch method: launch pair and session id checks and the child restart
@task_file n=19 path=src/run/window.rs
what: the wrapper's window step for its own terminal window
@task_file n=20 path=src/cmd/run.rs
what: the viola run verb: launch pair flag checks, child program resolution and the env strip plan
@task_file n=21 path=src/cmd/revive.rs
what: the viola revive verb: recorded launch pair and session id checks and the resume argv
@task_file n=22 path=src/cmd/adopt.rs
what: the viola adopt verb taking over a running session
@task_file n=23 path=src/cmd/up.rs
what: the viola up verb starting the board's sessions
@task_file n=24 path=src/cmd/open.rs
what: the viola open verb spawning its terminal with the env strip plan
@task_file n=25 path=src/cmd/focus.rs
what: the viola focus verb and its env strip plan
@task_file n=26 path=src/cmd/answer.rs
what: the viola answer CLI verb parsing a dialog response before the frame
@task_file n=27 path=src/cmd/send.rs
what: the viola send CLI verb and its typed-text handling
@task_file n=28 path=src/console/action.rs
what: the console's actions run as children of its own exe
@task_file n=29 path=tests/contract_agent_seam.rs
what: census that only the named files name the Claude adapter, and the check that the MCP server depends on the contract, not the Claude adapter
@task_file n=30 path=tests/contract_mcp_deadline.rs
what: the MCP call deadline check between the wrapper bounds and the client read, moved out of the MCP server crate
@task_file n=31 path=tests/contract_error_bodies.rs
what: the every-error-writer census over the product roots, now reading the contract crate
@task_file n=32 path=tests/contract_bounded_readers.rs
what: the every-product-reader-bounded census over the product roots, now reading the contract crate
@task_item n=1 part=touches
decision/switch-refusal-order: the operator's recorded word lands at this wrap; its state moves from provisional to standing.
@task_item n=2 part=touches
decision/typed-text-line-ending-normalisation: the normalisation's home moved from the Claude adapter crate to the agent contract crate (typed_text, SUBMIT_TRIM); behaviour and test names unchanged, any cell naming its crate or path is stale.
@task_item n=3 part=touches
Sync-crate tokio ban rows (decision/sync-crate-tokio-ban, decision/sync-crates-tokio-free, decision/no-tokio-in-sync-crates): a sixth sync crate, viola-agent, joins the list, gated by the deny-sync bans check; any cell listing or counting the sync crates moved.
@task_item n=4 part=touches
decision/effort-word-check-in-agent-crate: the effort-word check stays a Claude crate literal but callers in switch and revive now reach it through the adapter contract; a cell naming the call path is stale.
@task_item n=5 part=touches
Closed dialog types (decision/answer-behavior-closed-enum, decision/hook-security-fields-closed, decision/hook-security-fields-closed-enums, decision/closed-types-for-protocol-fields): DialogKind, Permit, Verdict and Response moved to the contract crate, re-exported at the old paths.
@task_item n=6 part=touches
Dialog free text rows (decision/dialog-free-text-character-set, decision/dialog-free-text-control-character-set): Response free_text and parse now live in the contract crate.
@task_item n=7 part=touches
Error enum and fixed-message rows (decision/fixed-error-display-messages, decision/error-enum-convention-exceptions, decision/serde-errors-mapped-to-fixed-message, decision/every-error-writer-named): AgentError is now the contract crate's enum with its six fixed messages byte-equal; the Claude adapter crate declares none of its own; the error-writer census reads one more product root.
@task_item n=8 part=touches
decision/bounded-readers-census: the product-root list read by the census grew 8 to 9 with the contract crate; any cell holding that count moved.
@task_item n=9 part=touches
Child program resolution (decision/claude-resolved-from-path, decision/run-resolves-absolute-program, decision/child-path-trust): resolution now reached through the adapter contract's resolve_program.
@task_item n=10 part=touches
Launch pair and argv rows (decision/launch-flags-checked, decision/launch-flags-refused-after-dashes, decision/launch-pair-argv-crossing): the launch flags and launch argv now reached through the adapter contract.
@task_item n=11 part=touches
Session id rows (decision/session-id-argv-closed-shape, decision/session-id-argv-no-shell, decision/verify-run-e-resume-target): the session id check and resume argv now reached through the adapter contract.
@task_item n=12 part=touches
Inherited credential strip (decision/claude-credentials-stripped-from-child, decision/credential-strip-by-name-only, decision/parent-identity-env-stripped, decision/r8-claude-env-strip): the strip plan type moved to the contract crate and the strip is invoked through the adapter contract in run, open, focus and the wrapper start.
@task_item n=13 part=touches
Plugin files written at start (decision/plugin-files-rewritten-each-start, decision/rewrite-plugin-files, decision/code-bearing-files-rewritten-each-start, decision/code-files-rewritten-at-start): plugin files and plugin args now produced through the adapter contract.
@task_item n=14 part=touches
Fake-agent test seams (decision/test-seams-fake-agent-only, decision/test-seams-compiled-out, decision/release-build-without-test-features): the contract crate declares a code-free fake-agent feature.
@task_item n=15 part=touches
Tolerant hook payload and parser rows (decision/tolerant-hook-parsing, decision/parser-fuzz-scope): Response parse moved to the contract crate; fuzz targets keep their old paths through the re-export.
@task_item n=16 part=touches
decision/shared-validators-in-core and the input-validation overview: shared dialog and typed-text validators now sit in the contract crate, not the core crate.
@task_item n=17 part=touches
MCP call deadline (contract/instance-unreachable-cause/call-deadline): its guard test moved, name and body unchanged, out of the MCP server crate into its own integration test; a guard cell naming its location is stale.
@task_item n=18 part=touches
MCP server dependency boundary (decision/mcp-input-checked, decision/mcp-handlers-check-raw-args, decision/mcp-handlers-validate-raw-arguments): the MCP server no longer depends on the Claude adapter, only on the contract crate; argument checks unchanged.
@task_item n=19 part=touches
Cargo deny gate (decision/cargo-deny-gate, decision/ci-cargo-deny-gate): a new workspace member enters the root graph with no new dependency; deny stays green.
@task_fact n=1 slug=input-validation
fact: Dialog response parsing, the closed dialog kind and answer behaviour enums and the typed-text normalisation are shared validators in the agent contract crate viola-agent, an exception to shared validators living in the core crate; adapters re-export them.
@task_fact n=2 slug=threat-model-summary
fact: The agent adapter contract is in-process only: it adds no IPC method, endpoint, socket, env var, CLI flag or output wording, and the binary reaches the agent through one adapter handle.
@task_item n=1 part=untouched
rmcp feature rows and API security: no rmcp feature or MCP transport changed.
@task_item n=2 part=untouched
Dependency pins, version floors, advisory lists, licence allow list and toolchain pins: no dependency added or bumped.
@task_item n=3 part=untouched
CI workflow, actions pinning, zizmor, canary scan and pre-push refusal rows: no harness script, CI step or status shape changed.
@task_item n=4 part=untouched
Socket directory, peer euid, server verification and strict-modes check rows and their refusal contracts: no check, order or wording changed.
@task_item n=5 part=untouched
Channel JSON-RPC frames, error codes, wrapper channel methods and the wheel event: no method, param or code changed.
@task_item n=6 part=untouched
Data protection of logs, event log rotation, fixtures, live rigs and verify probes: no logging, file mode or probe changed.
@task_item n=7 part=untouched
Secret management and stored-secret absences, and every absence row: no capability added or removed outside the process.
@task_item n=8 part=untouched
CLI exit codes and revive --json codes: no exit code or document changed.
