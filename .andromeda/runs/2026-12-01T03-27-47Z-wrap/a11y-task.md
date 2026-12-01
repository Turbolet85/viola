@task_prose part=session
The session moved hook event parsing, dialog classification and its answer body, the readiness screen model, the send's post-conditions, confirm windows and delivery match, and the live-session listing behind the agent adapter contract; a pure move, no assertion changed, no printed string, exit code, refusal word, log event or IPC method added or changed.
The contract crate gains hook, screen, send and live modules and its agent trait grows by 14 methods; the Claude adapter answers them by its literals, and a bound screen type carries the screen signatures once verified.
The hook capture arm moved into its own module of the hook command, unchanged in behaviour: an unknown hook word still files nothing and exits 0.
The local-command echo count now reads the capped transcript stretch whole, up to the MAX_FRAME cap, instead of a 64 KiB sliding window; the same bytes read, the same tags counted, only the count leaves.
The live listing now yields a contract list with a closed failure word (oversize or malformed) in place of the adapter's own rows; the listing's consumers read the same row, pid, session id and status.
The agent-seam census list shrank from 21 to 11 entries; the whole suite, pre-push and CI are green.
@task_file n=1 path=crates/viola-agent/src/hook.rs
what: the agent contract's hook word and its tier, the normalised hook event and the dialog record with its tool (internal crate)
@task_file n=2 path=crates/viola-agent/src/screen.rs
what: the agent contract's readiness screen model and its readiness and gate-step verdicts (internal crate)
@task_file n=3 path=crates/viola-agent/src/send.rs
what: the agent contract's send post-condition (internal crate)
@task_file n=4 path=crates/viola-agent/src/live.rs
what: the agent contract's live-session list, its idle, busy or unknown status and its closed failure words oversize and malformed (internal crate)
@task_file n=5 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract itself, the trait every agent answers (internal crate)
@task_file n=6 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter's answers to the contract, the hook-tier and live-status mappings by literal (internal crate)
@task_file n=7 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude dialog classifier and its tool kinds, now mapped onto the contract's dialog (internal crate)
@task_file n=8 path=crates/viola-agent-claude/src/hook.rs
what: the Claude hook event normaliser (internal crate)
@task_file n=9 path=crates/viola-agent-claude/src/ledger.rs
what: the Claude local-command ledger and its post-conditions (internal crate)
@task_file n=10 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate root, re-exporting the moved contract types (internal crate)
@task_file n=11 path=crates/viola-agent-claude/src/screen.rs
what: the Claude screen and its compiled screen signatures, now bound into a screen model when verified (internal crate)
@task_file n=12 path=src/cmd/hook.rs
what: viola hook, the hook event and dialog calls the plugin makes to the wrapper
@task_file n=13 path=src/cmd/hook/capture.rs
what: the hook capture arm, filing hook payloads or names only under an absolute directory, exit 0
@task_file n=14 path=src/cmd/list.rs
what: viola list, the board and its unwrapped read-only rows from the claude agents read
@task_file n=15 path=src/cmd/run.rs
what: viola run, the start of a wrapped session and its TUI passthrough
@task_file n=16 path=src/run/agents.rs
what: the claude agents read, the live-session listing that fails open
@task_file n=17 path=src/run/dialog.rs
what: the wrapper's dialog pending and answer path, held up to the dialog hold
@task_file n=18 path=src/run/gate.rs
what: the readiness gate over the screen signatures, deciding input-not-ready
@task_file n=19 path=src/run/send.rs
what: the confirmed send to a wrapped session
@task_file n=20 path=src/run/send/classify.rs
what: the send classifier telling a prompt from a local command
@task_file n=21 path=src/run/send/echo.rs
what: the local-command echo confirmation, the transcript read bounded by MAX_FRAME counting tags with no byte kept
@task_file n=22 path=src/run/send/slot.rs
what: the send slot and its confirm window
@task_file n=23 path=src/run/send/test_support.rs
what: the send's test support
@task_file n=24 path=tests/contract_agent_seam.rs
what: the agent-seam census, the list of files allowed to name the Claude adapter
@task_file n=25 path=tests/contract_bounded_readers.rs
what: the bounded-readers census, the rows naming each bounded reader's file
@task_item n=1 part=touches
Internal crates not assertable: the contract crate gains hook, screen, send and live modules and the Claude adapter a bound screen type; still internal, no output of their own.
@task_item n=2 part=touches
Compiled shapes over the screen signatures and no screen-content parsing beyond signatures: the readiness screen now sits behind the contract's screen model, the signatures bound at construction when verified, the parsing itself unchanged.
@task_item n=3 part=touches
Send refused while the human types, and the send refusals input-not-ready and no-prompt-submitted: the readiness gate now takes a verified flag and the adapter's screen model; same refusal words, same behaviour.
@task_item n=4 part=touches
Critical path confirmed send and readback: the send's post-conditions, confirm window, delivery match and echo count now come from the adapter; the echo read now holds the capped stretch whole up to MAX_FRAME instead of a sliding window, same count, no byte kept.
@task_item n=5 part=touches
Critical path dialog pending then answer, and the dialog hold bounding the driver: dialog classification, its tool kind check and the answer body now come through the contract; the hold and the event line unchanged.
@task_item n=6 part=touches
claude agents read fails open: the live listing now returns the contract's live list with closed failure words oversize and malformed; it still fails open, the board's rows unchanged.
@task_item n=7 part=touches
viola list board and its unwrapped read-only separator: the board's observations now come from the contract's live list, status idle, busy or unknown; same rows, same caption, same separator.
@task_item n=8 part=touches
viola hook event and dialog calls and their refusals (server not the recorded wrapper, socket directory failure, strict-modes failure): the hook word is now looked up through the contract, the capture arm running first; refusals unchanged.
@task_item n=9 part=touches
viola run TUI passthrough and zero viola bytes on the terminal: the run start now builds the readiness screen through the adapter; no byte reaches the terminal that did not before.
@task_item n=10 part=touches
Time bounds fall on the driver only: the confirm window and paste bound are now the adapter's answers, the values unchanged.
@task_item n=1 part=untouched
CLI refusal layout, unable and hint lines, reason codes, hints, exit codes and the --json failure and fault documents: no string, code or document moved.
@task_item n=2 part=untouched
Colour and SGR rules, NAME truncation, dim stale rows and the amber DIALOG word: no printed styling changed.
@task_item n=3 part=untouched
viola --help, viola verify, revive, link and unlink, plugin install, switch, up and wait output: none reached.
@task_item n=4 part=untouched
Screen-reader targets and setups, the manual keyboard and Orca passes, and the console's keys: no human-facing surface changed.
@task_item n=5 part=untouched
CI integration, the a11y gate, zero flakiness, the mutation audit and the structured violation JSON: no gate, threshold or harness changed.
@task_item n=6 part=untouched
Scope, tier, conformance and the absences of a frontend, touch surface, rendered page, i18n and user time limit: none changed.
