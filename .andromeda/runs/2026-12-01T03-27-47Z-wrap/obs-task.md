@task_prose part=session
The session moved hook events, dialog answers, send gating and confirmation, the readiness screen model and the live-session listing behind the agent adapter contract, as a pure move with no assertion changed.
The viola-agent contract crate gained the hook, screen, send and live modules and fourteen trait methods; Claude's adapter answers them by its own literals, and the readiness gate takes a verified flag in place of bound signatures.
Hook tiers are now named in the contract: Spine, Activity, SessionEnd, ToolGate and PermissionAsk; the live listing reports Idle, Busy or Unknown, and a listing failure is one of the closed words oversize or malformed.
The hook capture arm moved into its own module of the hook role; an unknown hook word still files nothing and exits 0.
The transcript echo read now reads the capped stretch whole, up to MAX_FRAME, instead of a sliding window; the same tags are counted and only the count leaves the read.
No log event, log field, detail word, IPC method, socket, env var, dependency or schema was added or changed; the hook role keeps its hook.event notify, and the full suite, pre-push and CI were green.
@task_file n=1 path=crates/viola-agent/src/hook.rs
what: new, the agent contract's hook word, hook tier, normalised hook payload and dialog types (dialog data and input redacted)
@task_file n=2 path=crates/viola-agent/src/screen.rs
what: new, the agent contract's readiness verdicts, gate steps and the screen model trait behind the readiness gate
@task_file n=3 path=crates/viola-agent/src/send.rs
what: new, the agent contract's send post-condition, which decides how a confirmed send's window closes
@task_file n=4 path=crates/viola-agent/src/live.rs
what: new, the agent contract's live-session listing, its idle, busy or unknown status and its closed failure words oversize and malformed
@task_file n=5 path=src/cmd/hook/capture.rs
what: new, the hidden hook capture arms (the --capture arms), moved whole out of the hook role's entry
@task_file n=6 path=crates/viola-agent/src/lib.rs
what: edited, the viola-agent contract crate's root, the Agent trait grown by fourteen methods; the crate emits no telemetry
@task_file n=7 path=crates/viola-agent-claude/src/adapter.rs
what: edited, Claude's adapter answering the contract by its literals, the hook-tier and live-status mappings
@task_file n=8 path=crates/viola-agent-claude/src/dialog.rs
what: edited, Claude's dialog classification, now converting to the contract's dialog and dialog tool
@task_file n=9 path=crates/viola-agent-claude/src/hook.rs
what: edited, Claude's hook stdin normalisation, its normalised type now the contract's
@task_file n=10 path=crates/viola-agent-claude/src/ledger.rs
what: edited, Claude's capability ledger lists, its post-condition type now the contract's
@task_file n=11 path=crates/viola-agent-claude/src/lib.rs
what: edited, the Claude adapter crate's root, re-exporting the moved contract types
@task_file n=12 path=crates/viola-agent-claude/src/screen.rs
what: edited, Claude's vt100 screen reading for readiness, plus a bound screen implementing the contract's screen model
@task_file n=13 path=src/cmd/hook.rs
what: edited, the viola hook role's entry, resolving the hook word through the adapter contract and keeping the hook.event notify
@task_file n=14 path=src/cmd/list.rs
what: edited, viola list and its liveness observations, now read from the contract's live listing
@task_file n=15 path=src/cmd/run.rs
what: edited, the viola run boot path, starting the readiness gate with a verified flag
@task_file n=16 path=src/run/agents.rs
what: edited, the wrapper's claude agents probe reader, returning the contract's live listing
@task_file n=17 path=src/run/dialog.rs
what: edited, the wrapper's dialog handling, classifying and answering dialogs through the adapter contract
@task_file n=18 path=src/run/gate.rs
what: edited, the readiness gate over the screen model, taking a verified flag in place of signatures
@task_file n=19 path=src/run/send.rs
what: edited, the wrapper's confirmed send path, its paste bound from the adapter
@task_file n=20 path=src/run/send/classify.rs
what: edited, the send classifier telling a prompt from a local command and an unconfirmable one, through the adapter
@task_file n=21 path=src/run/send/echo.rs
what: edited, the transcript echo read that confirms a local command, now read whole up to MAX_FRAME and counted by the adapter
@task_file n=22 path=src/run/send/slot.rs
what: edited, the send slot and its confirmation window, the window length from the adapter
@task_file n=23 path=src/run/send/test_support.rs
what: edited, test support for the send path
@task_file n=24 path=tests/contract_agent_seam.rs
what: edited, the adapter-seam census naming the files allowed to name the Claude adapter, cut from 21 to 11 entries
@task_file n=25 path=tests/contract_bounded_readers.rs
what: edited, the bounded-readers census, two rows now naming the capture arm's module
@task_item n=1 part=touches
viola-agent emits no telemetry: the contract crate gained the hook, screen, send and live modules and still emits none, stays sync and viola-core only.
@task_item n=2 part=touches
Transcript echo read uninstrumented and transcripts not a contract: the echo read now reads the capped stretch whole up to MAX_FRAME instead of chunks; still uninstrumented, still counts only, no transcript byte kept.
@task_item n=3 part=touches
The run.confirm_window close rows (ordinary send, clear, compact, context) and the compact confirmation window: the window length and the post-condition that closes it now come from the adapter contract, unchanged in value.
@task_item n=4 part=touches
Hidden capture arms uninstrumented and writing no lines, and the hook stdout capture arms row: the arm moved into its own module, and still writes no line; an unknown word files nothing and exits 0.
@task_item n=5 part=touches
viola hook keeps exit 0, unwrapped hook is a no-op and hook silent without an instance: the hook word is now resolved through the adapter contract, and the capture branch runs before that lookup.
@task_item n=6 part=touches
Spine hook and session-end hook budgets and perf gates: the hook tiers they are named for are now the contract's Spine and SessionEnd tiers, budgets unchanged.
@task_item n=7 part=touches
Hook stdout carries the decision body only and the viola hook event stdout row: the decision body is now produced through the adapter contract.
@task_item n=8 part=touches
claude agents probe rows: output untrusted, parse failure reads unknown, the claude-agents-json parse-rejected line and spawn log, and the agents-probe subject: the listing now parses into the contract's live list; the log words claude-agents-json and agents-probe stay.
@task_item n=9 part=touches
parse-rejected detail oversize and malformed: the contract's live-listing failure carries these same closed words.
@task_item n=10 part=touches
list --json liveness and the console agents-probe volume: viola list's observations now read the contract's live list, its idle, busy or unknown status.
@task_item n=11 part=touches
Manual span on the readiness gate and the run.readiness_gate send span attribute: the gate now starts over the contract's screen model with a verified flag.
@task_item n=12 part=touches
No telemetry from screen content, vt100 panics contained and the vt100 feed panic contained: the screen is now fed through the contract's screen model, its poison step kept.
@task_item n=13 part=touches
Dialog content never logged and the dialog log fields: dialogs are now the contract's type with data and input redacted.
@task_item n=14 part=touches
Wrapper send-refused detail rows (paste-cut, input-not-ready, turn-running, no-prompt-submitted) and the unconfirmable send line: the paste bound and the local-command split now come from the adapter, unchanged in behaviour.
@task_item n=15 part=touches
Hook stdin parse-rejected with unknown-value: hook normalisation now runs through the adapter contract's normalise.
@task_item n=16 part=touches
Wrapped claude internals are not a contract: Claude's hook words, screen signatures and transcript forms stay in the adapter behind the contract.
@task_item n=17 part=touches
The hook log line, hook-invoked and hook-decision fields: the hook role still notifies hook.event and emits the same lines.
@task_item n=1 part=untouched
CI gates, the secret scan, artifact uploads and retention: no gate surface or job changed.
@task_item n=2 part=untouched
Panic capture, catch sites and the panic line: no panic handling changed.
@task_item n=3 part=untouched
The MCP server, its stdout and its refusals, and the channel JSON-RPC lines and their corr and conn: no IPC method or line changed.
@task_item n=4 part=untouched
The events log, heartbeat and liveness thresholds, and state recovery: no event kind or threshold changed.
@task_item n=5 part=untouched
Diagnostics file paths, modes, service identity, log levels and the logging stack: no sink, field or level changed.
@task_item n=6 part=untouched
Telemetry absences (OTel, exporters, error reporters, network egress) and metrics derived from logs: no capability added.
@task_item n=7 part=untouched
Process-exit and exit-1 or exit-21 detail codes, strict-modes and socket-directory refusals: no detail word added or moved.
