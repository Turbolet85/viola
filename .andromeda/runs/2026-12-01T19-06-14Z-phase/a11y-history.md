@history_item n=1 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the plugin against an impostor wrapper) — added the first entity for the not-assertable plugin. A hook event or dialog call that meets a server other than the recorded wrapper sends no frame and fails open: exit 0, empty stdout and stderr, under 1.0 s. This is the source of `contract/hook-call/server-verify-failed` and of the "no human-facing byte" reasoning behind `decision/no-assertions-for-plugin-and-ipc`. The carry's 500 ms TOTAL frame-write bound sits inside this 1.0 s fail-open budget, and the hook still writes no human-facing byte, so this chunk must keep both.

@history_item n=2 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the plugin against a strict-modes-refused instance) — added the not-assertable entity behind `contract/hook-call/strict-modes-failed`. A refused hook returns exit 0 at once with empty streams, under 1.0 s, with no `config.json` read, no stdin read, no frame, no line and no SessionEnd append. A `VIOLA_DIR` naming no instance directory writes nothing. Any rework of the hook's connect/write path for the total send bound has to leave this early-return order intact.

@history_item n=3 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (hook and MCP on a refused socket directory; the socket-directory witnesses) — added `contract/hook-call/socket-dir-refused`: no frame, fail open, exit 0, empty streams, and one record, a `hook-decision` at WARN with `detail` `socket-dir-refused`, kept not-assertable because no human-facing byte is written. This is the precedent the carry's `send-deadline` `hook-decision` detail follows: the cut write is a diagnostics record, never terminal output. The same entry added the socket-dir hint pins (`send_hint_is_the_design_string`, `no_two_codes_share_a_hint`).

