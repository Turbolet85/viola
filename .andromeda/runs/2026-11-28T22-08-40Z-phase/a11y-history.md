@history_item n=1 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. A11y Scope Summary: 2 rows, amd-gb4zpgld) — `~ decision/static-linear-output` and `~ decision/cli-not-keyboard-interactive` gained the named exception «the terminal fleet console (`viola console`), its own surface», which redraws and reads raw-mode keys; the operator's «Именное исключение». This is where the console's own a11y surface starts, and the «no spinner» clause and SC 2.1.1 are measured against it: the console is outside the CLI's static, non-interactive rule only where that exception names it.

@history_item n=2 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (5. Keyboard Navigation: 1 row, amd-jrakrwd7) — `~ decision/cli-no-interactive-input` got the same console exception (raw-mode keys, a redraw on resize). This is the keyboard-area row the console's keyboard reach (SC 2.1.1) and «no trap» (SC 2.1.2) extend.

@history_item n=3 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (8. Cognitive Accessibility: 2 rows, amd-6lueixiq) — `~ contract/cli-fixed-message/form` now names «viola console's two refusals» as fixed `unable:` / `hint:` pairs, and `~ decision/strict-modes-refusal-before-any-write` adds console to its exit-1 list. A refusal shown in the console, and the console's exit, are measured against these.

@history_item n=4 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. A11y Scope Summary: 1 row, amd-dqq4etdo) — `contract/log-identity/process` gained `process:"console"` with no instance, on a PROVISIONAL delegate word. This tells the console's diagnostics apart from the run/TUI diagnostics row (`contract/tui-passthrough/run-diagnostics`).

@history_item n=5 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (1. A11y Scope Summary and 5. Keyboard Navigation, amd-pchaa2vn and amd-bvnsjedg) — the console exceptions of `decision/static-linear-output` and `decision/cli-no-interactive-input` were widened to a redraw when «the fleet it shows changes» (PROVISIONAL, delegate viola-overseer, «confirmed, all 17»). «No spinner» and SC 2.4.7 (does the selection survive a redraw) are read against these redraw triggers.

@history_item n=6 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (8. Cognitive Accessibility: 2 rows, amd-6tq6husi) — `~ decision/claude-agents-read-fails-open`: in the console a failed agents read hands an empty list, so STATUS reads `unknown` (PROVISIONAL, «a failed read must not keep showing a stale busy»). `~ decision/strict-modes-refusal-before-any-write` gained the except for the console's mid-run refusal: the terminal is restored first, then exit 1 with the home pair and one process-exit line (PROVISIONAL). These are a state carried by its word (SC 1.4.1) and a mode exit this chunk measures.

@history_item n=7 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (1. A11y Scope Summary: 1 row, amd-erzophjz) — the console exception of `~ decision/static-linear-output` now covers a redraw when «a key moves its selection or opens a prompt» (PROVISIONAL, delegate viola-overseer, on the F3/F6 answers). This is the last form of the redraw list «no spinner» is held to. Nothing in it names a redraw or an indicator while a child action runs, and adding one would be a fork.

