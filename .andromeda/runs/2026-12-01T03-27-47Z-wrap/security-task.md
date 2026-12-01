@task_prose part=session
The session moved the Claude-specific session paths behind the agent contract crate as a pure move: hook word parsing, hook payload normalising, dialog classification and its answer body, the dialog tool and its kind, the transcript path shape check, the readiness screen model, the send's paste bound, local-command post-conditions, confirm windows, delivery match, echo counting and the live agents listing.
The contract crate gained hook, screen, send and live modules; it stays sync, std plus viola-core only, its manifest unchanged; no dependency was added or bumped.
The Claude adapter answers each new contract method by its own literals; a new bound screen type binds the compiled signatures only when the CLI is verified, and the readiness gate now takes a verified flag in place of a signatures handle.
The hook capture arm moved into its own module of the hook command and now runs before the contract's word lookup; an unknown word still files nothing and exits 0.
The transcript echo read now reads the capped stretch whole up to MAX_FRAME and counts tags through the adapter, instead of a 64 KiB sliding window: the same bytes read, the same tags counted, only the count leaves, peak memory up to MAX_FRAME.
No IPC method, event kind, log event, socket, port, env var, schema or config changed; hook delivery keeps its hook.event notify; the census of adapter-naming files went from 21 to 11 entries and two bounded-reader census rows now name the capture module.
@task_file n=1 path=crates/viola-agent/src/hook.rs
what: the agent contract crate's hook surface: the hook word and its closed hook tier, the normalised hook payload, the dialog tool with its kind and the classified dialog with its data and input redacted
@task_file n=2 path=crates/viola-agent/src/screen.rs
what: the agent contract crate's readiness surface: the readiness and gate-step closed values and the screen model trait (feed, resize, poison, size, rows, verdict)
@task_file n=3 path=crates/viola-agent/src/send.rs
what: the agent contract crate's send post-condition closed enum
@task_file n=4 path=crates/viola-agent/src/live.rs
what: the agent contract crate's live session listing: the list, each session's status as a closed enum, and the read failure with its closed detail words oversize and malformed
@task_file n=5 path=src/cmd/hook/capture.rs
what: the hidden hook capture arm: captures filed owner-only under an absolute dir, the names-only mode, answers read capped from closed probe ids, exit 0 on any failure
@task_file n=6 path=crates/viola-agent/src/lib.rs
what: the agent contract crate's Agent trait, the shared validators and the one AgentError enum, now with the fourteen session-path methods
@task_file n=7 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter's answer to the Agent contract: the hook tier and live status mappings and each method answered by Claude's compiled literals
@task_file n=8 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude adapter's dialog classifier and its dialog tool list, now converted into the contract's dialog and tool types
@task_file n=9 path=crates/viola-agent-claude/src/hook.rs
what: the Claude adapter's tolerant hook payload parser and normaliser, its normalised type now re-exported from the contract
@task_file n=10 path=crates/viola-agent-claude/src/ledger.rs
what: the Claude adapter's ledger of local commands, their post-conditions and the non-editing list, its post-condition type now re-exported from the contract
@task_file n=11 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate root, re-exporting the moved contract types
@task_file n=12 path=crates/viola-agent-claude/src/screen.rs
what: the Claude adapter's vt100 screen model read against compiled signatures, with the new bound screen that binds them only when verified
@task_file n=13 path=src/cmd/hook.rs
what: the viola hook command: the strict-modes and instance checks, the bounded hook stdin read, the tolerant parse, hook.event and hook.dialog delivery, silent exit 0; it now resolves the hook word through the contract
@task_file n=14 path=src/cmd/list.rs
what: the viola list board, reading the live agents listing through the contract's live list
@task_file n=15 path=src/cmd/run.rs
what: the viola run start path that wires the wrapper, the version gate and the readiness gate
@task_file n=16 path=src/run/agents.rs
what: the bounded fail-open claude agents read resolved from PATH, now parsed into the contract's live list with its closed failure
@task_file n=17 path=src/run/dialog.rs
what: the wrapper's dialog raise and answer path, re-checking a dialog tool's kind against the dialog kind with -32602 on a mismatch
@task_file n=18 path=src/run/gate.rs
what: the input box readiness gate read from compiled literals, now started with a verified flag
@task_file n=19 path=src/run/send.rs
what: the wrapper's send path: one bracketed paste and its delivery confirmation
@task_file n=20 path=src/run/send/classify.rs
what: the stdin classifier and the closed non-editing list of local commands, now through the contract's local command answer
@task_file n=21 path=src/run/send/echo.rs
what: the transcript echo read, bounded at MAX_FRAME and count-only, refusing a symlink
@task_file n=22 path=src/run/send/slot.rs
what: the send slot and its confirm window
@task_file n=23 path=src/run/send/test_support.rs
what: test-only support for the send path's units
@task_file n=24 path=tests/contract_agent_seam.rs
what: the census of files allowed to name the Claude adapter, held by the seam-allow control
@task_file n=25 path=tests/contract_bounded_readers.rs
what: the bounded readers census: every product reader bounded or named
@task_item n=1 part=touches
decision/agent-contract-shared-validators: the contract crate now also carries hook parsing, dialog classification and its answer body, the transcript path check, the readiness screen model, send post-conditions and windows and the live listing; a picker checks whether the row's list of what lives in the contract crate is now stale.
@task_item n=2 part=touches
decision/transcript-read-bounded: the echo read now reads the stretch from the pre-send offset whole up to MAX_FRAME instead of in 64 KiB windows; the cap, the count-only result and the guards echo_a_symlink_is_refused and echo_a_read_is_capped_at_max_frame are unchanged; read as holding, flag only if the row's cell promises a chunked or memory-bounded read.
@task_item n=3 part=touches
decision/reads-capped-at-max-frame, decision/max-frame-cap and decision/max-frame-shared-cap: indirectly, through the echo read that now holds up to MAX_FRAME in memory at once; the cap itself is unchanged.
@task_item n=4 part=touches
decision/hook-capture-arm, decision/capture-arms-isolated and decision/capture-answers-closed-probe-ids: the capture arm moved into its own module and now runs before the contract's word lookup; an unknown word files nothing and exits 0; its behaviour unchanged.
@task_item n=5 part=touches
decision/bounded-readers-census: two census rows now name the capture module in place of the hook command; the row count is unchanged.
@task_item n=6 part=touches
decision/hook-unknown-event-silent-exit, decision/tolerant-hook-parsing, decision/hook-security-fields-closed and decision/hook-security-fields-closed-enums: hook word lookup and payload normalising now go through the contract, with a closed hook tier enum; unknown events still exit silently.
@task_item n=7 part=touches
decision/hook-silent-exit-zero, decision/hook-silent-and-exit-zero, decision/hook-strict-check-first and decision/hook-instance-check-first: indirectly, rules over the hook command whose word resolution and capture ordering moved.
@task_item n=8 part=touches
decision/input-box-readiness-from-literals, decision/verify-screen-read-against-literals and decision/dialog-answers-need-verify-stamp: the readiness screen is now a contract screen model; the adapter's bound screen binds compiled signatures only when verified, and the gate takes a verified flag instead of a signatures handle.
@task_item n=9 part=touches
decision/vt100-feed-isolated, decision/vt100-feed-under-panic-catch, decision/vt100-feed-bounded-queue and decision/vt100-inside-catch-unwind: indirectly, the screen model they rule over is now reached through the contract trait (feed, poison, verdict).
@task_item n=10 part=touches
decision/claude-agents-read-fail-open, decision/claude-agents-resolved-from-path and decision/agents-row-name-not-a-target: the live agents listing is now parsed through the contract into a live list, its failure a closed enum with detail words oversize and malformed; the read and its four callers unchanged.
@task_item n=11 part=touches
decision/transcript-path-shape-check and decision/transcript-path-redacted: the transcript path shape check is now a contract method the adapter answers; the hook payload and dialog data stay redacted.
@task_item n=12 part=touches
decision/stdin-closed-non-editing-list and decision/non-editing-list-measured-only: the classifier now reads local commands through the contract, which keeps an unlisted text apart from a listed command with no post-condition; the list itself unchanged.
@task_item n=13 part=touches
contract/channel-errors/32602 and contract/channel-errors/-32602: the dialog tool now crosses the contract with its kind so the wrapper's -32602 kind re-check stays.
@task_item n=14 part=touches
decision/send-text-is-one-bracketed-paste, decision/bridge-send-one-bracketed-paste and decision/delivery-confirmation-trailing-tolerance: the paste bound, confirm window and submitted-form match now come from the contract; behaviour unchanged.
@task_item n=15 part=touches
contract/wrapper-channel-methods/hook-event, contract/wrapper-channel-methods/hook-dialog and contract/channel-frames/hook-event-revalidation: indirectly, hook delivery still notifies hook.event; no channel method changed.
@task_item n=16 part=touches
decision/sync-crate-tokio-ban, decision/sync-crates-tokio-free and decision/no-tokio-in-sync-crates: the contract crate gained four modules and stays sync and tokio-free, its manifest unchanged.
@task_item n=17 part=touches
decision/api-error-classes-adapter-only and decision/effort-word-check-in-agent-crate: the Claude-specific literals stay inside the adapter, which answers the contract; no class moved out.
@task_item n=18 part=touches
decision/test-seams-fake-agent-only and decision/fake-agent-hook-panic-seam: indirectly, the fake agent keeps the moved types through the adapter's re-exports.
@task_fact n=1 slug=input-validation
fact: The live agents listing crosses the agent contract as a closed live list whose read failure is a closed enum with the detail words oversize and malformed only; no upstream text crosses with it.
@task_fact n=2 slug=input-validation
fact: Each hook word maps in the adapter to one closed hook tier (spine, activity, session end, tool gate, permission ask), and a word with no mapping is no hook.
@task_item n=1 part=untouched
Authentication and authorization: peer euid checks, socket directory checks, socket modes and server verification before any frame are not reached; no socket, endpoint or IPC method changed.
@task_item n=2 part=untouched
Dependency security: no crate added, bumped or removed, no workflow, toolchain pin, deny config or advisory changed.
@task_item n=3 part=untouched
Secret management: child environment stripping, credentials and the canary scan are not reached; no env var added.
@task_item n=4 part=untouched
The MCP server, its tools, inputs, stdin line cap and isError results are unchanged.
@task_item n=5 part=untouched
revive, the snapshot, the pinned binary and plugin install, the trust record and the release-check rows are not reached.
@task_item n=6 part=untouched
Diagnostics, process log and event log contents: no log event, line field or word was added or changed.
@task_item n=7 part=untouched
Threat-model absences (network, hosting, secrets, accounts, release stage) stand: no capability was added or removed.
