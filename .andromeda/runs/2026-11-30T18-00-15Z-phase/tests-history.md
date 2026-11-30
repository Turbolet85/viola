@history_item n=1 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the portable-pty pin at =0.9.0) — moved viola-pty, the Module ↔ PTY tools line, the tui driver and boot step 5 from portable-pty `=0.8.1` to `=0.9.0`; the previous version's done-check is this chunk's direct precedent, and the PTY seam the coverage-profile and console cases run over stands on that pin.

@history_item n=2 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the CLI tests over std::process::Command: strategy, integration, E2E, fixtures/gates/bans) — retired every assert_cmd / trycmd / snapbox claim for `std::process::Command` over `CARGO_BIN_EXE_viola`, fixed strings pinned by literal in their own test files (decision/cli-tests-as-subprocess, cli-fixed-strings-pinned-by-literal, human-output-pinned-by-literals); a done-check carry disposed by re-wording to what the tree holds, the shape this chunk's 20 carries follow, and the form the new console / up cases must take.

@history_item n=3 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the supply-chain advisories with no ignore) — the supply-chain job read green with `ignore = []` once `portable-pty =0.9.0` dropped `pin-utils`, closing the RUSTSEC-2026-0441 CARRY owned by «Version done-check»; precedent for a done-check closing its supply-chain carry by a dependency move, never by widening the ignore list (decision/no-advisory-ignored, cargo-deny-gate).

@history_item n=4 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the always-admit survivor as 0.1.0's known limit) — re-owned matrix#v1-44's peer-admission always-admit survivor from the route entry «Version done-check» to a known limit read at each epoch-boundary audit; this chunk runs no mutation, so it reads that limit as standing, not owed (decision/mutation-at-epoch-boundary, mutation-gate-cadence).

@history_item n=5 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the statusline-rate-limits arm's live red) — recorded a live `23 pass  1 fail` on 2.1.287 where the row read the account's plan state, deferred to 0.2.0 as F-06i; trap for the «relied rows stamped» read: a relied row can read red on the account, not the CLI (the row later retired with the budget gate).

@history_item n=6 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the per-OS framing at one ubuntu-latest leg; the retired Windows host and target named as retired; the Windows test sites retired) — moved the build-failure, coverage-threshold, perf and release wording to the one `ubuntu-latest` leg and named every Windows reading as of the retired host; the «every gate green on Linux» half of the done test reads these one-leg gates (decision/linux-only-ci-matrix, coverage-threshold-fails-build, coverage-exclusions, coverage-ignore-regex-not-widened).

@history_item n=7 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the child's fd inheritance on 0.9.0; the planted annotation drift witness; the leading-slash rule; the T2 ruling) — recorded a live fd-table reading as a local measurement, no suite, added `dialog_drift_names_a_changed_annotation`, and corrected whose word ruled T2; precedent that a done-check's live readings are stated as local measurements, and that whose word ruled a change is the entry's to hold.

@history_item n=8 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the recorded supply-chain red, RUSTSEC-2026-0441) — gave the advisory to a CARRY on «Version done-check» with no ignore widened; the precedent for a red the done-check owns by name.

@history_item n=9 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the OS scope: Linux only, one CI leg; the CI matrix [ubuntu-latest] and two workflows) — set Linux-only, CI on `ubuntu-latest` alone, Windows/macOS recoverable at `multi-os-final`; the done test's «every gate green on Linux» and decision/linux-only, single-os-ci-leg, tests-run-on-linux-ubuntu-latest, linux-only-ci-matrix stand on it.

@history_item n=10 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the OS-gate census reads another OS as a fault) — `contract_os_gated_tests` faults a gate naming windows or macos even when named, and reads multi-line `cfg_attr` a grep misses; any gated case this chunk adds needs its GATES row (decision/linux-only, os-gated-tests-registered, os-gated-tests-each-named).

@history_item n=11 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the relied set, all twenty-four rows on every build) — `LedgerRow::relied()` became one set on every build, `STEPS_PASS` / `ROW_IDS` / `LEDGER_ROWS` ungated; the «relied rows stamped» read counts against this one set (decision/ledger-row-verify-probe, contract/viola-verify/stamped-line).

