@history_item n=1 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** (liveness by process check) — liveness became the pure `classify(beat_age, same_process)`: a pid/start-time mismatch is `gone` at any age, 5.0 s live / 5.1 s stale. This is the root of decision/heartbeat-staleness-pure-classifier and contract/instance-liveness/gone. The unnamed `up` rule (`beat_before && !ended`) sits on top of that gone reading, so new cases must feed ages and never a clock.

@history_item n=2 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** (no-EOF measured, fake-agent receipts) — set up the `--exit-no-eof` holder in its own process group and child exit read on the handle, never on EOF. This is the precedent for decision/child-exit-read-on-the-process-handle and decision/pty-exit-from-wait-not-eof. The chunk's change to the PTY seam's `try_wait` → `exit_code()`, so that a signal death is told apart from code 1, must keep exit read from the handle.

@history_item n=3 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (PTY seam on openpty alone) — removed the ConPTY sideload and the `TerminateProcess` fallback. viola-pty is openpty only, with exit still detected on the handle. The signal-vs-clean exit distinction the chunk adds to `crates/viola-pty/src/lib.rs` only needs Unix wait-status semantics. Under decision/linux-only, no Windows/macOS gate may be added.

@history_item n=4 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the OS-gate census reads another OS as a fault) — `tests/contract_os_gated_tests.rs` faults any gate naming `windows`/`target_os = "macos"` even when it has a row, and it counts every `GATES` row. Any `cfg(unix)`/`target_os` gate on a new up/pump/PTY case needs a `GATES` row (decision/os-gated-tests-registered, guard contract_os_gated_tests).

@history_item n=5 marker=2026-11-13-epoch-8-cleanup
**2026-11-13-epoch-8-cleanup** (2. Test Strategy) — + decision/os-gated-cases-in-binary-root: when a test binary is split into a module directory, its OS-gated cases and gated helpers stay in the root file. This binds any split of `tests/cli_up.rs` or another touched binary.

@history_item n=6 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (portable-pty pin at =0.9.0) — the PTY seam sits on portable-pty `=0.9.0` (nix 0.28). The chunk's change to how `try_wait` reports an exit status (signal vs code) is read against that version's `ExitStatus`.

@history_item n=7 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** (the fake agent quiesces its hooks before it exits) — the fake agent now exits on `\x03` or stdin EOF, and before exiting it waits for an in-flight hook and starts no other. This is the origin of contract/fake-agent-exit/exit-triggers. The new SIGTERM-fires-recorded-SessionEnd option is a new exit trigger, so it must state its hook quiescence and amend this contract.

@history_item n=8 marker=2026-10-20-epoch-5-cleanup
**2026-10-20-epoch-5-cleanup** (the hook hangup named) — on Unix every command the fake agent spawns runs in its own process group, so a PTY hangup at exit or on a killed wrapper misses a hook's exit-time coverage write. This is decision/fake-agent-children-own-process-group. A SessionEnd hook fired on SIGTERM while the wrapper is gone must keep this, or it will cut profiles.

@history_item n=9 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the fake agent's exit ignores SIGHUP) — the fake agent ignores SIGHUP from the first step of its exit, while a hangup before the exit still ends it (decision/fake-agent-exit-ignores-sighup). The new SIGTERM-driven SessionEnd path is another signal disposition, which must be set beside this one without breaking it. Trap: a signal during exit cuts the coverage write.

@history_item n=10 marker=2026-11-04-linux-and-macos-parity
**2026-11-04-linux-and-macos-parity** (the hangup case on Linux only) — `fake_agent_exit_outlives_a_hangup_that_lands_while_it_exits` reads the fake agent's signal disposition through `ps -o sigignore=`. This is the precedent for a test that checks a fake-agent signal handler such as the new SIGTERM option.

@history_item n=11 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the root bin's server-check unit cases) — a SessionEnd whose server check fails takes the direct append (`append_session_end`), held by a mismatch row of the hook's unit cases. This is decision/session-end-direct-append. The shutdown shape the chunk must now TAKE is exactly that direct-append `session-end` with no channel.

