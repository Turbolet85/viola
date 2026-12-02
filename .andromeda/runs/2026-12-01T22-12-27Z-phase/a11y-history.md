@history_item n=1 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the masters became rows (246), each verified against the code; every picked row this chunk rests on dates from this landing, so a parity reading of "before the seam" (`9cebcc926`) must compare against rows as they stood after it and the amendments below, not the prose plan.

@history_item n=2 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the a11y cases' CI home; the Linux-only platform line) — `decision/linux-only` and the matrix `[ubuntu-latest]`: the cli/tui cases run in the `test` job's single `coverage` suite gated by `gate --require coverage,doctest`; any census or parity test this chunk adds lands there, none skipped (`decision/ci-test-gate-no-skips`, `decision/a11y-cases-inside-coverage-suite`).

@history_item n=3 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the tui boundary on openpty alone) — the zero-viola-bytes case compares the outer-PTY stream byte for byte with an unwrapped fake-agent run and each of the three boundary clauses is its own nextest case on ubuntu-latest; this is the standing claude boundary reading the seam must leave green and unchanged (`decision/zero-viola-bytes-on-the-terminal`, `contract/tui-passthrough/*`).

@history_item n=4 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — the a11y cases became nextest cases inside `coverage`, no a11y artifact, stage or second driver; a gate breach (`suite-failed`, `suite-skipped`, `suite-missing`, `artifact-missing`) fails the build and `#[ignore]` is banned (`decision/a11y-gate-breach-fails-build`, `decision/a11y-fail-fast-gate`): a parity census must not be a separate a11y driver.

@history_item n=5 marker=2026-09-28-mutation-testing-to-the-epoch-boundary
**2026-09-28-mutation-testing-to-the-epoch-boundary** — the CLI output-discipline invariants are covered by the epoch-boundary mutation audit (`run --mutants`), not a per-chunk gate; this chunk is Epoch 1's last entry, though the scope bars any mutation run in this phase, so the audit's placement is a trap to name, not to run here.

@history_item n=6 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (cli checks on std::process::Command and literal pins; §8 lines pinned by literal; cli tooling) — the output-discipline checks are `std::process::Command` with literal pins (trycmd/assert_cmd retired) and every fixed CLI string is pinned by literal (`decision/fixed-cli-strings-pinned`, `decision/cli-a11y-by-literal-tests`, `decision/refusal-layout-literal-pins`): the "every claude test green" clause reads these pins unchanged; also a precedent of a version done-check whose live round read some rows and left others owed.

@history_item n=7 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the outer-PTY driver on portable-pty =0.9.0) — `decision/tui-boundary-driver-pin`: a11y inherits the workspace's exact `=0.9.0` pin and never re-pins it; a parity rig must use the same driver.

@history_item n=8 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — a keyed start's automatic `viola verify` window: `contract/tui-passthrough/human-keystrokes` and `viola-terminal-bytes` hold only once the child holds the terminal, and `decision/human-keystrokes-never-blocked` gained that window as its one exception; directly bears on a live drive on PATH's unstamped `claude` 2.1.333, whose start may run verify (lines L1–L5) before the child (ratified 2026-11-22T17-29-41Z-wrap).

@history_item n=9 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (own-bytes, zero-viola-bytes, wheel-ignores-terminal-events, portable-pty-outer-pty-driver excepts) — each boundary row names the keyed start's automatic-verify lines and verify's output as the exception before the child's bytes; a "reads as it did" comparison of a stamping start must allow exactly these and nothing else.

@history_item n=10 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (critical-path-dialog-answer; compiled-shapes-over-signatures; paste write in the time bounds) — the dialog-answer critical path names a question first raised by PermissionRequest, the screen parse's compiled shapes stand in their own row, and paste write joined the driver-only bounds; all claude behaviours the seam must keep.

@history_item n=11 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — the human-keystroke rows' bound became "the in-flight chunk and closing marker" (paste on one queued writer thread), the current form of `contract/tui-passthrough/human-keystrokes` and `decision/human-keystrokes-never-blocked` that a parity reading compares to.

@history_item n=12 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — `contract/viola-verify/step-line` gained `absent` (browser-tools-prompt row only, when no run met the prompt); a stamp or ledger-row parity check must read `pass|absent|fail`, absent not counting as red (ratified 2026-11-22T17-29-41Z-wrap).

@history_item n=13 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — `decision/wrapped-tui-reads-as-unwrapped` excepts the untrusted folder (wrapped opens on the session box, viola having written the trust record), `decision/run-diagnostics-off-terminal` gained the one `trust-record` diagnostics line, and the Claude config lock wait joined the time bounds; the live drive's "reads as it did" must expect these named differences.

