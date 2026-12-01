@history_item n=1 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Input Validation: 1 row) — added decision/agent-contract-shared-validators: dialog response parsing, the closed DialogKind / answer-behaviour enums and typed_text moved into the contract crate viola-agent, the Claude adapter re-exporting them; it landed PROVISIONAL on the delegate's word alone (OF-3). This chunk extends exactly that contract (hook, dialog, readiness, send, listing methods) and rests on an unratified home for the validators; any further validator move must keep the re-export rule and carry OF-3's open word.

@history_item n=2 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** (Input Validation: 3 rows) — gave decision/shared-validators-in-core its named exception (a validator living outside viola-core), and widened decision/child-output-tolerant(-unknown) to "unknown or a closed failure word". Precedent: a validator moved off viola-core needs the except clause named; child output parsing behind the seam must still fail into closed words.

@history_item n=3 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** (Input Validation, Threat Model, Data Protection, Anti-Patterns) — extended decision/shared-validators-in-core's except to the Claude transcript path shape check in the Claude adapter crate (called by both hook and wrapper), added decision/transcript-path-shape-check, decision/transcript-read-bounded, decision/transcript-path-redacted, gave contract/wrapper-channel-methods/hook-event its optional transcript param re-checked by the wrapper, and rewrote decision/compiled-classification-sources (local commands by compiled name alone or with one space and arguments). These are the hook/echo/classify paths this chunk reroutes: the both-sides re-check, the redaction and the compiled-only classification must survive the move (ratified 2026-11-17).

@history_item n=4 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (Input Validation 2 of 2) — added decision/effort-word-check-in-agent-crate: a check placed beside the claude flag literals in the Claude adapter crate as a sibling row, because the shared-validators except cell was at its bound. Precedent (and trap) for where a Claude-specific validator may live and how a cell-bound except is worked around when the seam moves validators.