@history_item n=4 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (the exit-cause table; MCP's `isError` body names its cause) — made `tests/cross_exit_causes.rs`, a `fake-agent` E2E binary, the exit-cause table, with `no_two_codes_share_a_hint` and its control. It also gave the not-assertable plugin entities a `detail` cause while they still write no human-facing byte. This is the existing fake-agent test stand-in that the chunk's "fake stand-in program on a test PATH" sits beside or extends; the literal-pinned hints and exit rows must stay green through it.

@history_item n=5 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the tui boundary on openpty alone; the a11y cases' CI home) — the zero-viola-bytes case now compares the outer-PTY stream byte for byte with an unwrapped fake-agent run. Every cli/tui a11y case runs in the `coverage` suite on `ubuntu-latest`, through `scripts/agent-run.sh run` alone. A fake stand-in on a test PATH must keep the fake-agent baseline that this oracle reads. `scripts/agent-run.sh` stays the one runner. The same entry made the socket-dir and server-identity witnesses ungated on Linux.

@history_item n=6 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — moved the cli/tui output-discipline cases into the `coverage` suite as nextest cases. §11 bans a new `suite` value, or a separate a11y driver, outside `scripts/agent-run.* run`. The chunk touches `scripts/agent-run.sh` and `crates/viola-e2e` (`viola-harness`), so a harness boot per adapter must not become a second a11y driver or a new suite.

@history_item n=7 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (cli checks on `std::process::Command` and literal pins; portable-pty `=0.9.0`; dialog hold bounds owner) — renamed the cli tooling from trycmd/assert_cmd to `std::process::Command` with literal pins. This is the root of `decision/cli-a11y-by-literal-tests`, `decision/refusal-layout-literal-pins`, `decision/fixed-cli-strings-pinned(-by-literal)` and `decision/no-sgr-without-tty`'s guard. The outer-PTY driver is portable-pty `=0.9.0`, inherited and never re-pinned by a11y. Any new fixed string the harness or hook adds (for example a `send-deadline` word) takes a literal pin the same way.

@history_item n=8 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — set the witnesses behind `decision/json-failure-documents-are-clean` (`cli_error_documents_hold_no_path_or_upstream_text`) and the `--json` one-document rule with its exit-2 exception. It made `unknown`'s detail a code word or nothing (`contract/cli-refusal/unknown-refusal`). It added the error-writer census (`error_bodies_each_name_a_writer_and_a_witness_that_stand`, `product_error_writers_are_each_named`, `thiserror_messages_interpolate_nothing`). A new error writer or `thiserror` variant for the send deadline, or for a harness boot/status failure, must be named in the census and interpolate nothing.

@history_item n=9 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — widened the exit-2 exception of `decision/json-one-document-no-hint` and `contract/cli-refusal/json` to `viola open`. This is the precedent: every new no-document stderr path is named in that closed exception list.

@history_item n=10 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (unable-line; the «Eight» leads ratified) — added adopt's own refusals to `contract/cli-refusal/unable-line`. Its later entries ratified the «Eight time bounds» lead of `decision/time-bounds-never-on-human` and `decision/time-bounds-fall-on-the-driver` and set both rows standing. Both list rows are closed at eight; a new bound cannot just be appended.

@history_item n=11 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — moved `contract/cli-refusal/unable-line`'s count of adopt's own refusals from two to three (`not-resumed`). It also added a second named exception to `decision/wheel-ignores-terminal-events` (zero originated bytes). This is the current wording of a picked row, which any new one-line refusal form would extend.

@history_item n=12 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (fork F1) — the operator's F1 option 1 gave three bounds their own rows (`decision/open-live-wait-bound`, `decision/window-wait-bound`, `decision/hyprctl-read-deadline`). It rewrote the two time-bound list rows to «Eight time bounds». Precedent: the carry's 500 ms total hook frame-write bound, if planned as a time bound, lands as a row of its own. It must fall on the hook/driver, never the human, and must not be added to the closed eight.

@history_item n=13 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (the operator's answers to F-A and F1 ratified) — stated the standing rule that a later bound gets a row of its own only where it is new on a new bearer. A bound already named by an existing row adds nothing. Check this before giving the hook's total send bound, or a harness boot readiness wait, its own a11y row.

@history_item n=14 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — added `decision/start-verify-stop-grace-off-the-human` as a row of its own, because the two time-bound lists were full at their bound. Same precedent as F1, for any new bound this chunk adds.

@history_item n=15 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — added `decision/respawn-reap-bound` (10 s) as its own row beside the other bounded waits, ratified on 2026-11-27. It also widened `send-refused-while-human-typing` and exit 10 to `switch`. This is another per-bound row precedent.

@history_item n=16 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — added the MCP call deadline to both time-bound lists (`decision/time-bounds-fall-on-the-driver`, `decision/time-bounds-never-on-human`) and `contract/instance-unreachable-detail/call-deadline`. This is the closest precedent for a deadline on a plugin/IPC call that ends the driver's call, never a human key.

@history_item n=17 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — added paste write to both time-bound lists. It widened `decision/critical-path-dialog-answer` to a question first raised by PermissionRequest, and added `decision/compiled-shapes-over-signatures`. It also named the keyed start's automatic-verify output as the exception to zero viola bytes. These are the current wordings of picked rows that the chunk rests on.

@history_item n=18 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — rewrote `decision/human-keystrokes-never-blocked`'s bound to the in-flight chunk and closing marker. This is the row the hook/harness work must not weaken.

@history_item n=19 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — gave `decision/human-keystrokes-never-blocked` its one exception, the start's automatic verify window before any child, where a key waits in the terminal buffer. It also tied the zero-bytes promise to the child's start. This is the `viola verify` stamp path. The chunk's "unstamped sessions" (an adapter taking no verify stamp) must say whether that window, and the unverified-cli refusal on the critical path, apply.

@history_item n=20 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — added the start's Claude config lock wait to both time-bound lists, falling on viola's own start. The trust step reports only in a `trust-record` diagnostics line, never as a refusal, exit code or hint. This is precedent for a per-adapter start step reporting off the terminal.

@history_item n=21 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — dropped the 5 s status-line deadline (a `viola hook` arm's bound) from both time-bound lists and removed `contract/viola-hook-statusline/exit`. This is history for which hook-side bounds the lists hold. Today the hook's frame send bound is not among them.

@history_item n=22 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — removed the budget pause from `decision/time-bounds-fall-on-the-driver` and `decision/time-bounds-never-on-human` and retired exit 11. This is part of the lineage of those picked rows' closed lists.

@history_item n=23 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — set the dialog hold (60–3600 s) under the `hooks.json` dialog timeout of 3615 s and the hook's bound of 3605 s. Any human key still hands a held dialog back at once. This is the basis of `decision/dialog-hold-bounds-the-driver`. The carry's 500 ms total bound covers the hook's frame write and must not cut into the dialog path's hold.

@history_item n=24 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — set `decision/dialog-hold-bounds-the-driver` standing, on a live reading of the dialog rendering for the human after expiry.

@history_item n=25 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** — widened `decision/no-screen-content-parsing` to the readiness signatures (footer literals, the input box's rule and prompt rows; the prompt row by its opening char only), ratified 2026-11-27. The chunk's readiness per adapter kind must stay inside the compiled signatures, or name a new boundary widening.

@history_item n=26 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — added the compiled shapes over the literals to `decision/no-screen-content-parsing`. This is the origin of `decision/compiled-shapes-over-signatures`, which bounds what per-adapter readiness may parse.

@history_item n=27 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — gave `decision/no-screen-content-parsing` its test-only rig exception (closed words, never text). A harness readiness reading per adapter is test-only, so it either fits this exception or must widen it by name.

@history_item n=28 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** — extended the rig exception of `decision/no-screen-content-parsing` to box-row cell attributes after a turn end, as closed words, never text.

@history_item n=29 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — extended the rig exception of `decision/no-screen-content-parsing` to box-row attributes after a send.

@history_item n=30 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — extended the rig exception of `decision/no-screen-content-parsing` to box-row attributes before any send.

@history_item n=31 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — brought the rig exception of `decision/no-screen-content-parsing` to its current form (after a KR resize). That is the wording a per-adapter harness reading would extend.

@history_item n=32 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — added verify's interrupted `unable:`/`hint:` pair (exit 1), now part of `contract/cli-refusal/unable-line`. This is relevant where unstamped sessions change what `viola verify` does for a non-claude adapter.

@history_item n=33 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — turned the master into rows (decision/contract/absence). From here on every amendment names the rows it changes (`+`/`~`/`−` handle). Any a11y-plan amendment this chunk owes is written against the picked rows' handles.
