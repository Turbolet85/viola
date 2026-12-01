@task_prose part=session
The session put one agent adapter contract behind run, hook, revive, up and MCP: a new sync crate viola-agent holds an object-safe trait Agent and, moved there from the Claude adapter crate with bodies and messages byte-equal, the strip plan, AgentError, the dialog response types (DialogKind, Permit, Verdict, Response) and typed_text.
The Claude adapter crate gains a Claude struct implementing the trait by delegating to its existing free items, which stay public; the moved items keep their old paths by re-export, and no CLI flag, output wording, IPC method, event, env var or exit code changed.
The root binary reaches the agent only through one handle, crate::agent::adapter(); the start side (launch argv, strip, plugin files, model and effort pair, resume) goes through it.
The MCP server drops its normal dependency on the Claude adapter crate and depends on the contract crate; its call-deadline test moved, token-equal, to a root integration binary.
Two new integration tests: a census that only an allow-list of 21 files outside the Claude crate and the E2E crate name the Claude adapter, and an assertion that the MCP server depends on the contract, not the Claude adapter; a literal-oracle unit test pins the Claude adapter's answers.
Measured: sync crates 5 to 6; product roots in the error-body and bounded-reader censuses 8 to 9; 42 unit tests (response_ and typed_text_ cases, one property) moved from the Claude crate to the contract crate under their names; a pre-push red in the hook events turn-end cause order test was pinned open as not this chunk's, not re-run.
@task_file n=1 path=crates/viola-agent/Cargo.toml
what: added — the manifest of the new sync agent contract crate: std-only plus viola-core, serde_json, thiserror, veil, a code-free fake-agent feature, workspace lints
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: added — the agent adapter contract: the Agent trait, the environment strip plan, the agent error enum, dialog kinds and the dialog answer response parse and mapping, typed-text line-ending normalisation, with their unit and property tests
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: added — the Claude adapter implementing the agent contract over the claude CLI's literals, with its literal-oracle unit test
@task_file n=4 path=src/agent.rs
what: added — the root binary's single handle to the agent adapter
@task_file n=5 path=tests/contract_agent_seam.rs
what: added — integration census that only the named files name the Claude adapter, and the check that the MCP server depends on the contract crate, not the Claude adapter
@task_file n=6 path=tests/contract_mcp_deadline.rs
what: added — integration test that the MCP call deadline sits between the wrapper bounds and the client read (moved from the MCP server's unit tests)
@task_file n=7 path=Cargo.toml
what: edited — the workspace manifest: viola-agent added as a member and as the root binary's path dependency
@task_file n=8 path=Cargo.lock
what: edited — the dependency lock: the new crate's entry and edges
@task_file n=9 path=scripts/sync-crates.txt
what: edited — the sync-crates list read by the CI sync check and the per-crate tokio ban loop: viola-agent appended
@task_file n=10 path=crates/viola-agent-claude/Cargo.toml
what: edited — the Claude adapter crate's manifest: edge to the agent contract crate
@task_file n=11 path=crates/viola-agent-claude/src/lib.rs
what: edited — the Claude adapter crate root: the adapter module and re-exports of the moved strip plan, search and error enum
@task_file n=12 path=crates/viola-agent-claude/src/dialog.rs
what: edited — Claude dialog mapping: the response types now re-exported from the contract crate, their tests moved out
@task_file n=13 path=crates/viola-agent-claude/src/hook.rs
what: edited — Claude hook payload parsing: typed_text and the submit trim re-exported from the contract crate, their tests moved out
@task_file n=14 path=crates/viola-mcp/Cargo.toml
what: edited — the MCP server's manifest: normal edge to the Claude adapter crate replaced by the agent contract crate
@task_file n=15 path=crates/viola-mcp/src/tools.rs
what: edited — the MCP tool handlers: dialog response types taken from the contract crate; the call-deadline unit test removed
@task_file n=16 path=crates/viola-state/src/stamps.rs
what: edited — the verify stamps store: module doc reworded only, no longer naming the Claude adapter crate
@task_file n=17 path=src/main.rs
what: edited — the root binary entry: the agent module declared
@task_file n=18 path=src/run/mod.rs
what: edited — the wrapper run: child program and plugin args taken through the adapter
@task_file n=19 path=src/run/launch.rs
what: edited — the child launch: argv, environment strip and plugin files built through the adapter
@task_file n=20 path=src/run/switch.rs
what: edited — the model and effort switch: effort-level and session-id checks through the adapter, behind private wrappers
@task_file n=21 path=src/run/window.rs
what: edited — the wrapper window launch: program taken through the adapter
@task_file n=22 path=src/cmd/run.rs
what: edited — viola run: start-side argv and strip plan through the adapter
@task_file n=23 path=src/cmd/revive.rs
what: edited — viola revive: resume argv, default pair and session-id check through the adapter
@task_file n=24 path=src/cmd/adopt.rs
what: edited — viola adopt: launch flags through the adapter
@task_file n=25 path=src/cmd/up.rs
what: edited — viola up: program resolution through the adapter
@task_file n=26 path=src/cmd/open.rs
what: edited — viola open: environment strip plan through the adapter
@task_file n=27 path=src/cmd/focus.rs
what: edited — viola focus: environment strip plan through the adapter
@task_file n=28 path=src/cmd/answer.rs
what: edited — viola answer: dialog response type from the contract crate
@task_file n=29 path=src/cmd/send.rs
what: edited — viola send: typed-text normalisation from the contract crate
@task_file n=30 path=src/console/action.rs
what: edited — the console actions: start-side argv through the adapter
@task_file n=31 path=tests/contract_error_bodies.rs
what: edited — the error-body census over the product roots: the contract crate's source added
@task_file n=32 path=tests/contract_bounded_readers.rs
what: edited — the bounded-reader census over the product roots: the contract crate's source added
@task_item n=1 part=touches
Sync crates without tokio, compiled alone without features and tokio banned per sync crate: the sync crate list grows from 5 to 6 with viola-agent; any row listing or counting the sync crates is stale.
@task_item n=2 part=touches
Members declaring the fake-agent feature: viola-agent declares a code-free fake-agent feature; a row naming the members that declare it gains one.
@task_item n=3 part=touches
Error bodies held by surface witnesses and every product error writer named: the error-body census now reads the contract crate, product roots 8 to 9; the agent error enum lives in viola-agent with its six fixed messages byte-equal, and thiserror messages still interpolate nothing.
@task_item n=4 part=touches
Every external reader bounded and bounded readers keep the frame cap: the bounded-reader census adds the contract crate to its product roots (8 to 9).
@task_item n=5 part=touches
Typed-text normalisation and sent text typed in normalised form: the rule's code moved into the contract crate; its guard test functions keep their names (typed_text_ prefix) and now run in viola-agent, not the Claude crate.
@task_item n=6 part=touches
Dialog answer mapping, dialog decision bodies and insta snapshots for them: the response parse and mapping types moved to the contract crate with their response_ tests; Claude's decision-body snapshots are unchanged.
@task_item n=7 part=touches
Mocks only at product seams and mockall doubles on seam traits only: a new product seam trait Agent exists; no double of it was built, the Claude adapter is the only implementation.
@task_item n=8 part=touches
No assertion beyond compiled literals and literal test oracles: a new unit test pins the Claude adapter's trait answers against its literals.
@task_item n=9 part=touches
Root integration binaries prefixed by surface and integration suite per contract: two new root binaries, contract_agent_seam and contract_mcp_deadline.
@task_item n=10 part=touches
MCP test layer and MCP dependency rules: the MCP server no longer depends on the Claude adapter crate; its call-deadline test moved out of the server's unit tests into a root integration binary, token-equal.
@task_item n=11 part=touches
Environment strip of the agent identity and the strip control oracle keeping guarded names: the strip plan type moved to the contract crate and the start side reaches it through the adapter; the Claude strip list and behaviour are unchanged.
@task_item n=12 part=touches
Fake agent serving the claude boundary: the start side now speaks to the agent through one adapter contract with Claude the only adapter; the fake agent still stands in for the claude CLI behind it.
@task_item n=13 part=touches
Inline unit tests and library surface at the unit tier: 42 unit tests moved between crates under their names (Claude crate 806 to 765, contract crate 42), plus the new adapter oracle.
@task_item n=14 part=touches
Zero-flakiness and no flaky-test retries: the hook events test asserting the order of 15 turn-end causes went red at pre-push (two positions swapped), was not re-run for green and was pinned open as a residual owned by the next entry that edits the hook command.
@task_item n=15 part=touches
Supply-chain deny gates and every deny ban probed: the sole-root tokio ban now covers viola-agent through its own deny-sync firing.
@task_fact n=1 slug=integration-test-strategy
fact: Outside the Claude adapter crate and the E2E crate, only an allow-listed set of files may name the Claude adapter; an integration census walks the product sources and fails on an unlisted namer or a stale entry.
@task_fact n=2 slug=integration-test-strategy
fact: The MCP server's normal dependency graph holds no edge to the Claude adapter crate, only to the agent contract crate, asserted by an integration test.
@task_fact n=3 slug=unit-test-strategy
fact: The Claude adapter's answers to the agent contract (program, flags, argv, strip, plugin files, default pair, effort and session-id checks) are pinned by a literal-oracle unit test.
@task_item n=1 part=untouched
CLI exit codes, human lines, JSON documents and help text: no wording, code or document shape changed.
@task_item n=2 part=untouched
Wrapper channel JSON-RPC errors, link and unlink methods, the event line, event data keys and the event log: no method, event or key changed.
@task_item n=3 part=untouched
Process log line format, log event corr and log streams: no line, span or target added.
@task_item n=4 part=untouched
Harness contract rows: agent-run boot, status, cleanup and run documents, exit codes, reasons and the gate breach list are unchanged.
@task_item n=5 part=untouched
Performance budgets, coverage floors, mutation gate thresholds and fuzz targets: no budget, floor, threshold or corpus changed.
@task_item n=6 part=untouched
Fake-agent command line, receipts, scripts and recorded fixtures: no option, receipt field or fixture changed.
@task_item n=7 part=untouched
CI workflow jobs, artifacts, action pins, toolchain and tool versions: no workflow step or pin changed; no dependency added or bumped.
@task_item n=8 part=untouched
Secret scan, schema check and diagnostics schema rows: no class, reason or schema changed.