@history_item n=5 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — the wrapper serves hook.event re-validated (five hook kinds, object data, prompt-submitted text + origin harness|human; invalid not appended); hook stdin read through take(MAX_FRAME + 1) so oversize is detected; event word mapped into the closed HookEvent; fail-open details oversize-stdin · malformed-json · channel-unreachable. The origin of the hook-parse rows (hook-stdin-never-truncated, contract/hook-stdin/*, hook-decision-detail/*) the chunk moves behind the contract.

@history_item n=6 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — FAKE_AGENT_HOOK_PANIC test seam named only in src/cmd/hook/seam.rs, fired after obs init so hook still fails open, plus G2's exact-path exemption `src/cmd/hook/seam.rs:<digits>` (whole-string compare). Trap: moving hook parse code must not move the seam or its panic line off that exact path, or G2 and decision/fake-agent-hook-panic-seam break.

@history_item n=7 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** (the hidden hook --capture arm) — the capture arm writes the raw payload, reads no VIOLA_*, no obs init, no channel, always exit 0; it runs ahead of the instance check. The verify host half stays out of scope, but the capture arm lives in src/cmd/hook.rs beside the parse the chunk reroutes (decision/hook-strict-modes-first's except).

@history_item n=8 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** (hook.dialog / answer validation) — hook.dialog params: closed kind, object data, closed hook_event, closed-or-absent tool/input/continuation, an invalid frame not registered; answer: dialog_id u64, closed per-kind response then validate_paste_text; classify maps into DialogKind / DialogTool, a malformed payload fails open, one stdout write, the reply read bounded. Origin of contract/channel-frames/hook-dialog-params, answer-params and decision/hook-security-fields-closed-enums that src/run/dialog.rs keeps through the contract.

@history_item n=9 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** (run's strict stamps read) — the standing ban: never answer non-null unless run's gate read ledger/stamps.json through the strict check. Origin of decision/version-gate-strict-stamps-read and the unverified-cli gate the dialog path consults; the gate stays in the Claude host half, but the dialog answer reached through the contract must still consult it.

@history_item n=10 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — dialog_hold_s read once at the wrapper's start by run::dialog::read_hold into viola-core's DialogHold (60–3600, default 60, no env or flag), and the hook's reply read bounded at DIALOG_HOLD_MAX + 5 s (3605 s). Origin of decision/dialog-hold-config-only, hook-dialog-reply-read-bound and contract/config-json/dialog-hold-s; the hold read lives in src/run/dialog.rs, which this chunk reroutes.

@history_item n=11 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — question option description/preview taken only as strings else null and crossing into events, hook.dialog, wait --json and MCP wait; Stop's background_tasks carried as a count only with a drift entry for a non-array. Origin of decision/question-option-text-crosses-boundary and stop-background-tasks-count-only: the adapter's hook parse must keep these exact crossing widths.

@history_item n=12 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** — the vt100 feed in src/run/gate.rs runs under catch_unwind; a caught panic poisons the screen model until a size change, confirmed send reads input-not-ready, passthrough continues. Origin of decision/vt100-feed-under-panic-catch; the readiness predicate moved behind the contract must keep the poisoned-model refusal.

@history_item n=13 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** — validate_paste_text returns NotDelivered, runs in viola send before any frame and first in the wrapper's send; the paste is one bracketed write through PasteHandle; send params checked (-32602 before paste validation); the feed queue bounded at FEED_CAPACITY. Origin of decision/paste-validation-on-both-sides and contract/channel-frames/send-params for src/run/send.rs.

@history_item n=14 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** — the typed text is taken once by viola_agent_claude::hook::typed_text after validation and is the only text send uses (classification, exact match, byte count, paste); standing rule that any other removal from sent text, or any removal from answer free text, needs its own ruling. typed_text since moved to viola-agent (n=1); the chunk must not add a removal.

@history_item n=15 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** (trailing CR and LF removed; an empty typed text refused) — empty-text refusal by the client before any frame and by the wrapper right after the typed text is taken and before the first wheel read. Origin of decision/empty-typed-text-refused and contract/send-refusal/empty-text; the send gating order must hold through the contract.

@history_item n=16 marker=2026-10-09-inner-cr-and-crlf-in-a-sent-text
**2026-10-09-inner-cr-and-crlf-in-a-sent-text** — typed text is every CR LF and lone CR as LF, trailing CR/LF removed, pinned by a 512-case property; a later change typing a character the received text did not hold is a new class needing its own ruling. Origin of decision/typed-text-line-ending-normalisation.

@history_item n=17 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — decision/delivery-confirmation-exact-match retired for decision/delivery-confirmation-trailing-tolerance (is_submitted_form: equal, or equal less the trailing ASCII space/TAB/CR/LF run); the typed-text row's "exact equality" why dropped. The delivery confirmation the chunk moves behind the contract (src/run/send/echo.rs).

@history_item n=18 marker=2026-11-16T06-05-33-wrap
**2026-11-16T06-05-33-wrap** — ratified the trailing-only confirmation tolerance (a leading trim waits for a live reading, not allowed now) and StopFailure's registration with no ledger row; the single api-error cause word superseded by the granular set. Trap: the moved confirmation must stay trailing-only.

@history_item n=19 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** (Threat Model Summary) — contract/wrapper-channel-methods/send: a listed local command sent before its transcript exists, or on an unverified CLI, answers ok with confirmed false (unconfirmable), never a confirmation. A post-condition of the local-command list and delivery confirmation this chunk routes through the contract.

@history_item n=20 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — decision/send-text-is-one-bracketed-paste and bridge-send-one-bracketed-paste gained the except: a paste unfinished within its compiled bound is cut, the bracket closed with no Enter, refused not-delivered paste-cut; contract/channel-refusal/paste-cut added (ratified). Part of src/run/send.rs's behaviour that must not change.

@history_item n=21 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — the human's terminal on viola run's stdin as an attack-surface vector, its trust boundary the stdin classifier's closed non-editing list widened once by seven measured reply shapes by exact grammar, none added unmeasured. Origin of decision/stdin-closed-non-editing-list, non-editing-list-measured-only and human-typing-takes-wheel, which send gating relies on.

@history_item n=22 marker=2026-09-29-fake-agent-drift-contract
**2026-09-29-fake-agent-drift-contract** — harness prefixes are exactly four compiled literals matched on the raw start with no trim, with the accepted side effect that the escaped cross-session form files harness. Origin of decision/harness-prefix-literals: Claude's prompt classification moving behind the adapter must keep these literals compiled in viola-agent-claude.

@history_item n=23 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — decision/harness-prefix-literals gained the except that the wrapper relabels a keyless human-filed prompt told as a CLI-scheduled wake origin harness; decision/stop-session-crons-count-only now says the scheduled_wakes count also feeds the wheel rule. Both cross the hook-parse / wheel boundary the chunk splits.

@history_item n=24 marker=2026-11-16-scheduled-wake-count
**2026-11-16-scheduled-wake-count** — added decision/stop-session-crons-count-only (session_crons carried as a length only, drift entry for a non-array, null on an API-error end) and scheduled_wakes null on API-error ends. A count-only hook crossing the adapter parse must preserve.

@history_item n=25 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — the closed hook event set went to ten (StopFailure); contract/channel-frames/hook-event-revalidation gained the closed turn-end cause check; decision/unverified-cli-gate gained the StopFailure no-ledger-row except; added decision/api-error-turn-end-text-dropped and api-error-classes-adapter-only. The adapter-only classification is the existing precedent for Claude-specific parsing kept inside the adapter crate.

@history_item n=26 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — the turn-end cause set became nine closed words; decision/api-error-classes-adapter-only now lets only that cause word cross out of the adapter, never the error word or text (ratified 2026-11-17). The seam's normalised event kinds must carry this exact boundary.

@history_item n=27 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — contract/channel-frames/hook-event-revalidation: the wrapper-written child-exited kind is no hook kind and a hook.event of it is refused. A normalised event kind the contract must not let the hook produce.

@history_item n=28 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** — decision/unverified-cli-gate's except settled as "StopFailure is registered with no capability ledger row and no verify probe", on one contained live reading (2.1.328, server_error), no longer provisional. The gate the dialog path consults.

@history_item n=29 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — decision/unverified-cli-gate, decision/dialog-answers-need-verify-stamp and contract/cli-exit-codes/12 now read "every relied ledger row counts: pass, or absent on the browser-tools-prompt row alone" (ratified 2026-11-22). The verified rule a non-null dialog answer through the contract must keep.

@history_item n=30 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (Anti-Patterns) — contract/cli-exit-codes/12 now covers answer or switch refused unverified-cli. The row in the picked set reads this wording.

@history_item n=31 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** (Input Validation) — added decision/input-box-readiness-from-literals: the input box reads up on a footer literal or a rule row above a prompt-char row, one predicate deciding for verify and viola run's pre-send gate. The chunk moves that predicate behind the contract while verify stays in the host half: the "one predicate" claim binds both callers.

@history_item n=32 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — the readiness predicate now refuses only while a standing modal is up, with the except defining a quote (not option-shaped, box rows below; a stand-alone quote line still refuses); decision/verify-reads-only-signatures and verify-pty-output-caught read "the literals, and the compiled shapes over them". Ratified 2026-11-22. The predicate's exact form the seam must keep.

@history_item n=33 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (Input Validation; Threat Model Summary) — decision/config-cannot-disable-controls gained "or lifts the unverified CLI gate"; verify-reads-only-signatures and verify-pty-output-caught gained the shape parenthetical (a modal label row's option shape; the box's rows below it); contract/wrapper-channel-methods/answer: a question first raised by PermissionRequest is answered allow with updatedInput carrying the tool input plus answers and annotations. The answer-body form src/run/dialog.rs builds through the contract.

@history_item n=34 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — the claude agents --json child of list, revive's preflight and verify Run B: direct spawn under the R8 strip, stdout take(MAX_FRAME + 1), killed at 5 s, parsed by viola_agent_claude::agents::parse into rows or the closed AgentsFailure (oversize · malformed); a failed read leaves the board and passes revive; agents-probe pairs hold no row text, id, cwd or path; an unwrapped name never a ViolaName or target, printed through escape_row. Origin of decision/claude-agents-read-fail-open, agents-probe-log-*, unwrapped-name-never-target: the neutral row type replacing Claude's row must keep every clause.

@history_item n=35 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (the mcp process spawns claude agents --json) — the MCP list tool reads agents through CLI list's board path, its agents-probe pair under the same no-content rule, a row name never a ViolaName or target. A second caller of the listing the chunk reroutes.

@history_item n=36 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Input Validation) — decision/claude-agents-resolved-from-path gained adopt's live-elsewhere check (revive's check shared with adopt, body unchanged). Another caller of the agents read the neutral listing must serve.

@history_item n=37 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — decision/claude-agents-resolved-from-path gained viola console (agents read on its own thread, PATH-resolved, MAX_FRAME-bounded); added decision/console-agents-child-outlives-quit (ratified 2026-11-30). The listing's newest caller and its accepted residual.

@history_item n=38 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — list rows escape every control character as \xHH (escape_row), every row field from viola's own state; CLI list then resolved no claude. Origin of decision/escape-terminal-controls for list rows taken from claude agents --json, which src/cmd/list.rs keeps.

@history_item n=39 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (child program resolution) — resolve_program has one refusal, AgentError::ProgramNotFound, in viola_agent_claude and the root wrapper; list and mcp resolve claude as a bare name on PATH. Origin of the current decision/claude-resolved-from-path wording the listing path relies on.

@history_item n=40 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (Refusal folded into AgentError; the census) — viola_agent_claude::Refusal folded into AgentError (trap: a bare Refusal token also matches RefusalReason and revive's private enum); tests/contract_error_bodies.rs enumerates every error writer (product_error_writers_are_each_named, thiserror_messages_interpolate_nothing) and the nine thiserror derives. Moving errors across the seam must keep the census and the derive count true.

@history_item n=41 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the error-enum exceptions and the thiserror census) — ServeError, StampsError, PinError, StampsReadError and Refused ratified as named exceptions to the error-enum convention; the derive census counts nine product derives outside crates/viola-e2e. Origin of decision/error-enum-convention-exceptions: a new contract error type joins the census.

@history_item n=42 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (the bounded-reader census) — tests/contract_bounded_readers.rs names each external boundary's bounded read and witness and fails on an unbounded product reader. Origin of decision/bounded-readers-census: hook stdin, agents and transcript reads relocated into the adapter must stay bounded in their statement or be named.

@history_item n=43 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (viola hook's event and dialog paths check the instance before obs init) — canonical then trusted (check_instance) in src/cmd/hook.rs before diagnostics level and obs init; a refused or absent instance exits 0 with no config, role file, stdin read, line, frame or SessionEnd append; capture arms ahead of the check. Origin of decision/hook-instance-check-first and contract/strict-modes-refusal/hook: the order must survive the reroute of hook.rs.

@history_item n=44 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (a failed server check) — hook fails open exit 0, no body, hook-decision server-verify-failed, the dialog path after hook-invoked{corr:null} with decision_emitted:false; a SessionEnd whose check fails goes through append_session_end. Origin of contract/server-verify-refusal/hook and hook-decision-detail/server-verify-failed.

@history_item n=45 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (a refused socket directory at a hook) — hook on a refused directory: exit 0, empty streams, no frame, one hook-decision socket-dir-refused at WARN (NotSent::SocketDir, Asked::SocketDir). Origin of contract/socket-dir-refusal/hook and hook-decision-detail/socket-dir-refused in the hook connect path.

@history_item n=46 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (Input Validation; Error Handling) — decision/hook-unknown-event-silent-exit (closed event set, nothing read or written on an unknown word), capture-arms-isolated, hook-instance-check-first and max-frame-shared-cap lost the statusline arm; hook-silent-exit-zero and hook-strict-modes-first now name one capture arm. The current wording of the hook rows this chunk must leave unchanged.

@history_item n=47 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** (Input Validation) — decision/capture-arms-isolated: on SessionStart the capture arm writes an owner-only file of its own env names, never a value. The capture arm stays in the host half beside the hook parse the chunk moves.

@history_item n=48 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** (Input Validation) — decision/hook-capture-arm gained the --names-only except (closed words only, never a payload byte). Same capture arm, a neighbour of the event dispatch moved behind the contract.