@history_item n=12 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the hook's instance check on its event and dialog paths) — a refused or absent instance means an immediate exit 0 with no SessionEnd append. Hook cases that expect lines run in a viola-made instance dir (decision/hook-line-cases-in-made-instance-dir). A rehearsal or test driving the stand-in's SessionEnd must point VIOLA_DIR at a real instance dir, or no line is written.

@history_item n=13 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** (a measured corrupt-profile mechanism) — an instrumented child killed during its exit-time profile write leaves a short profile, so the start test's child became uninstrumented (decision/killed-test-child-uninstrumented). Trap: the wrapper puts its plugin flag first in a child's args. Tests that kill a wrapper or signal the fake agent right after a start must respect this.

@history_item n=14 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** (the kill path's endpoint wait) — `Wrapper::kill` waits for exit, then for the recorded child to be gone by pid and start time, then on `holder_gone`. A wait on the socket file being absent never ends, because a killed wrapper leaves its socket. This is decision/killed-wrapper-endpoint-wait, which binds the shutdown-shape test (a killed wrapper).

@history_item n=15 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** (stop waits for the endpoint) — `Wrapper::stop` waits for the exit, then for the endpoint to be unconnectable, because an exit code is not the endpoint gone. Use this for the `/exit` shape, where the wrapper ends after a clean child exit.

@history_item n=16 marker=2026-11-04-linux-and-macos-parity
**2026-11-04-linux-and-macos-parity** (a terminated wrapper's child on every OS) — `run_child_ends_when_its_wrapper_is_terminated` kills the wrapper with `kill -KILL` and checks that the child is gone within `WITHIN` (contract/viola-run/child-on-wrapper-kill). The new record must NOT be written on this path: the wrapper is gone and the child did not end on its own while the wrapper lived.

@history_item n=17 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (E2E witnesses on ubuntu-latest) — the terminated-wrapper case is `kill -KILL` alone, and the chaos no-EOF case reads the Linux process-group condition. These are the Linux-only shapes the new child-exit record tests sit beside.

@history_item n=18 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (a wrapper lost under an open call) — a wrapper lost under an open call is a real kill (`support::start::kill_wrapper`), never a double (decision/real-process-faults). The shutdown-shape case in `tests/cli_up.rs` should end its wrapper by a real kill through the shared helper.

@history_item n=19 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (a stale holder reads `stale-heartbeat`) — `Frozen` became a SIGSTOP guard on Unix, and a stale holder is a real frozen wrapper. This is the precedent for setting beats or liveness in up cases with real processes, not doubles.

@history_item n=20 marker=2026-11-04-linux-and-macos-parity
**2026-11-04-linux-and-macos-parity** (the Frozen guard's one home) — `Frozen` lives only in `tests/support/frozen.rs`. A new up case that freezes a wrapper must use it and keep no local copy.

@history_item n=21 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (the root `cross_` binary and the shared start helpers) — `tests/support/start.rs` holds `first_life`, `stopped_life`, `kill_wrapper` and similar, and a root test file keeps no copy of a setup two files share. The rewritten `cli_up.rs` cases should build their `/exit` and shutdown lives from these helpers.

@history_item n=22 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (the bare temp-dir home and the liveness-check case) — trap: an oracle moved by a shared body can hide a test that never reached its subject. The new up cases must prove they reach the selection rule and are not stopped earlier by a strict-modes refusal.

@history_item n=23 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** (the torn append as landed) — the event reader counts three kinds of skipped lines (`three_counts`): torn, unknown kind and unknown key. The appender heals a torn tail with one `state-recovered` line (`torn_tail`). These are the guards behind decision/defensive-log-reader and decision/torn-tail-healed-by-append. A new wrapper-written kind must round-trip through this reader, and a build that does not know it counts it as unknown.

@history_item n=24 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** (snapshot read and replay; crate-level suite) — names `crates/viola-state/tests/state_events.rs` and `state_replay.rs` and the classified snapshot read and replay. This is where a new EventKind's round-trip and its replay effect (or lack of one) are held.

@history_item n=25 marker=2026-10-10-session-links
**2026-10-10-session-links** (links in the replay, fifteen kinds) — `state_events.rs` round-trips every kind, its rule being the length of `EventKind::ALL`, and a kind no build knows is counted and not returned. The new kind extends `ALL`, so the round-trip count moves by that rule (contract/event-line/round-trip).

@history_item n=26 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** (sixteen kinds, six wake kinds) — `EventKind::ALL` was 16 and `WAIT_WAKE` 6, and a new kind was added with its data keys and the unit counts in viola-core. This is the precedent the chunk follows to add the wrapper-written kind (`crates/viola-core/src/lib.rs` pinned lists). The new kind must stay out of `WAIT_WAKE` (contract/wait/wake-kinds, contract/channel-wait/wake-kinds).

@history_item n=27 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** (6. E2E Test Strategy) — ~ contract/viola-wait/non-waking-records now lists activity and wheel records and a harness-origin prompt-submitted as never waking a parked wait. The new child-exited record must not wake `wait` either, so this contract or its test extends.

@history_item n=28 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** (the board's readings landed) — `board::read` is a product caller of read-or-replay, and the forward-compat `list --json` leg landed (`chaos_forward_compat.rs`). The gone reading that `up` and the console share lives in this board.

@history_item n=29 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (E5 built: steps 1–3 and the six replay readers) — `read_snapshot` has no product caller, and all six readers, `board::read` among them, go through read-or-replay after their strict-modes check (decision/snapshot-read-through-replay). The new reading in `board.rs` must not bring back a plain snapshot read.

@history_item n=30 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (`viola list` on the read rule) — `board::scan` holds the home to the read rule, witnessed by `list_refuses_a_home_another_user_may_read_with_and_without_an_instance` (decision/board-on-the-read-rule). Changing the board's gone reader must keep that scan order.

@history_item n=31 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (the bounded-reader enumeration in the Contract suite) — `tests/contract_bounded_readers.rs` holds literal `BOUNDARIES`/`EXCEPTIONS` tables, and its census reads a row that no longer stands as a fault. Retiring `ended_after_last_start` (`crates/viola-state/src/replay.rs`) needs its census witness at `tests/contract_bounded_readers.rs:279-286` moved onto the one gone reader (decision/bounded-readers, contract-tables-are-literal).

@history_item n=32 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (4. Unit Test Strategy) — ~ decision/bounded-readers-keep-the-cap gained the config.json default-pair reader as a `BOUNDARIES` row. This is the latest shape of the bounded-reader list that a moved or retired reader must keep consistent.

@history_item n=33 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** (6. E2E Test Strategy) — + decision/start-lines-read-from-start-offset: a reader of a start's lines reads from that start's offset, because a reused name keeps earlier starts' lines at the log head. The new record and the "after its newest session-start" reading must be taken per start, not from line 1.

@history_item n=34 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** (6. E2E Test Strategy, start wheel record) — ~ contract/event-log/start-wheel-record: a human-input wheel line can come before session-start. A reader that keys on start records must not assume fixed positions.

@history_item n=35 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (start order, replay lineage) — the lineage line joined a start's records, and the replay recovers lineage with the last line winning. `up`'s `parents_first` order rests on it. The new kind joins the event log beside these and must not disturb the start-record order that boot readiness reads.

@history_item n=36 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (6. E2E Test Strategy: 1 row) — ~ decision/window-placement-proven-live: placement on the recorded workspace when `viola up` re-opens a window is proven over the fakes only, with its live half gated on R4. The chunk claims no capability (v2-12/v2-28 stay gated).

@history_item n=37 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (6. E2E Test Strategy: 2 rows) — added decision/window-reopen-proven-live: a real fleet re-open is proven only by the gated R4, and the R4b phases refuse until granted. Also gave decision/hint-names-its-cause its boot-time-unread except. This is the reading `scripts/r4-up.sh after --rehearse` belongs to: a rehearsal is never a live reading.

@history_item n=38 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (6. E2E Test Strategy: 3 rows) — viola up's board scan takes the strict-modes check before any log (decision/strict-modes-before-any-log). Also added decision/child-fd-table-read-after-launch-settles and decision/live-rig-root-outside-repositories. An up change must keep the scan first.

@history_item n=39 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (5. Integration Test Strategy) — ~ contract/strict-modes-refusal/no-line: viola up's board-scan refusal writes no line, while its later home-tree refusal writes a process-exit.

@history_item n=40 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (10. Quality Gates) — + decision/stand-in-terminal-tree-teardown: one shared teardown ends a stand-in terminal's tree, killing only a leaf whose recorded parent runs and only pids whose start time matches. up cases that re-open windows through the fake foot use it.

@history_item n=41 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (7. Test Data & Fixtures) — + contract/fake-foot/spawn-record: the fake foot writes a spawn record that the up tests read to see what was re-opened.

@history_item n=42 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (ratified, viola-up rows) — ratified as standing: decision/window-reopen-proven-live, decision/stand-in-terminal-tree-teardown, decision/child-fd-table-read-after-launch-settles, decision/live-rig-clean-start and decision/live-rig-root-outside-repositories, plus the viola-up entries' delegate marks. The R4 gate this chunk's rehearsal feeds stands on the operator's word.

@history_item n=43 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** (6. E2E Test Strategy) — the live readings became one committed live rig, with rehearsals in CI and live starts only by hand, never in CI (decision/standing-live-rig). This bounds the chunk: no live start, and the r4 rehearsal over fakes is the only reading made here.

@history_item n=44 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** (6. E2E Test Strategy) — ~ decision/standing-live-rig except: the SF arm's contained rehearsal is local-only and skips by its sandbox probe. This is the latest form of the rig row.

@history_item n=45 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (6. E2E Test Strategy, live-rig-clean-start) — + decision/live-rig-clean-start: a rig's stand-in takes the wrapper's leading args, unsets every inherited VIOLA_*, and runs board reads with no claude on PATH. The r4 rehearsal's stand-in, newly firing SessionEnd on SIGTERM, must keep these.

@history_item n=46 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (1. Test Scope Summary) — ~ decision/real-claude-local-only now names the gated live-reading scripts as a local route to the real claude, never in CI. `scripts/r4-up.sh`'s live arm is one, and the chunk runs no live arm.

@history_item n=47 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** (6. E2E Test Strategy) — + decision/live-failing-reading-not-verification: a failing or confounded live reading is recorded as read, never as verification. The R4b red/green "old rule reads red" measurement is recorded the same way.

@history_item n=48 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (3. Test Harness Contract) — + decision/run-under-test-owned-user-home: every test-started run or revive goes under a test-owned user home, because the start writes the Claude config. The up/run cases of this chunk start wrappers and must respect it.

@history_item n=49 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (2. Test Strategy) — ~ decision/tests-never-read-host-sessions: every start of a verb that reads the claude agents list in the background runs on a test-scoped PATH. `up` and the console both read agents and gone instances, so new up cases must use it.

@history_item n=50 marker=2026-11-17-booted-wrapper-does-not-outlive-its-test
**2026-11-17-booted-wrapper-does-not-outlive-its-test** (5. Integration Test Strategy) — every long-lived viola child of a root test is tied to its test thread by a parent-death kill, and a census holds that no root viola spawn is untied (decision/no-untied-viola-spawn). A new spawn in `cli_up.rs` or the pump tests must be tied.

@history_item n=51 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (remove-the-guard witnesses bounded by `WITHIN`) — a control whose neutralised guard lets a product process start needs a bounded witness, because an unbounded one hung 27 minutes (decision/bounded-remove-the-guard-witness). The "old rule over the new ending reads red" control must be bounded.

@history_item n=52 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (a home a test makes before viola) — a home a test makes before viola goes through `create_private_dir`, never `create_dir_all` (decision/test-homes-made-private).

@history_item n=53 marker=2026-10-10-budget-governor
**2026-10-10-budget-governor** (the state-file ban scoped) — booted-wrapper tests never hand-write state files. A reader's own unit cases may plant malformed state only by altering the writer's bytes. The up test that today plants a direct-append `session-end` and sets beats must stay within this scope.

@history_item n=54 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** (3. Test Harness Contract: root-wait-bound) — root waits on a child are bounded at 12 s, below the 15 s mutants kill and the 20 s cargo-mutants floor (decision/root-wait-bound).

@history_item n=55 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** (3. Test Harness Contract: WITHIN) — WITHIN is 12 s for every wait not bounded by a per-test kill (decision/within-7s-wait-bound).

@history_item n=56 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** (3. Test Harness Contract: mutants kill) — the mutants default kill is 15 s, below cargo-mutants' 20 s floor (decision/mutants-kill-below-cargo-mutants-timeout). New waits in up, pump or PTY cases must stay inside these bounds.

@history_item n=57 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** (verify's stop table) — `verify_stopped_by_a_signal_...` signals a started, unwaited process by `libc::kill` once its receipt shows the awaited lines, with cases `sigint` and `sigterm`. This is the precedent for driving the fake agent's new SIGTERM SessionEnd by a real signal, keyed on a receipt and never on a sleep (decision/waits-key-on-events).

@history_item n=58 marker=2026-09-29-fake-agent-drift-contract
**2026-09-29-fake-agent-drift-contract** (the fake-agent drift contract, byte for byte) — `contract_fake_agent_drift` compares each hook's `stdin_hex` byte for byte with the recorded fixture and checks the spine order SessionStart → UserPromptSubmit → Stop → SessionEnd. A SessionEnd fired on SIGTERM replays the recorded SessionEnd bytes (no SIGTERM reason is in any fixture), held by decision/fake-agent-matches-verify-fixtures.

@history_item n=59 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** (6. E2E Test Strategy: drift except) — ~ decision/fixture-drift-byte-compare gained its except: send-tool hooks are left out of the dialog tier. This is the latest form of the byte-compare row a new SessionEnd trigger must not break.

@history_item n=60 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** (7. Test Data & Fixtures) — ~ decision/fake-agent-replays-recorded-bytes: the closed list of fields the fake agent sets on recorded bytes. The SIGTERM SessionEnd must replay recorded bytes unmodified, or else join this list.

@history_item n=61 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** (7. Test Data & Fixtures: stdin-payload) — ~ contract/fake-agent-hooks/stdin-payload names every case where a hook's stdin is not the recorded bytes.

@history_item n=62 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (7. Test Data & Fixtures: argv-only-options) — ~ contract/fake-agent-cli/argv-only-options: options come from argv and a fake-args file beside the exe, never from env. The new SIGTERM-SessionEnd option of `src/bin/viola-fake-agent.rs` must come by argv like the others, each option carrying its own contract/fake-agent-cli row.

@history_item n=63 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** (7. Test Data & Fixtures) — ~ contract/fake-agent-exit/exit-triggers gained exit 1 on the trust form's No. This is the latest wording of the exit-trigger contract that the SIGTERM option extends.

@history_item n=64 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** (test data: agents files, test-scoped PATH) — the fake agent answers `claude agents --json` from files beside its exe, and every test-started list or revive runs under a test-scoped PATH (decision/agents-stub-from-files-no-env, decision/fake-agent-on-test-path). up reads the same board.

@history_item n=65 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (CLI tests over std::process::Command) — CLI tests use `std::process::Command` and never `.output()`/`.status()` on the long-lived wrapper: use `.spawn()` and a Drop guard (decision/cli-tests-as-subprocess).

@history_item n=66 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. Test Scope Summary) — ~ decision/cli-tests-as-subprocess except: the console is tested under its own outer PTY. ~ decision/structured-json-process-logs now lists run, hook, mcp, cli and console. The console reads `gone_instances` too, so a change to the one gone reader reaches its tests.

@history_item n=67 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (2. Test Strategy) — + decision/pty-key-after-screen-stands: PTY keys are given only once the previous screen stands. This binds any outer-PTY case added to drive an `/exit` end.

@history_item n=68 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (1. Test Scope Summary: no-child-screen-assertions) — the latest except of decision/no-child-screen-assertions: the rig reads the screen only into closed words. An `/exit` end must be read from records (the new kind, the process-exit line), never the screen.

@history_item n=69 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (1. Test Scope Summary: never-parse-rendered-child-screen) — same latest except, restored to its full members, for decision/never-parse-rendered-child-screen.
