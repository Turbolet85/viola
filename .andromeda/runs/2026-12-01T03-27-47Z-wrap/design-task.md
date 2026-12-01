@task_prose part=session
The session moved hook-event parsing, dialog classification and its answer body, the readiness screen model, the send's post-conditions, confirm windows and echo counting, and the live-session listing behind the agent adapter contract, as a pure move.
The agent contract trait grew 14 methods and new types (hook and its tier, dialog and dialog tool, screen model, live list with Idle, Busy and Unknown status, live failure with the closed words oversize and malformed); readiness, gate step, the normalised hook and the post-condition moved into the contract crate.
The hook verb's capture arm moved into its own file; an unknown hook word still files nothing and exits 0.
The send's echo read now reads the capped transcript stretch whole instead of in 64 KiB windows; the same bytes are read, the same tags counted, only a count leaves.
No CLI output, exit code, refusal, hint, colour, column, glyph, IPC method, event, log event or env var changed; every suite and CI ran green with no assertion changed.
Nothing was retired and no master was edited by the session.
@task_file n=1 path=crates/viola-agent/src/hook.rs
what: the agent contract's hook surface - the hook word and its tier (spine, activity, session end, tool gate, permission ask), the normalised hook, the dialog and its dialog tool
@task_file n=2 path=crates/viola-agent/src/screen.rs
what: the agent contract's readiness screen model - the readiness states, the gate step and the screen-model trait the send gate reads
@task_file n=3 path=crates/viola-agent/src/send.rs
what: the agent contract's send post-condition - what confirms a local command such as /clear, /compact, /context or /mcp
@task_file n=4 path=crates/viola-agent/src/live.rs
what: the agent contract's live-session listing - the live list, each session's pid, session id and status (idle, busy, unknown), and the closed failure words oversize and malformed
@task_file n=5 path=src/cmd/hook/capture.rs
what: the hook verb's capture arm - files hook payloads or their names only under an absolute directory, answers a dialog from a mapped answer, exits 0
@task_file n=6 path=crates/viola-agent/src/lib.rs
what: the agent contract crate - the one adapter trait every agent answers, its error enum, now with the hook, dialog, readiness, send and live-listing methods
@task_file n=7 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter's answer to the agent contract - its hook-tier and live-status mappings and the 14 new methods by its own literals
@task_file n=8 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude adapter's dialog classification and its tool names and kinds, now mapped onto the contract's dialog
@task_file n=9 path=crates/viola-agent-claude/src/hook.rs
what: the Claude adapter's hook normalising, its normalised hook now the contract's own
@task_file n=10 path=crates/viola-agent-claude/src/ledger.rs
what: the Claude adapter's local-command ledger, its post-condition now the contract's own
@task_file n=11 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate's root, re-exporting the moved contract types for its other callers
@task_file n=12 path=crates/viola-agent-claude/src/screen.rs
what: the Claude adapter's readiness screen and its bound screen, the screen with the verified CLI's signatures bound
@task_file n=13 path=src/cmd/hook.rs
what: the hook verb - reads a hook event, delivers it to the wrapper as a hook.event notification, exits 0
@task_file n=14 path=src/cmd/list.rs
what: the list verb - the board of wrapped and unwrapped sessions from the agents read
@task_file n=15 path=src/cmd/run.rs
what: the run verb - boots the wrapper and its child agent session
@task_file n=16 path=src/run/agents.rs
what: the wrapper's agents read - the live-session listing the board and status read, with its read failure
@task_file n=17 path=src/run/dialog.rs
what: the wrapper's dialog handling - raises a pending dialog and answers it, checking a tool's kind against the dialog kind
@task_file n=18 path=src/run/gate.rs
what: the wrapper's send readiness gate - waits for the input to be ready and refuses on a running turn or an unready input
@task_file n=19 path=src/run/send.rs
what: the wrapper's send - delivers a prompt or local command and confirms it before the readback
@task_file n=20 path=src/run/send/classify.rs
what: the send's classify - tells a prompt from a listed local command and a command with no post-condition (unconfirmable)
@task_file n=21 path=src/run/send/echo.rs
what: the send's echo confirmation - counts a local command's echo tags in the transcript read from the pre-send offset, capped at MAX_FRAME, keeping no byte
@task_file n=22 path=src/run/send/slot.rs
what: the send's confirm slot - the confirm window a send waits within before it reads confirmed or unconfirmable
@task_file n=23 path=src/run/send/test_support.rs
what: the send's test helpers
@task_file n=24 path=tests/contract_agent_seam.rs
what: the agent seam census - the list of files allowed to name the Claude adapter, now 11 entries
@task_file n=25 path=tests/contract_bounded_readers.rs
what: the bounded readers census - the rows naming each reader that caps its input
@task_item n=1 part=touches
Any row describing the hook verb (its exit code, its stderr, its colour rule) is reached indirectly: the verb's capture arm moved and its hook lookup now goes through the adapter contract; behaviour is unchanged, an unknown hook word still exits 0.
@task_item n=2 part=touches
The send readback rows for /clear, /compact, /context and /mcp are reached indirectly: their confirmation post-conditions and confirm windows now come through the adapter contract; the readback words are unchanged.
@task_item n=3 part=touches
The unconfirmable readback and mirror rows are reached indirectly: the listed-command-without-post-condition case is now carried by the contract's local-command answer; the unconfirmable outcome is unchanged.
@task_item n=4 part=touches
Rules that nothing announces success before confirmation and no optimistic send confirmation are reached indirectly through the echo confirmation, now read whole up to the MAX_FRAME cap instead of in chunks; the confirmation itself is unchanged.
@task_item n=5 part=touches
The refusal hints for not-delivered input-not-ready and turn-running are reached indirectly: the readiness gate now takes its screen model from the adapter; the refusals are unchanged.
@task_item n=6 part=touches
The list board rows (STATUS, failed agents read, the board as the list) are reached indirectly: the live listing now arrives as the contract's live list with Idle, Busy and Unknown status and the oversize or malformed failure words; the board's output is unchanged.
@task_item n=7 part=touches
Dialog rows (dialog-pending shown as a cocked strip, the PermissionRequest question held for an answer, the viola answer output) are reached indirectly: dialog classification and its answer body now go through the contract.
@task_item n=8 part=touches
The wrapper fault detail row for other -32602 is reached indirectly: the dialog tool's kind check that raises it is kept by the contract's dialog tool carrying name and kind.
@task_item n=9 part=touches
The CLI verification state rows (verified, unverified-cli) are reached indirectly: the readiness screen binds the CLI's signatures only when verified, now through the adapter's bound screen.
@task_item n=10 part=touches
The run verb's boot and the auto-verify line are reached indirectly: the run boot path now starts the gate with a verified flag; output unchanged.
@task_item n=1 part=untouched
Brand identity, colour palette, typography, spacing, depth, radius and iconography rows: no colour, glyph, column, width or type rule changed.
@task_item n=2 part=untouched
Exit codes, exit 21 causes, strict-modes refusals and fixed refusal pairs: no code, cause or refusal wording changed.
@task_item n=3 part=untouched
The revive, up, link, unlink, focus, verify, last and wait verb outputs and their refusals: none was reached.
@task_item n=4 part=untouched
The fleet console surface, its keys and view: not reached.
@task_item n=5 part=untouched
The web-page absence and the rendered-page absence: no surface added.
@task_item n=6 part=untouched
Help output, verb names and verb groups: no verb added, renamed or retired.
@task_item n=7 part=untouched
Self-validation protocol checks and anti-pattern rows on spinners, shimmer, status dots and emoji: nothing visible changed.