@history_item n=14 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** — `decision/no-screen-content-parsing` widened to the input box's rule and prompt rows, the prompt row read only for its opening char (ratified 2026-11-27T19-07-11Z-wrap); the claude adapter's screen signatures the seam must carry unchanged.

@history_item n=15 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — the standing live rig became the test-only exception to the screen-parsing ban (closed words only, raw frames local and gitignored); the live rig's claude arms are in this chunk's scope and its live drive may read only through this exception.

@history_item n=16 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** — the rig's exception gained the box row's cell attributes after a turn end, as closed words, never text; bounds what a live drive's "green" may read.

@history_item n=17 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — the rig's exception extended to cell attributes after a send (a local command with no turn end); ratified 2026-11-22T17-29-41Z-wrap.

@history_item n=18 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — the rig's exception extended to box-row attributes before any send (the HB arm); ratified 2026-11-22T17-29-41Z-wrap.

@history_item n=19 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — the screen parse gained the compiled shapes over the literals (a modal label row's option shape, the box rows below); part of the claude readiness predicate the seam must leave unchanged.

@history_item n=20 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — the rig's exception gained the KR arm's reading after a resize of its own pty; the final form of `decision/no-screen-content-parsing`'s except that any rig rehearsed here must stay inside.

@history_item n=21 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — the closed non-editing list extended by exact grammar, and the first live takeover reading recorded as supplemental, never gating (`decision/live-readings-never-gate`, `decision/stdin-classifier-non-editing-list`); precedent that a live drive's reading is recorded beside, never as, the gate.

@history_item n=22 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — the takeover clause's second live reading on the product binary over a live `claude` 2.1.296 session (wheel record, `send` exit 10, `release`); a recorded pre-seam live reading this chunk's live-drive clause may compare to.

@history_item n=23 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** — the non-editing set became the closed list of focus/mouse reports and terminal replies (F-W2), every other byte editing, the wheel probed by an `answer` exit 13/10; the root of `contract/tui-passthrough/focus-mouse-resize-sequences` and `decision/non-editing-sequences`.

@history_item n=24 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — a key during the readiness gate's wait takes the wheel and the send is refused `human-typing`, held by `send_under_the_paste_hint_a_human_key_during_the_gate_wait_wins` sequenced on records, never a timer (`decision/human-key-takes-the-wheel`, `decision/boundary-tests-sequenced-on-records`).

@history_item n=25 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — a passed `viola revive` enters the TUI passthrough and writes no line of its own while the child holds the terminal; `revive` is among the in-scope surfaces whose boundary must read unchanged.

@history_item n=26 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — `decision/tui-terminal-belongs-to-child` gained its guard `tui_revive_start_adds_no_viola_bytes`; a named guard the parity census must find green.

@history_item n=27 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — revive `--json` documents every refusal of the start shared with `run` (a `claude` not found as `internal-error`), a `pump_child` error prints no document, exit 21 names its cause, and `tests/cross_exit_causes.rs` (fake-agent) is the exit-cause table; rows `contract/viola-revive-json/*`, `contract/revive-json-refusal/*`, `contract/tui-passthrough/pump-child-error` rest on it.

@history_item n=28 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (revive's start refusals without batch-script-child) — revive's `--json` exit-1 codes read ten, `batch-script-child` gone; the closed set the pre-seam reading holds.

@history_item n=29 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `revive` takes `--json` on both arms (refusal documents, `--list --json`), human pair byte-identical; root of `contract/revive-list/*` and `contract/revive-human-refusal/pair`.

@history_item n=30 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `adopt` enters the passthrough and shares run's start refusals (home strict-modes, socket-dir), logs as `process:"run"`, and its `claude agents` read fails open; `adopt` is an in-scope surface of the default adapter.

@history_item n=31 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — adopt's third own refusal `not-resumed`, and `decision/wheel-ignores-terminal-events` gained its second exception (the not-resumed pair written after the child ends); a named difference a live/boundary comparison must allow.

@history_item n=32 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — `contract/viola-up-output/instance-line` added, exit 21 for up's strict refusal, and the time-bound rows reworded to "Eight", with the window wait and other bounds in rows of their own (`decision/window-wait-bound`); `up` is in scope and its line must read unchanged.

@history_item n=33 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — socket-directory refusals (exit 1 at the start, exit 21's sixth cause, hook/MCP not-assertable) and the wrapper's drop of a refused peer (`contract/tui-passthrough/refused-peer`); rows the default adapter's start and frame verbs carry.

@history_item n=34 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — strict-modes refusals before any write for frame verbs, `run`, revive's start and `verify`, and the plugin's not-assertable fail-open hook; roots of `contract/start-refusal/home-strict-modes`, `contract/hook-call/strict-modes-failed`, `decision/strict-modes-refusal-before-any-write`.

@history_item n=35 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** — the frame verbs' server-verify refusal and the plugin's hook/MCP fail-open against an impostor wrapper (`contract/frame-verb-refusal/server-verify-failed`, `contract/hook-call/server-verify-failed`, `decision/no-assertions-for-plugin-and-ipc`); the hook seam this Epoch rebuilt must keep these.

@history_item n=36 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — the passthrough boundary after a contained vt100 feed panic (`tests/chaos_feed_panic.rs`): no viola literal on the outer terminal, the child's bytes reach it; `contract/tui-passthrough/vt100-feed-panic` and `after-feed-panic`.

@history_item n=37 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — `--json` failure documents clean (`cli_error_documents_hold_no_path_or_upstream_text`), the exit-2 exception, peer replies screened to code words, and the census of error writers in `tests/contract_error_bodies.rs`; precedent for a census test of the kind this chunk may add.

@history_item n=38 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — `switch` joins the frame-verb refusals and the `human-typing` refusal (exit 10, `decision/send-refused-while-human-typing`), with the reap wait in a row of its own; ratified 2026-11-27T19-07-11Z-wrap.

@history_item n=39 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — the MCP call deadline joined the driver-only time bounds and `contract/instance-unreachable-detail/call-deadline` (MCP alone, the CLI's exit-21 causes staying six); MCP is an in-scope surface.

@history_item n=40 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — `decision/start-verify-stop-grace-off-the-human`: the start's verify stop grace falls on viola's child, a row of its own because the time-bound lists are full; relevant to a stamping start on the live drive.

@history_item n=41 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — the dialog hold's provisional mark ended on a live round (the ceiling measured live, the dialog read on screen after expiry); a precedent live round on claude and a pre-seam reading `decision/dialog-hold-bounds-the-driver` rests on.

@history_item n=42 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — the configurable dialog hold (`dialog_hold_s` 60–3600, `dialog-expired` line), bounding the driver, never the human; roots of `contract/config-json/dialog-hold-s` and `contract/event-line/dialog-expired`.

@history_item n=43 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — the confirm windows (10 s, 40 s for `/compact` on a verified CLI) as driver-only bounds; a ledger-row-gated behaviour behind `contract/send-refusal/no-prompt-submitted`.

@history_item n=44 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — `list` and `revive` each make one `claude agents --json` read under a 5 s kill that fails open; the claude-specific read behind `decision/claude-agents-read-fails-open`.

@history_item n=45 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — colour spans beside their words, `NO_COLOR`/`TERM`/non-TTY reads, NAME truncation only on a narrow terminal, checked under the outer PTY; roots of `decision/sgr-beside-its-word`, `decision/no-sgr-off-terminal`, `decision/unwrapped-name-truncation`.

@history_item n=46 marker=2026-11-04-linux-and-macos-parity
**2026-11-04-linux-and-macos-parity** — a parity entry whose owed outer-PTY witness landed as a named case (`cross_list_rows_dim_a_stale_row_end_to_end_on_a_terminal`) with its reach stated; precedent for how a parity chunk records what each witness proves and where.

@history_item n=47 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — verify's interrupted pair (exit 1, no step line or summary); `contract/interrupted-verify/*` and `contract/viola-verify/interrupted-pair`, part of the verify surface whose stamps this chunk proves.

@history_item n=48 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — verify's untrusted-folder refusal joins the fixed-message form (`contract/cli-fixed-message/form`); a verify behaviour a live stamping run may meet.

@history_item n=49 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — `decision/static-linear-output`'s console exception reached its final form (resize, fleet change, selection, prompt); the console is not a default-adapter surface here, but the row's exception is what a census reads.

@history_item n=50 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — `contract/log-identity/process` gained `process:"console"`, and the fixed-message form and strict-modes rule gained console; the log identity tags this Epoch's diagnostics schema work rests on.

@history_item n=51 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — exit 11 retired (an older wrapper's `budget-paused` reads `unknown`, 14) and the budget pause left the time-bound rows; a pre-seam baseline in which no budget behaviour is to be proved.

@history_item n=52 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — the operator ratified every PROVISIONAL mark standing at `a80df0e5` (no-screen-content-parsing, viola up's line, switch's rows); the picked rows this chunk compares against carry no provisional mark from before the seam.