@history_item n=8 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (5. Keyboard Navigation: 2 rows, amd-yu3xdkvy) — `+ decision/console-no-key-trap` (n or Escape leaves a confirm; Escape leaves the editing line and the answer prompt; Ctrl-C ends from every mode with the terminal restored; guard `console_ctrl_c_ends_from_every_mode`; PROVISIONAL, delegate overseer inputs#I7). `+ decision/console-editing-line-exception` (one line, Enter hands it on, Escape cancels; on F4 «Одна строка»). These are the rows SC 2.1.2 is measured against. The scope's claim that no master row states a «no key trap» rule must be squared with this PROVISIONAL row. Modes it does not name (a result shown, a refusal shown, the below-80×24 frame, `q`) are the gap.

@history_item n=9 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (6. Visual Design Verification: 1 row, amd-qpu24ve6) — `+ decision/console-selection-by-gutter-mark`: the selection is carried by a gutter mark on the selected row alone, never by colour (PROVISIONAL, delegate overseer inputs#I7). This is the row for SC 2.4.7 and SC 1.4.1. Whether the mark survives the 80-column cut and a redraw is what this chunk witnesses.

@history_item n=10 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** (version census 0.2.0) — the frontend stubs were retired. §5, §6 and §7 read N/A, and §5 names the terminal fleet console's (matrix#v2-14) keyboard reach as «Fleet a11y verification»'s, the route entry this chunk is. The P6 cli mirror's caption order is now the one the console reuses. This is the origin of this chunk's ownership of the console's a11y scope and of the N/A overviews in the rows file.

@history_item n=11 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — the board caption order NAME · LIVE · STATUS · WHEEL · DIALOG · CLI is pinned by the `CAPTION` literal, and each state is carried by its word, with no SGR then. This is the precedent for `contract/viola-list-caption/order`, `contract/viola-list-board/caption` and `decision/list-captions-fixed` (SC 3.2.4), which the console's labels must match.

@history_item n=12 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — this built the colour layer: bold NAME, amber only on DIALOG, dim stale rows, each state still carried by its word. The colour decision reads NO_COLOR / TERM / COLORTERM / the TTY, never under `--json` or a passthrough role. NAME is cut with `...` only on a narrow terminal, never inside an escape. The `--help` group labels were built, pinned by literal. These are the sources of `decision/sgr-beside-its-word`, `decision/colour-decision-inputs`, `decision/name-truncation` and `decision/unwrapped-name-truncation`, which the console's colourless frame, its 80-column cut and its key-line/help labels (SC 1.4.1, 2.4.7, 3.2.4) are read against.

@history_item n=13 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — this built the board's `-- UNWRAPPED - READ-ONLY --` separator, the `n/a` cells and the `idle` / `busy` STATUS words, printed with no SGR. The one `claude agents --json` read is bounded at 5 s and fails open. This is the precedent for the state words in `decision/state-carried-by-printed-word` and for the agents-read bound among the eight.

@history_item n=14 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (6. Visual Design Verification, amd-orqqwlgg) — `~ decision/state-carried-by-printed-word` dropped `budget-paused` from the printed state words (stale, DIALOG <kind>, expired, unverified-cli, idle, busy, n/a). That is the current closed word list for the console's SC 1.4.1 check. The same chunk retired exit 11 (amd-4e3yglqx): an older wrapper's budget-paused now reads `unknown`, exit 14.

@history_item n=15 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (amd-qkyodghu, amd-d7o3hjai, amd-2btj5ldw) — the board's wrapped rows are drawn as a tree with a plain-space NAME indent, with a `-- LINKS --` block below. `decision/cli-structural-landmark-equivalents` and `terminal-structural-equivalents` now list the LINKS separator and the indent. These are the structural carriers the console's frame and its NAME labels are compared against (SC 3.2.4, linear order).

@history_item n=16 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** (the `handoff:` help row built) — `viola --help` gained `handoff:  link, unlink`. The group rows are board · traffic · wheel · handoff · setup, held by `help_is_the_grouped_verb_table` and `help_lists_only_served_verbs`. This is the source of `contract/cli-help/usage-line`, the help labels the console's key line and prompts must not contradict (SC 3.2.4).

@history_item n=17 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (1. A11y Scope Summary, amd-hskjgrmk) — `+ contract/viola-up-output/instance-line`: `viola up` prints one plain-ASCII line per instance, no SGR, one write. Ratified at 2026-11-27T19-07-11Z-wrap (amd-vzgtqw4f). This is the fleet-start output this chunk reads against the TUI boundary.

@history_item n=18 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (8. Cognitive Accessibility, amd-aw7jxlya) — `~ contract/cli-exit-codes/21` now names `viola up` on the board's strict-modes refusal, exiting 21 with no line. This is a fleet-start refusal path whose terminal bytes this chunk reads.

@history_item n=19 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (8. Cognitive Accessibility: 3 rows, amd-2slcezqa) — the operator's F1 option 1 gave three new rows of their own: `+ decision/open-live-wait-bound` (30 s), `+ decision/window-wait-bound` (5 s) and `+ decision/hyprctl-read-deadline` (5 s). Each falls on viola's own start or verb, never on a key, and never moves the wheel. These are the bounds behind the long child actions the console runs (the 53.5 s bound the directive names). «No spinner» and «time bounds never on the human» are read against them. Ratified by amd-chrwe53y (2026-11-24-viola-focus).

@history_item n=20 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (amd-562ap5xd, amd-y6gxuewh) — `decision/time-bounds-never-on-human` and `decision/time-bounds-fall-on-the-driver` now lead «Eight time bounds», since three bounds left for rows of their own. The lead was ratified at 2026-11-24-viola-adopt (amd-k2c3cma2, amd-p2adyjzy, amd-y3t2lind…). The precedent: a later bound gets a row only where it is new on a new bearer, so any console bound this chunk finds follows that rule.

@history_item n=21 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (amd-x2vhdms7, ratified by amd-chrwe53y) — `decision/strict-modes-refusal-before-any-write` and `contract/cli-exit-codes/21` now name `viola focus`, which exits 21 before any compositor read. The console's focus action reaches this path. A 5 s compositor read on an existing bearer adds no new row.

@history_item n=22 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (amd-7g3eel46, amd-jz6fccbp) — `~ contract/cli-exit-codes/2` and the `--json` one-document exception gained `viola open`'s exit-2 refusal: one fixed stderr line, no document, echoing none of the refused words. This is the open-start refusal this chunk reads under «fleet starts keep the TUI boundary» and through the console's open action.

@history_item n=23 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (amd-v7ovniia, amd-rcmjjlon, amd-75puvsoa, amd-6zdhv76v) — `viola switch` joined the strict-modes and server-verify frame-verb refusals. `contract/cli-exit-codes/10` and `decision/send-refused-while-human-typing` now cover switch (`human-typing`, no child replaced). `+ contract/viola-switch-output/result-line` is plain ASCII, no SGR. Ratified at 2026-11-27T19-07-11Z-wrap. The console's switch action and the «human takes the wheel» critical path are measured against these.

@history_item n=24 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (8. Cognitive Accessibility, amd-y32tu2ob) — `+ decision/respawn-reap-bound`: a switch waits at most 10 s for the old child, then is refused not-delivered child-not-ended, exit 13. The bound falls on the wrapper. Ratified as standing at 2026-11-27T19-07-11Z-wrap (amd-yevijrhn). This is part of what a console switch may wait on with no spinner.

@history_item n=25 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (amd-tfsofqpx, amd-5iloyke2, amd-t56hv7r7, amd-brkf4xj5, amd-nq5jwfk7) — `~ contract/tui-passthrough/entry` is now entered by run, a passed revive and a passed adopt. The start refusals (home strict-modes, socket-dir), the fixed-message form, the start `--json` document, the unable-line exceptions and the agents-read fail-open all gained adopt. This is the latest widening of the TUI boundary's entry, the set of starts «fleet starts keep the TUI boundary» reads.

@history_item n=26 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** (amd-gnbjzc2t, amd-fyginvql, amd-qhoq63pb) — `~ decision/wheel-ignores-terminal-events` gained a second exception: after the child ends, a not-resumed adopt's refusal pair or document reaches the human's terminal. adopt's own refusals became three (not-resumed) in `contract/cli-refusal/unable-line`, the fixed-message form and the start `--json` document. Ratified at 2026-11-27T19-07-11Z-wrap. This is the precedent for a named exception to zero originated bytes.

@history_item n=27 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (amd-o2edema5, amd-okhtl4vb; ratified at 2026-11-22T17-29-41Z-wrap) — `contract/tui-passthrough/human-keystrokes` and `viola-terminal-bytes`, and `decision/human-keystrokes-never-blocked`, now hold only once the wrapped child holds the terminal. The one exception is a start's automatic verify window (lines L1–L5 and verify's output, a key waiting in the terminal's own buffer). The fleet starts' terminal bytes must be read against this exception.

@history_item n=28 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (amd-refwghjv, amd-mnayni5d, amd-dnp5wv3m) — `contract/tui-passthrough/own-bytes`, `decision/zero-viola-bytes-on-the-terminal`, `decision/wheel-ignores-terminal-events` and `decision/portable-pty-outer-pty-driver` gained the keyed-start automatic-verify exception («Привести к построенному»). These are the boundary rows, with their excepts, against which open / up / revive are read.

@history_item n=29 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** (amd-l6dqgcim, amd-ffaj6zcz) — the keystroke promise moved from «the current atomic paste» to queued in arrival order behind at most the in-flight chunk and closing marker, never dropped. This is the current wording of `contract/tui-passthrough/human-keystrokes` and `decision/human-keystrokes-never-blocked`.

@history_item n=30 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (8. Cognitive Accessibility, amd-qz4yruua, amd-vs6xk4ua) — `paste write` joined both time-bound lists, and the verify stop grace was set to stand in its own row. With 2026-11-22-epoch-4-cleanup's `+ decision/start-verify-stop-grace-off-the-human` (amd-uyv2jriq), this is the precedent that a full list gets a new row of its own.

@history_item n=31 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (amd-5s4as3gs, amd-sobg3z7r, amd-avf5o2uj) — `decision/run-diagnostics-off-terminal` now says the trust step reports one `trust-record` line in `diagnostics/`, never as a refusal, exit code or hint. Both time-bound lists gained the start's Claude config lock wait, which falls on viola's own start. A fleet start's start path writes these off the terminal.

@history_item n=32 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** (amd-rx3cmhmn, amd-4urjbp6k) — the MCP call deadline joined `decision/time-bounds-fall-on-the-driver` and `decision/time-bounds-never-on-human`. This explains one of the «Eight» members those picked rows hold.

@history_item n=33 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — a passed `viola revive` enters the TUI passthrough boundary and writes no line of its own while the child holds the terminal (`tests/chaos_revive.rs`). Its `--list` rows are static ASCII with no ESC, and its refusals take the fixed `unable:` / `hint:` pair. The keystroke and focus/mouse/resize clauses have no revive-specific case. This is the origin of revive's reading under «fleet starts keep the TUI boundary», and the gap it leaves.

@history_item n=34 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-muk7fxfb) — `revive --json` gives one exit-1 document for every refusal of the start it shares with run (pinned-hash-mismatch, squatted-name, internal-error for a `claude` not found). A `pump_child` error prints no document because the child has held the terminal. This is the source of `contract/viola-revive-json/start-refusal`, `pump-child-error` and `contract/tui-passthrough/pump-child-error`.

@history_item n=35 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-zxeranwa) — revive's `--json` exit-1 codes are ten, `batch-script-child` retired. This is the closed `contract/revive-json-refusal/*` set the picked rows list.

