@history_item n=1 marker=2026-09-24-supply-chain-and-workflow-gates
**2026-09-24-supply-chain-and-workflow-gates** — made `ci.yml` "the one push/PR workflow" when `nightly.yml` (weekly `cargo deny check advisories`) landed; the nightly carries no a11y step. Bears on decision/a11y-ci-github-actions: the seam's new crate goes under `cargo deny`, and any deny/workflow edit must keep the a11y cases in the push/PR `ci.yml` only.

@history_item n=2 marker=2026-09-24-quality-gates
**2026-09-24-quality-gates** — moved the CLI output-discipline evidence into the CI `test` job's single instrumented `coverage` suite gated by `gate --require coverage,doctest`. Origin of decision/cli-invariants-pass-in-ci and decision/gate-requires-coverage-doctest: the seam refactor's proof (whole suite green, no expectation edited) is read there.

@history_item n=3 marker=2026-09-28-mutation-testing-to-the-epoch-boundary
**2026-09-28-mutation-testing-to-the-epoch-boundary** — P4/P6 invariants held in crate tests are covered by the epoch-boundary `run --mutants` audit, not a per-chunk gate (decision/mutation-audit-covers-crate-invariants). Matches the scope's "no mutation run": moving output-discipline tests into a new adapter crate keeps them under that audit, not a chunk gate.

@history_item n=4 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** — defined the closed non-editing set (focus, mouse, resize, terminal replies) and the step-wise focus/mouse/resize case probed by an `answer` exit code. Background of decision/wheel-ignores-terminal-events: the classifier and case must read unchanged when the TUI host moves behind the adapter.

@history_item n=5 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — the readiness gate's bound falls on the driver (`input-not-ready`, `human-typing`), and the outer-PTY case is sequenced on the wrapper's `channel-request` line and `wheel` record, never a timer. Precedent for decision/boundary-tests-sequenced-on-records and contract/send-refusal/input-not-ready; readiness mode is one of the seam's contract methods.

@history_item n=6 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — widened the terminal-reply list by exact grammar and recorded the first live takeover reading as supplemental, never gating. Source of decision/live-readings-never-gate; this chunk holds no live round, so no live reading is owed.

@history_item n=7 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — a passed `viola revive` enters the same TUI passthrough boundary as `run` and writes no line of its own while the child holds the terminal (`tests/chaos_revive.rs`); revive's refusals took the fixed `unable:`/`hint:` form. Revive is one of the seam's five callers: its resume arguments move behind the contract with these boundary clauses intact (decision/single-vendor-content-boundary, contract/tui-passthrough/own-bytes).

@history_item n=8 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — verify's interrupted pair (`unable: verify was stopped before it finished` / `hint: run viola verify again to stamp this CLI`, exit 1), pinned in `tests/cli_verify.rs`. Backs contract/interrupted-verify/* and contract/viola-verify/interrupted-pair; the verify ledger stays Claude-only behind the adapter and these literals must not move.

@history_item n=9 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — cli/tui a11y cases run as nextest cases inside the `coverage` suite; failure is a `gate --require coverage,doctest` breach (`suite-failed`, `suite-skipped`, `suite-missing`, `artifact-missing`); `#[ignore]` banned; no separate a11y driver or `suite` value. Origin of decision/a11y-gate-breach-fails-build, decision/zero-flakiness, decision/ci-test-gate-no-skips: any test moved into a new crate must stay in that suite, never skipped.

@history_item n=10 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — built the `-- UNWRAPPED - READ-ONLY --` separator and rows from one `claude agents --json` read (direct spawn, `take(MAX_FRAME + 1)`, 5 s kill), failing open. A Claude-specific read behind contract/viola-list-board/unwrapped-separator and decision/claude-agents-read-fails-open: if it moves behind the adapter, the fail-open and escape behaviour must read as before.

@history_item n=11 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — gave `revive` `--json` on both arms: each exit-1 refusal one `{"v":1,"error":"<code>","detail":null}` document, stderr empty (`revive_json_*`, `tests/cli_revive.rs`). Precedent for contract/revive-json-refusal/document; revive's start through the seam keeps these documents byte-identical.

@history_item n=12 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — the MCP `wait` tool clamps to `WAIT_CAP` 50 000 ms (`viola_mcp::wait_timeout`), a driver-only bound. One of the eight bounds in decision/time-bounds-fall-on-the-driver; `viola-mcp` is re-wired off `viola-agent-claude` in this chunk and the bound must stay.