@history_item n=12 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** (contract/verify-output/step-line, summary-line; decision/version-gate-needs-all-relied-rows; contract/local-live-suite/pass; decision/ledger-row-verify-probe) — a relied row may read `absent` on the browser-tools-prompt row alone and still count toward verified, `n pass` counting it; the no-start «relied rows stamped» read must count that absent row as counting, never as missing.

@history_item n=13 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (4. Unit Test Strategy: 5 row(s)) — ~ decision/version-gate-needs-all-relied-rows: a stamp still holding the retired statusline-rate-limits row verifies on the relied rows alone; the stamped-rows count must ignore retired ids an older stamp holds.

@history_item n=14 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (11. Test Anti-Patterns: 1 row(s)) — ~ decision/literal-test-oracles except: the relied-row count is read from the ledger's own count constant at every test site, held by one literal pin beside the relied list; the stated count of the «relied rows stamped» read takes that pin (ratified at 2026-11-30T17-16-05Z-wrap).

@history_item n=15 marker=2026-09-29-h2-conpty-resize-probe
**2026-09-29-h2-conpty-resize-probe** (coverage: the harness self-tests' throwaway crate writes no profile into the outer run) — first sighting of the corrupt-header coverage merge red (919/919 passed, merge failed), the throwaway crate's nested cargo taken out of the profile set, the channel «recorded, not established»; cry-sh2hk5wm's lineage starts here (decision/child-process-coverage, coverage-includes-child-processes).

@history_item n=16 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** (the fake agent quiesces its hooks before it exits) — a fake-agent exit hung up an in-flight `viola hook` mid-exit, a truncated `.profraw`; the WATCH closed on four green pre-push runs after the fix — precedent for naming a truncated profile's killer by cause.

@history_item n=17 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** (a measured corrupt-profile mechanism and its witness) — measured that an instrumented child killed in its exit-time profile write leaves a short profile, made the start test's child an uninstrumented `whoami`, and added the dev-host witness `scripts/profraw-census.sh` (no gate); its writer pid «not provable from the run»; the mechanism and the instrument cry-sh2hk5wm's hypothesis (a test ends a `viola` process by a signal mid-exit) is read with (decision/killed-test-child-uninstrumented).

@history_item n=18 marker=2026-10-20-epoch-5-cleanup
**2026-10-20-epoch-5-cleanup** (the headroom floor, the hook hangup named, the scratch control made, E4 retitled) — named a second mechanism, the PTY hangup cutting a `viola hook`'s profile, fixed by giving every fake-agent child its own process group (0 refused of 800 after), and gave the census `--case <binary stem> <test name>`; the two-sided census form this chunk's naming of the killing case can reuse (decision/fake-agent-children-own-process-group, fake-agent-own-process-group).

@history_item n=19 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the fake agent's exit ignores SIGHUP) — a folded test-only fix of the coverage merge red: the fake agent's exit ignores SIGHUP so a hangup during its exit no longer cuts its profile; this chunk's red is the `viola` product binary's own profile (147 456 of 227 136 bytes), which none of these fixes reached (decision/fake-agent-exit-ignores-sighup).

@history_item n=20 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (fake-agent copies planted one after another, ETXTBSY) — a pre-push red folded into its chunk by the standing rule that a red met during a chunk folds into it, measured two-sided (6 of 40 red before, 0 of 40 after); the fold-and-measure precedent for the coverage red.

@history_item n=21 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (the MCP tests as landed) — rmcp's child-process transport killed the server 3 s after a close and truncated a coverage profile, so MCP tests own their `viola mcp` child and await its exit; a known killer of a `viola` process mid-exit (decision/mcp-tests-own-server-child).

@history_item n=22 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** (the torn append as landed) — the torn-append chaos case stops the wrapper and shortens its log instead of killing it mid-append, because a killed instrumented process can leave a short profile (decision/torn-append-by-truncation); a design that avoids the signal-mid-exit hazard cry-sh2hk5wm suspects.

@history_item n=23 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** (verify's stop table) — added `verify_stopped_by_a_signal_removes_only_its_own_dirs_and_exits_1`, which sends SIGINT / SIGTERM to a running `viola verify` by `libc::kill`; a test that ends a `viola` process by a signal, a candidate for the profile's writer (contract/verify-stop/signal, contract/verify-exit-detail/interrupted).

@history_item n=24 marker=2026-11-17-supply-chain-green-and-booted-tests-end
**2026-11-17-supply-chain-green-and-booted-tests-end** (3. Test Harness Contract; 2. Test Strategy) — an in-test harness session ties its supervisor by parent-death SIGKILL and its stamping verify by SIGTERM, with a kill witness for a tied stamping verify; more signal paths that end `viola` processes at a test's end, to read against the profile's pid (decision/tied-verify-kill-witness, decision/no-untied-harness-boot).

@history_item n=25 marker=2026-11-17-booted-wrapper-does-not-outlive-its-test
**2026-11-17-booted-wrapper-does-not-outlive-its-test** (5. Integration Test Strategy: 3 row(s)) — every long-lived `viola` child a root test spawns is tied by a parent-death kill on a thread that outlives it, with a census of untied spawns; a killed test's wrapper dies by signal, another candidate writer of a cut product profile (decision/wrapper-drop-guard, no-untied-viola-spawn, tied-child-spawn-thread).

@history_item n=26 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (10. Quality Gates & Coverage Targets: 1 row(s)) — + decision/stand-in-terminal-tree-teardown: one shared teardown ends a stand-in terminal's tree because killing a fake agent already in its exit left cut-short profiles that turned pre-push red; the newest fix in the coverage-red line, ratified 2026-11-27.

@history_item n=27 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** (fake agent --session-end-on-term; killed-wrapper endpoint wait; events read after a stop keep the home) — the fake agent exits 0 on SIGTERM under `--session-end-on-term`, a SIGKILLed multi-threaded wrapper's leader reads gone while its threads still hold the listener, and a plain stop drops the test home; the latest signal-and-teardown behaviour, and the home-retention trap for reading a killed case's records (decision/killed-wrapper-endpoint-wait, events-read-after-stop-keeps-the-home).

@history_item n=28 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (remove-the-guard witnesses bounded by `WITHIN`) — a remove-the-guard witness that let a product process start hung 27 minutes under nextest's default profile; trap for the new console and up cases and for mending the two wait tests: a witness needs a bounded end.

@history_item n=29 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** (6. E2E Test Strategy: 1 row(s)) — the chunk that landed `src/run/wait.rs`'s wake condition (a harness-origin prompt-submitted never wakes a parked wait); cry-x5wbcckc's two older wait tests that hang once they fail sit in its file (contract/wait/wake-kinds, contract/channel-wait/wake-kinds).

@history_item n=30 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** (3. Test Harness Contract) — root waits bounded at 12 s (`WITHIN`), the mutants default kill at 15 s, both below cargo-mutants' 20 s floor; the bound a mended wait test's waiter must reach, never a timer or retry (decision/root-wait-bound, within-7s-wait-bound, mutants-kill-below-cargo-mutants-timeout).

@history_item n=31 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (harness keys and the time mechanism) — no manifest names tokio `test-util`, no `start_paused` test exists, time is driven only by the injected clock; a waiter parked on `timeout_ms: 1_000_000_000` under a test clock that never advances has no end by this design (decision/wrapper-deadline-injected-clock, time-faked-through-seams).

@history_item n=32 marker=2026-10-19-newer-claude-cli-rows
**2026-10-19-newer-claude-cli-rows** (the readiness stall report in wait_ready) — a flake that could not be located closed its chunk with the criterion unmet on the founder's word, a route WATCH as owner and a stall report as witness, «his departure from §10's in-chunk quarantine»; the precedent for cry-pwsitilr's intermittent rig red: no retry, no loosened bound, a named owner (decision/zero-flakiness, no-flaky-test-retries).

@history_item n=33 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** (6. E2E Test Strategy: 1 row(s)) — + decision/live-rig-hint-cell-reading: the rig reads the hint cells after the founder's two keys x and DEL; the reading `rig_rehearsal_reads_the_box_empty_after_x_and_del` exercises, red intermittently under cry-pwsitilr.

@history_item n=34 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** (6. E2E Test Strategy: 3 row(s)) — + decision/rig-no-key-read-from-keys-word and the hint-cell reading also in a fresh box before any send; the rig-rehearsal rules a mend of the x-and-DEL wait must keep.

@history_item n=35 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** (6. E2E Test Strategy: 3 row(s); 1 row(s)) — + decision/kr-after-key-settle (the KR arm counts quiet only from a byte drained after its key, held to the KR arm alone so every other arm keeps the shared settle), kr-late-redraw-not-dirty-box, kr-seams-rehearse-only; cry-pwsitilr's carried hypothesis («the settle counts quiet from a byte received before the key») is this mend, not applied to the HB arm.

@history_item n=36 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** (6. E2E Test Strategy: 2 row(s)) — + decision/standing-live-rig: one committed test-only rig, rehearsals in CI, live starts by hand under the founder's start cap; this chunk takes no live start, so v2-30 / v2-31's «after N capped live starts» arm runs through this rig only if the operator rules it (ratified 2026-11-22).

@history_item n=37 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** (6. E2E Test Strategy: 1 row(s)) — + decision/live-failing-reading-not-verification: a failing reading is recorded as read, never verification, a confounded one leaves the row unverified with its re-read owed; binds how the done test's «verified or deferred» names each capability, and the carries reading «unmeasured on a real CLI».

@history_item n=38 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (6. E2E Test Strategy: 2 row(s)) — ~ decision/tui-verdicts-from-records (console verdicts from console.ndjson, the line mode and the records of the verbs it runs) and + decision/console-actions-proven-live (real halves only by v2-15); cry-77isipm2's permission `n`, plan `y` and `busy` cases take their verdicts from those records over the fakes (ratified 2026-11-30T17-16-05Z-wrap).

@history_item n=39 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. Test Scope Summary; 6. E2E Test Strategy; 3. Test Harness Contract) — viola console takes no `--json` and is tested under its own outer PTY by exit code and diagnostics lines; its two exit-1 causes print no document; + decision/console-restore-read-on-own-terminal; the console role in the log process list — the shape every new console case keeps (decision/cli-tests-as-subprocess, cli-json-one-document, hint-names-its-cause, structured-json-process-logs, contract/log-line/process).

@history_item n=40 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (2. Test Strategy: 1 row(s)) — ~ decision/tests-never-read-host-sessions: the console's agents thread made every console test start a reader of the host's claude, so every start of such a verb runs with PATH set to one bin dir; binds each new console case.

@history_item n=41 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (2. Test Strategy: 1 row(s)) — + decision/pty-key-after-screen-stands: a PTY test gives each key only once the previous mode's screen stands, under a deadline, never a sleep (a lone ESC with the next key decodes as Alt); binds the `n` / `y` key cases.

@history_item n=42 marker=2026-11-20-permissionrequest-question-answered
**2026-11-20-permissionrequest-question-answered** (4. Unit Test Strategy: 1 row(s)) — ~ decision/dialog-answer-mapping: permissions answered PermissionRequest allow or deny with a message, plans approved only via PreToolUse allow with the tool's own input unchanged; the decision bodies the console's `n` on a permission and `y` on a plan must produce (contract/hook-decision-body/permission, plan; contract/hook-decision/permission, plan-approve).

@history_item n=43 marker=2026-10-05-permission-end-to-end
**2026-10-05-permission-end-to-end** — the permission kind runs end to end over its own gated script `fixtures/fake-scripts/path4-permission.json` (allow, deny + message, the late answer `unknown-dialog`); the recorded fixture and script a console permission-`n` case over the fakes can reuse.

@history_item n=44 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (6. E2E Test Strategy: 2 row(s)) — ~ decision/hint-names-its-cause except: `boot-time-unread` of viola up is held by its unit pair alone, «since a host's boot-time source cannot be hidden from a case», + decision/window-reopen-proven-live; cry-77isipm2 asks tests for up's `boot-time-unread` refusal (src/cmd/up.rs:213-216) and `not-live` outcome — the except bounds which tier can hold it.

@history_item n=45 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (6. E2E Test Strategy: 3 row(s); 5. Integration Test Strategy: 1 row(s); 7. Test Data & Fixtures: 1 row(s)) — up's board scan joins decision/strict-modes-before-any-log and contract/strict-modes-refusal/no-line, + decision/child-fd-table-read-after-launch-settles, + contract/fake-foot/spawn-record; the up surfaces and fixtures the new up cases rest on (ratified 2026-11-27).

@history_item n=46 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** (8. Mocking & Stubbing Discipline; 7. Test Data & Fixtures; 5. Integration Test Strategy) — + decision/unit-start-read-seam-in-code (a unit-tier start kept off host tools by a function set on the launch), + stand-in-move-fixture-per-workspace, + inherited-path-reads-census, the shared stand-in compositor; conventions an up unit case reading boot time or windows must follow.

@history_item n=47 marker=2026-11-27-epoch-5-cleanup
**2026-11-27-epoch-5-cleanup** (3. Test Harness Contract: 2 row(s)) — the verify_window_ class's 80 s kill also takes verify-driven tests named one by one on its filter line, the 20 s ci kill's except following; a new stamped-home or verify-driven case lands on the matching kill line by name (decision/verify-driven-tests-20s-kill, ci-stamped-home-kill-line).

@history_item n=48 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (`cleanup`'s `endpoint_gone` on Unix) — after a force-killed wrapper the leftover socket file stays and cleanup removes nothing of it, «a harmless file in a 0700 directory, no owner proposed»; the standing precedent cry-5us6doa7's `.lock` siblings in `$XDG_RUNTIME_DIR/viola/` are placed against (contract/harness-cleanup/endpoint-gone, contract/cleanup-document/endpoint-gone).

@history_item n=49 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (6. E2E Test Strategy: 2 row(s); 1. Test Scope Summary: 1 row(s)) — the frame verbs moved eight → nine with `viola switch` in contract/exit-21-detail/socket-dir-refused and decision/frame-verbs-check-instance-first, + switch refused unverified-cli; cry-a3aymvgi's stale obs-plan «eight» is this count, and v2-31's fakes-level legs are these rows (decision/unverified-cli-send-only).

@history_item n=50 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (start records, readiness, list items, replay, fake-agent receipt) — the launch line, `model?` / `effort?` on list items, the replay of the pair and the fake agent's start receipt carrying the pair handed on argv; v2-30's fakes-level legs the P3 read maps clause by clause, every one a fake-agent reading (contract/run-start-events/order, decision/snapshot-replay-fields).

@history_item n=51 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** (viola --help pinned by literal) — `viola --help` pinned by the `HELP` literal in `tests/cli_output_plain.rs`, `help_lists_only_served_verbs`; cry-4gddmrco's one tree ask, that `viola run --help` names `--model` and `--effort`, is read against these pins (decision/human-layouts-pinned-by-literal, help-no-bold-underline).

@history_item n=52 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the euid wiring, untestable and a known survivor) — the client seams' euid wiring has no committed witness and an always-admit mutant survives by construction, read at «Version done-check»; the origin of the limit 2026-11-06-version-done-check re-owned, still standing.

@history_item n=53 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** (10. Quality Gates & Coverage Targets: 1 row(s)) — + decision/equivalent-survivors-known-limit: two survivors named equivalent left as code beside the peer-admission limit for the next boundary's audit to read; the done test reads them as known limits, no mutation run here.

@history_item n=54 marker=2026-09-28-mutation-testing-to-the-epoch-boundary
**2026-09-28-mutation-testing-to-the-epoch-boundary** — no per-chunk, pre-push or CI mutation gate, mutation at the epoch boundary's code audit; why this chunk builds the audit's two items with no mutation run (decision/mutation-at-epoch-boundary, mutation-gate-cadence, pre-push-runs-no-mutation).

@history_item n=55 marker=2026-11-17-supply-chain-green-and-booted-tests-end
**2026-11-17-supply-chain-green-and-booted-tests-end** (1. Test Scope Summary; 9. CI Integration) — the advisory ignore list gained an unmaintained-upstream ground «re-read each epoch» beside the rmcp one; the done-check at the epoch's end owes that re-read (decision/no-advisory-ignored, no-ignored-advisories; ratified 2026-11-22).

@history_item n=56 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** (the second test-data carve-out: the chaos home) — `tests/chaos_feed_panic.rs` boots outside the scans because its forced panic writes a G2-counted panic line; «zero unlogged panics» is read over the scanned homes with that one carve-out (decision/g2-zero-panics, fresh-home-per-test).

@history_item n=57 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** (`run --perf` built, the per-OS `perf` job) — G2 is `scripts/g2-zero-panics.sh` in the `test` and `perf` jobs; the record the done test's «zero unlogged panics» entry reads (decision/g2-zero-panics, perf-panic-check, panic-counts-read-role-files-only).