@history_item n=36 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-t4neqrve) — the TUI is hosted in openpty alone. F-W2's closed non-editing list passes through with no Windows arm. The feed-panic boundary reads no viola literal and the child's own bytes. The three boundary clauses are each a nextest case on ubuntu-latest. This is the current form of the boundary cases this chunk extends to fleet starts.

@history_item n=37 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-ra6p35f6) — the manual screen-reader pass is Orca alone: GNOME Terminal for the cli, foot on Hyprland for the tui. It is founder-owned and gates nothing. This is the source of `decision/manual-orca-pass` and `decision/manual-a11y-pass-gates-nothing`, which bear on which clauses this chunk can claim and which need a live reading at the operator's host.

@history_item n=38 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-ob6ilhui) — the cli/tui a11y cases run in the `test` job's single `coverage` suite on `[ubuntu-latest]`, under `gate --require coverage,doctest`, with the runner `scripts/agent-run.sh run`. This is where the console witnesses this chunk adds will run.

@history_item n=39 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (amd-xfp5zvcf, amd-dhjwvlu4, amd-7iu65p4v) — the cli checks are `std::process::Command` with literal pins (trycmd/assert_cmd retired). Every fixed CLI string is pinned by literal, so a copy change fails CI. This is the source of `decision/cli-output-discipline-assertion-tools`, `decision/cli-a11y-by-literal-tests` and `decision/fixed-cli-strings-pinned*`, the method for the console's label checks (SC 3.2.4).