@history_item n=13 marker=2026-10-17-optional-plugin-install
**2026-10-17-optional-plugin-install** — built `viola plugin install`: four plain-ASCII planning-form lines in one write, the `ok` and exit-21 refusal documents, `viola plugin` alone exit 2, pinned by `plugin_install_prints_the_two_commands`, `write_plugin_installed_is_the_planning_form_in_one_write`, `plugin_install_refuses_a_widened_home`. Origin of contract/plugin-install/* and contract/cli-usage-error/exit-2; the optional plugin is a seam method, its literals unchanged.

@history_item n=14 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — made the dialog hold configurable (`dialog_hold_s` 60–3600, `hooks.json` timeout 3615 s, hook bound 3605 s), a `dialog-expired` line at its end, any human key handing the dialog back. Origin of decision/dialog-hold-bounds-the-driver and contract/event-line/dialog-expired; the hook shapes and hook parsing the seam carries must keep this hold.

@history_item n=15 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the plugin against an impostor wrapper) — added the not-assertable plugin entity: hook event/dialog calls fail open (exit 0, empty streams, under 1.0 s) and MCP frame tools return `isError` with no frame (`src/cmd/hook.rs` `connect`/`NotSent`, `crates/viola-mcp/src/tools.rs` `server_verified`, `tests/hook_fail_open.rs`, `crates/viola-mcp/tests/handlers.rs`). Origin of contract/hook-call/server-verify-failed under decision/no-assertions-for-plugin-and-ipc: the hook/MCP files the seam reshapes carry these fail-open paths.

@history_item n=16 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the plugin against a strict-modes-refused instance; run/revive/verify strict-modes entity) — a refused hook call returns exit 0 at once with no `config.json` read, no stdin read, no frame, no line, no SessionEnd append; `run`, revive's start and `verify` refuse a widened home before any log (`checked_exe`, `refuse_tree`, `refuse_home`). Origin of contract/hook-call/strict-modes-failed and decision/strict-modes-refusal-before-any-write: the ordering (check first, before hook parsing) must survive the seam.

@history_item n=17 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — added the boundary after a contained vt100 feed panic (`tests/chaos_feed_panic.rs`): `send` refused `input-not-ready` exit 13, a human key still reaches the child, no viola literal on the outer terminal. Origin of contract/tui-passthrough/vt100-feed-panic and after-feed-panic; the vt100 feed reading the Claude screen stays behind the adapter with this case green.

@history_item n=18 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — the error-writer census in `tests/contract_error_bodies.rs` (`error_bodies_each_name_a_writer_and_a_witness_that_stand`, `product_error_writers_are_each_named`, `thiserror_messages_interpolate_nothing`) and the exit-2 no-document exception. A new adapter crate's error types and writers fall under this census: each must be named and no `thiserror` message may interpolate (decision/error-bodies-have-writer-and-witness, decision/thiserror-messages-interpolate-nothing).

@history_item n=19 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — `revive --json` documents every refusal of the start it shares with `run`, a `claude` not found reading as `internal-error`; a `pump_child` error prints no document; MCP `isError` names its cause; `tests/cross_exit_causes.rs` is a `fake-agent` E2E binary. Origin of contract/viola-revive-json/start-refusal, pump-child-error, revive-json-refusal/internal-error and start-holder-refusal/*; the "default program" seam method must keep the not-found → `internal-error` reading, and the `fake-agent` feature this chunk keeps carries the exit-cause table.

@history_item n=20 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (hook and MCP on a refused socket directory; the wrapper's drop of a refused peer; the start's `socket-dir-refused`) — hook calls fail open with one `hook-decision` WARN record `socket-dir-refused`; MCP frame tools `isError`; a refused peer is dropped before its worker thread; run/revive start exit 1. Origin of contract/hook-call/socket-dir-refused, contract/tui-passthrough/refused-peer and decision/socket-dir-refusal-before-any-frame.

@history_item n=21 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — the TUI hosted in openpty alone; the zero-viola-bytes case compares byte for byte with an unwrapped fake-agent run; every a11y case runs on the one `ubuntu-latest` leg in `coverage`; `scripts/agent-run.sh run` the runner; revive codes lost `batch-script-child`. Sets the platform every picked boundary row is checked on, and shows the fake-agent comparison the seam must not disturb.

@history_item n=22 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (std::process::Command and literal pins; portable-pty =0.9.0) — the cli checks are `std::process::Command` with literal pins, every fixed CLI string pinned by literal; the outer-PTY driver is the workspace's portable-pty `=0.9.0`, inherited and never re-pinned by a11y. Origin of decision/cli-a11y-by-literal-tests, decision/fixed-cli-strings-pinned(-by-literal), decision/portable-pty-outer-pty-driver: a new crate must not re-pin portable-pty, and no pinned literal may move.

@history_item n=23 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** — widened decision/no-screen-content-parsing to the input box's rule and prompt rows, the prompt row read only for its opening char. Readiness mode is a seam method: the Claude adapter's screen signatures must stay inside this bound.

@history_item n=24 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — the screen-parsing rule gained "the compiled shapes over them" (a modal label row's option shape, the box rows below it). With 2026-11-22T17-29-41Z-wrap's decision/compiled-shapes-over-signatures, this bounds what the Claude adapter's readiness parse may read.

@history_item n=25 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — the latest of the test-only rig exceptions to decision/no-screen-content-parsing (after 2026-11-17-standing-live-rig, 2026-11-19-a-live-stopfailure-payload, 2026-11-19-context-as-a-local-command, 2026-11-19-a-fired-scheduled-wake-keeps-the-wheel): closed words only, never text. Any rig code moved behind the adapter keeps to this exception.

@history_item n=26 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — retired the `viola hook statusline` arm, its 5 s deadline and the start's `--settings` override; the word is now an unknown hook event. A precedent for the launch arguments and hook-to-kind map the seam carries: no statusline arg or arm comes back through the adapter.

@history_item n=27 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — the start writes the Claude CLI's trust record before the spawn (decision/wrapped-tui-reads-as-unwrapped except), reports it in one `trust-record` diagnostics line never on the terminal (decision/run-diagnostics-off-terminal), and the Claude config lock wait joined both time-bound rows. A Claude-specific start step the seam must place behind the Claude adapter with these three rows unchanged.

@history_item n=28 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — verify's step line prints pass|absent|fail, absent only on the browser-tools-prompt row (contract/viola-verify/step-line). The verify ledger stays Claude-only behind the adapter; its rows and stamps must read as before.

@history_item n=29 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — a keyed start runs verify before the child exists: its lines L1–L5 and verify's output precede the child's bytes, and keys wait in the terminal's buffer (contract/tui-passthrough/viola-terminal-bytes, decision/human-keystrokes-never-blocked except). The version gate the scope keeps Claude-only is this start step.

@history_item n=30 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — added the MCP call deadline to the time-bound rows and `call-deadline` as an `instance-unreachable` detail. `viola-mcp`'s calls, re-wired through the seam, keep this bound on the driver.

@history_item n=31 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — the paste became chunks on one queued writer thread; keys wait behind at most the in-flight chunk and closing marker (decision/human-keystrokes-never-blocked rule). The input path the adapter fronts must keep this bound.

@history_item n=32 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — named the keyed-start exception on contract/tui-passthrough/own-bytes, decision/zero-viola-bytes-on-the-terminal, decision/wheel-ignores-terminal-events and decision/portable-pty-outer-pty-driver; added paste write to the time bounds; widened decision/critical-path-dialog-answer to a question first raised by PermissionRequest; added decision/compiled-shapes-over-signatures. The PermissionRequest clause is hook parsing the seam carries.

@history_item n=33 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — added decision/start-verify-stop-grace-off-the-human, a row of its own because the two time-bound lists were full. Precedent: a new bound lands as its own row, not in the "Eight" lists.

@history_item n=34 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — `viola open`'s exit-2 refusal of a word after `--` other than `claude` alone joined contract/cli-exit-codes/2 and contract/cli-refusal/json. A Claude-named program check: if it moves behind the adapter's default program, its fixed line and no-document form stay.

@history_item n=35 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — added contract/viola-up-output/instance-line, `viola up` on exit 21, and set the "Eight time bounds" lead on both lists (ratified at 2026-11-24-viola-adopt). `up` is one of the seam's callers; its line must read as before.

@history_item n=36 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — adopt shares run's start: added to the passthrough entry, start strict-modes/socket-dir refusals, `process:"run"` log identity, the internal-error silent roles, the agents-read fail-open and the start JSON refusal document. Adopt rides run's start, so the seam's start changes reach it and these rows.

@history_item n=37 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — adopt's third own refusal `not-resumed` (fixed pair, JSON document) and the second exception on decision/wheel-ignores-terminal-events: its end written after the child released the terminal. Resume arguments are a seam method; this exception and refusal must keep their form.

@history_item n=38 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — `viola switch` respawns the child (launch arguments), refused `human-typing` exit 10 with no child replaced, its reap wait bounded at 10 s (decision/respawn-reap-bound). A respawn path that builds launch args, which the seam routes through the adapter.

@history_item n=39 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — `viola focus` joined contract/cli-exit-codes/21 and decision/strict-modes-refusal-before-any-write. Row history only: those rows' verb lists must not shift under the refactor.

@history_item n=40 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — `process:"console"` with no instance joined contract/log-identity/process; the console joined the strict-modes exit-1 list and the fixed-message form. Last change to the log-identity row the seam's roles must keep.

@history_item n=41 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — decision/claude-agents-read-fails-open: in the console a failed agents read hands an empty list (STATUS unknown); the strict-modes rule gained the console's mid-run exception. Another caller of the Claude agents read the seam may reach.

@history_item n=42 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — gave decision/tui-terminal-belongs-to-child its guard `tui_revive_start_adds_no_viola_bytes`. The guard the seam's revive start must keep green.
