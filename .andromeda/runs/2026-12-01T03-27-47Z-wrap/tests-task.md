@task_prose part=session
The session moved hook events, dialog classification and answers, the readiness screen, send gating and confirmation, and the live-session listing behind the agent adapter contract, as a pure move with no assertion changed.
The agent contract trait grew 14 methods: hook word lookup, payload normalising, dialog classification, the decision body, the dialog tool and its kind, the transcript path check, the readiness screen model, the paste bound, the local-command post-condition, the confirmation window, the submitted-form match, echo counting, the live-listing arguments and the live-listing parse.
New contract types: Hook with its tier (spine, activity, session-end, tool-gate, permission-ask), DialogTool, Dialog, the ScreenModel trait, LiveList, LiveSession, LiveStatus (idle, busy, unknown) and LiveFailure with the closed words oversize and malformed; Normalised, Readiness, GateStep and PostCondition moved into the contract crate and are re-exported by the Claude adapter.
The hook capture arm moved into its own submodule of the hook verb; the capture branch runs before the contract's word lookup, and an unknown word still files nothing and exits 0.
The echo count now reads the capped transcript stretch whole, up to MAX_FRAME, instead of a 64 KiB sliding window; the same bytes are read and the same tags counted, and only the count leaves the read.
The adapter-seam census allow-list fell from 21 to 11 entries; no IPC method, event kind, log event, socket, env var, dependency or schema changed, and the whole suite, pre-push and CI were green.
@task_file n=1 path=crates/viola-agent/src/hook.rs
what: new module of the agent contract crate: the hook word and its tier, the normalised hook payload, the dialog tool and the dialog record (data and input redacted)
@task_file n=2 path=crates/viola-agent/src/screen.rs
what: new module of the agent contract crate: the readiness words, the readiness gate step and the screen model trait the readiness gate reads
@task_file n=3 path=crates/viola-agent/src/send.rs
what: new module of the agent contract crate: the local-command post-condition a send is confirmed by
@task_file n=4 path=crates/viola-agent/src/live.rs
what: new module of the agent contract crate: the live-session listing, its idle, busy and unknown statuses and its oversize and malformed failure words, with an inline rstest unit case
@task_file n=5 path=src/cmd/hook/capture.rs
what: the hook capture arm, moved out of the hook verb: files each recorded hook payload under the next free index in an absolute directory, names-only capture, and answers a dialog from a recorded answers directory; fails open with exit 0
@task_file n=6 path=crates/viola-agent/src/lib.rs
what: the agent contract crate's root: the Agent trait (grown by 14 methods) and the one AgentError enum; sync, std and viola-core only
@task_file n=7 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter's answers to the Agent contract by its own literals, including the hook-tier and live-status mappings
@task_file n=8 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude adapter's dialog classifier and dialog tools, now mapped onto the contract's dialog types
@task_file n=9 path=crates/viola-agent-claude/src/hook.rs
what: the Claude adapter's hook payload normaliser, its normalised type now taken from the contract
@task_file n=10 path=crates/viola-agent-claude/src/ledger.rs
what: the Claude adapter's ledger of local commands and their post-conditions, the post-condition type now taken from the contract
@task_file n=11 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate root, re-exporting the moved contract types for verify and the fake agent
@task_file n=12 path=crates/viola-agent-claude/src/screen.rs
what: the Claude screen reader for the compiled screen signatures, plus a new bound screen implementing the contract's screen model with the signatures bound only on a verified CLI
@task_file n=13 path=src/cmd/hook.rs
what: the viola hook verb: hook word lookup, stdin normalising, the dialog decision body and delivery to the wrapper, now through the contract; its unit tests take hooks by a helper over the contract
@task_file n=14 path=src/cmd/list.rs
what: the viola list board and its observations, now built from the contract's live listing
@task_file n=15 path=src/cmd/run.rs
what: the viola run start and its boot path, which starts the readiness gate with a verified flag
@task_file n=16 path=src/run/agents.rs
what: the wrapper's read of the agent's live-session listing (bounded read, unreadable listing reads unknown), now returning the contract's live listing
@task_file n=17 path=src/run/dialog.rs
what: the wrapper's dialog raise and answer handling, the tool-kind check against the dialog kind (-32602 on a mismatch) now through the contract's dialog tool
@task_file n=18 path=src/run/gate.rs
what: the readiness gate over the screen model, started with a verified flag in place of the signatures; its tests take the trust label as a local literal
@task_file n=19 path=src/run/send.rs
what: the wrapper's send path, now taking its bounds and windows from the contract
@task_file n=20 path=src/run/send/classify.rs
what: the send classifier telling a prompt from a ledger-listed local command and a listed command without a post-condition (unconfirmable)
@task_file n=21 path=src/run/send/echo.rs
what: the local-command echo confirmation: the transcript read from the pre-send offset, capped at MAX_FRAME, counting echo tags with no byte kept; symlink refused
@task_file n=22 path=src/run/send/slot.rs
what: the send confirmation slot and its confirmation window expiry, the window now from the contract
@task_file n=23 path=src/run/send/test_support.rs
what: shared send test helpers, now built over the contract's types
@task_file n=24 path=tests/contract_agent_seam.rs
what: the adapter-seam census: only the named files name the Claude adapter, its allow-list of namers cut from 21 to 11 entries, held by a remove-the-guard control
@task_file n=25 path=tests/contract_bounded_readers.rs
what: the bounded-readers census of every external reader and its cap; two of its rows now point at the moved hook capture arm
@task_item n=1 part=touches
The bounded-readers rules (every external reader bounded, bounded readers keep the frame cap): the echo read now reads the capped stretch whole up to MAX_FRAME, and two census rows point at the moved capture arm; the cap is unchanged.
@task_item n=2 part=touches
The local-command rules (confirmed by post-condition only, a local command without a post-condition is unconfirmable, /clear by a new session, /compact by its same session, the compact confirmation window): the post-condition and its window now come from the agent contract, the unlisted-versus-listed-without-post split kept.
@task_item n=3 part=touches
Send confirmation window expiry and the trailing-trim match: the window and the submitted-form match are now contract answers of the adapter.
@task_item n=4 part=touches
The echo oracle that skips the one allowed word and the echo-confirmed local command of the fake agent: echo tags are now counted through the contract, and the echo tests take the tag as a local literal.
@task_item n=5 part=touches
The readiness gate rules (screen read only for compiled signatures, readiness gate tested by its refusals, GATE_MAX_WAIT, the readiness stall report, the vt100 feed panic-safe): the gate reads a contract screen model whose signatures are bound only on a verified CLI.
@task_item n=6 part=touches
The unverified-CLI gate and unverified CLI degrading to send only: the screen model and decision bodies now take the verified state through the contract.
@task_item n=7 part=touches
The agents-listing rules (unreadable or unparseable listing reads unknown, the agents parser oracle, list reads a live wrapper, session-live reading fails open): the listing now parses through the contract into idle, busy or unknown with oversize and malformed failures.
@task_item n=8 part=touches
The dialog decision body rules (dialog answer mapping, decision body gate, decision bodies pinned by insta snapshots, no decision body without a driver and a stamp, the hook decision body contract items): the body is now produced through the contract; no snapshot or assertion changed.
@task_item n=9 part=touches
The dialog tool-kind check and channel -32602 items: the dialog tool now carries its kind through the contract so the mismatch check is kept.
@task_item n=10 part=touches
The hook rules (hooks fail open, unwrapped session hooks a no-op, unknown hook payload fields tolerated, unknown events counted and skipped, hook instance check first): the hook word and tier now come from the contract, the capture branch runs before the lookup, an unknown word still exits 0.
@task_item n=11 part=touches
Hook payload recording (recorded locally by verify, replayed in CI, fixtures named by hook event, recorded hook payloads walked by one test): the capture arm that files them moved to its own submodule, behaviour unchanged.
@task_item n=12 part=touches
Mocks only at product seams and mockall on seam traits only: the Agent seam trait grew 14 methods.
@task_item n=13 part=touches
Sync crates without tokio, tokio banned per sync crate, sync crates compiling alone: the contract crate gained the hook, screen, send and live modules with its manifest unchanged.
@task_item n=14 part=touches
No orphan modules: the contract crate and the root binary each gained new modules.
@task_item n=15 part=touches
Literal test oracles, contract tables literal, no assertion beyond compiled literals: tests now take the trust label, echo tag and probe commands as local literals and the adapter's answers are pinned by literal unit cases.
@task_item n=16 part=touches
Bounded remove-the-guard witness: the census control removing one allow-list entry also moves the fixed array length from 11 to 10.
@task_item n=17 part=touches
Fake agent and verify fixtures as the contract, the fake agent serving the claude boundary: verify and the fake agent keep the moved types through the adapter's re-exports.
@task_item n=18 part=touches
The thiserror-messages-interpolate-nothing rule and errors sanitized: the new live failure is a plain enum without thiserror, its detail a closed word.
@task_fact n=1 slug=test-strategy
fact: A remove-the-guard control that drops an entry of a fixed-size array moves the array's length with the line, or the case cannot compile and reads no result on its own assertion.
@task_fact n=2 slug=unit-test-strategy
fact: The live-session listing's failure reads one of two closed words, oversize or malformed, pinned by an inline unit case.
@task_fact n=3 slug=unit-test-strategy
fact: The Claude adapter's answers to the agent contract (hook tiers, live statuses, windows and bounds) are pinned by unit cases against its own literals, and each mapping ends in a wildcard arm so a control's removal compiles and fails on its assertion.
@task_item n=1 part=untouched
CI integration, workflows, Actions pinning, artifacts and caching: no workflow, gate surface or dev-tool version changed.
@task_item n=2 part=untouched
Quality gates, coverage floors, mutation thresholds and performance budgets: no threshold, floor or budget moved.
@task_item n=3 part=untouched
The test harness contract (agent-run boot, status, cleanup, run, pre-push, gate, secret scan, schema check): no harness command or document changed.
@task_item n=4 part=untouched
Log format, log event corr and the event line: no log event, event kind or field changed.
@task_item n=5 part=untouched
The MCP surface (tools list, tool results, stdin line cap, invalid-params fields) and revive refusal codes and exits: untouched.
@task_item n=6 part=untouched
Wrapper channel JSON-RPC errors other than the dialog tool-kind check, strict-modes refusals, socket directory and server identity checks: no IPC method or check changed.
@task_item n=7 part=untouched
Fixture recording hygiene, scrubbing, the fake-agent command line and its receipts: no fixture or fake-agent option changed.
@task_item n=8 part=untouched
Absences (browser suite, Windows and macOS, database, outbound HTTP, deploy stage): none added or removed.