@history_item n=40 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (amd-wojncy7h) — the tui boundary driver is portable-pty `=0.9.0`, inherited as-is and never re-pinned. This is the source of `decision/tui-boundary-driver-pin` and `decision/portable-pty-outer-pty-driver`, the driver the console tests run under.

@history_item n=41 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** — the non-editing set became a closed list: focus reports, mouse reports and terminal replies, with every other byte editing. Case (3) is step-wise, and the wheel is probed by an answer to no dialog. This is the origin of `decision/non-editing-sequences`, `decision/stdin-classifier-non-editing-list` and `contract/tui-passthrough/focus-mouse-resize-sequences`.

@history_item n=42 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — the closed list was widened by seven exact CSI reply grammars (a near neighbour still types). It records the first live takeover reading as supplemental and never gating. This is the precedent for `decision/live-readings-never-gate`, which bears on the GATED live clauses this chunk may claim.

@history_item n=43 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — the takeover clause's second live reading: the founder's own key wrote `wheel{human}`, the next send exited 10, and `viola release` returned the wheel. This is the precedent for a live reading on his host as supplement, behind `decision/critical-path-human-takes-wheel`.

@history_item n=44 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — a human key during the readiness-gate wait wins: the send is refused `human-typing`, guarded by `send_under_the_paste_hint_a_human_key_during_the_gate_wait_wins`, and the 8.5 s gate falls on the driver. This is the source of `decision/human-key-takes-the-wheel` and `contract/send-refusal/input-not-ready`, which a console send reaches.

@history_item n=45 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — the dialog hold is configurable (60–3600 s, default 60) and bounds the driver. Any human key hands a held dialog back at once. Made standing at 2026-11-15-live-round-on-the-trimmed-product (amd-wekentmn). This is the source of `decision/dialog-hold-bounds-the-driver`, which the console's answer prompt (permission / plan) runs under.

@history_item n=46 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (amd-6ykawwgx) — `~ decision/critical-path-dialog-answer` now includes a question first raised by PermissionRequest. This is the critical path the console's answer action must keep accessible.

@history_item n=47 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-xzhtjnkz, amd-6kt7moqw, amd-5uz5ioef) — `unknown`'s detail is a code word or nothing, so it prints no hint. `--json` is one document except the exit-2 paths. Each `--json` failure is one document, empty stderr, no ESC. These are the sources of `contract/cli-refusal/unknown-refusal`, `decision/unknown-refusal-has-no-hint`, `decision/refusal-ends-with-hint`'s except and `contract/cli-json-failure/document`, against which a refusal shown in the console is read.

@history_item n=48 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-ruw2kqsf, amd-dh4gr6sw, amd-iuxrncci) — exit 21's `--json` names its cause in `detail`. A stale instance reads `instance-dead` for a frame verb and `stale-heartbeat` / `already-live` for a start against a holder. A name with no endpoint reads the instance directory (`instance-dead` vs `unwrapped-name`; the symlink clause removed at 2026-11-13-rows-proposal-rule-work). These are the sources of the picked instance-unreachable-detail and start-holder-refusal rows that console actions surface.

@history_item n=49 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (amd-hv7cbqdf, amd-wjuy56h4, amd-uksyocnq) — a refused socket directory gives exit 1 at the start (run, revive; `socket-dir-refused` in revive `--json`) and exit 21 at the eight frame verbs, before any frame. It is plain ASCII, with no path, pid or uid. A refused peer is dropped before any frame, writing nothing to the outer terminal. These are the sources of `contract/start-refusal/socket-dir`, `contract/frame-verb-refusal/socket-dir-refused`, `contract/revive-json-refusal/socket-dir-refused` and `decision/socket-dir-refusal-before-any-frame`.

@history_item n=50 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — this landed the strict-modes refusals of the frame verbs (exit 21, instance pair, no line) and of run / revive start / verify (exit 1, home pair, before any log), with pinned `INSTANCE_PAIR` / `HOME_PAIR` literals. This is the origin of `contract/frame-verb-refusal/strict-modes-failed`, `contract/start-refusal/home-strict-modes` and `decision/strict-modes-refusal-before-any-write`, whose console except this chunk measures.

@history_item n=51 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** — the frame verbs refuse an endpoint that is not the recorded wrapper, before any frame (exit 21, the server-verify `hint:` last), with the hint pinned by literal. Widened to eight verbs at 2026-10-26-explicit-session-links. This is the origin of `contract/frame-verb-refusal/server-verify-failed`.

@history_item n=52 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (amd-qihirloo) — the TUI boundary holds after a contained vt100 feed panic: send is refused input-not-ready while a typed key still reaches the child, and no viola literal reaches the outer terminal (`tests/chaos_feed_panic.rs`). This is the source of `contract/tui-passthrough/vt100-feed-panic` and `after-feed-panic`.

@history_item n=53 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — an interrupted verify prints one fixed `unable:` / `hint:` pair and exits 1. This is one of the named exceptions in `contract/cli-refusal/unable-line`.

@history_item n=54 marker=2026-10-16T14-58-10-wrap
**2026-10-16T14-58-10-wrap** — the web scope left. The tier `Standard (1)` stands, with its justification now resting on the terminal surfaces alone, and is the founder's to re-decide. The terminal surfaces stand. This is the ground for `decision/a11y-tier-standard`, `decision/no-wcag-conformance-claim` and `decision/no-terminal-conformance-claim`, which bound what this chunk can claim from SC 2.1.1 / 2.1.2 / 1.4.1 / 2.4.7 / 3.2.4.

@history_item n=55 marker=2026-11-01-t02-46-44-wrap
**2026-11-01-t02-46-44-wrap** — the founder's own answer kept the a11y tier `Standard (1)`. This is the standing tier under which this chunk's claim is made, with no WCAG conformance claim for the terminal.
