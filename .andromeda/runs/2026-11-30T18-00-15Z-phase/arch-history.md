@history_item n=1 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — 0.1.0's own done-check: moved portable-pty to `=0.9.0` (RUSTSEC-2026-0441 closed, all 7 CI jobs green), retired the Git Bash warning, passed the 3600 s dialog-hold ceiling to "0.2.0's first entry" after an unverified CLI could not read it, ratified the five one-enum divergences, recorded Measurement B as known with no action, and recorded the statusline-rate-limits row reading the account's plan state (F-06i). The direct precedent for this chunk: how a version done-check disposes CARRYs owed to it (fix, ratify, re-own or record as known), reads gates green on a named CI run, and moves an unreadable live reading to a successor owner instead of forcing it.

@history_item n=2 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — Cut viola to Linux only (CI one `ubuntu-latest` leg, 7 jobs; Windows/macOS recoverable at `multi-os-final`), made `LedgerRow::relied()` every row on every build, retired every Windows leg owed to "Windows-only live measurements", and parked RUSTSEC-2026-0441 as a CARRY on "Version done-check". Defines "every gate green on Linux" for the done test and the precedent of a CARRY parked on the version's done-check entry.

@history_item n=3 marker=2026-10-20-epoch-5-cleanup
**2026-10-20-epoch-5-cleanup** — Added `scripts/profraw-census.sh`'s second form `--case <binary stem> <test name> …` (each profile offered alone to `llvm-profdata merge`, refused ones kept under `refused/`) and the e2e-home headroom floor; that census named the first truncated profile's killer as a hangup reaching the fake agent's hooks. The instrument and precedent for cry-sh2hk5wm (name the test behind the truncated `viola` coverage profile before changing anything).

@history_item n=4 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** — Registered `target/profraw-census/` and `scripts/profraw-census.sh` with its exit codes, stated that no CI job, pre-push stage or harness command runs it (row decision/profraw-census-dev-host-only, contract/profraw-census-exit-codes/*). Binds cry-sh2hk5wm: the census is a dev-host witness only and must not be wired into a gate.

@history_item n=5 marker=2026-09-24-quality-gates
**2026-09-24-quality-gates** — Landed cargo-llvm-cov coverage with the harness gate enforcing the floors, the MSRV job and the fuzz-replay job (rows decision/coverage-floors-gate, decision/coverage-floors, decision/msrv-ci, decision/fuzz-replay-ci). The gates the done test reads green and the coverage merge whose «file header is corrupt» red cry-sh2hk5wm chases.

@history_item n=6 marker=2026-10-03-mutation-scoring-completion
**2026-10-03-mutation-scoring-completion** — Made `viola-harness pre-push` native on the Linux host under `env -i HOME=… PATH=…`, refusing `pre-push-linux-only` elsewhere, with the mutation scratch as the operator's NOCOW `TMPDIR` (rows decision/pre-push-filter-not-verdict, decision/pre-push-clean-environment, contract/pre-push/linux-only). The pre-push coverage merge red of cry-sh2hk5wm happens here; the pre-push is a filter, CI the verdict of record.

@history_item n=7 marker=2026-09-28-mutation-testing-to-the-epoch-boundary
**2026-09-28-mutation-testing-to-the-epoch-boundary** — Removed mutation from CI and the pre-push, kept only `run --mutants` for the epoch-boundary code audit (row decision/mutation-at-epoch-boundary). Constrains this chunk: the audit's two items are built with no mutation run.

@history_item n=8 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — Added `FAKE_AGENT_HOOK_PANIC` and `scripts/g2-zero-panics.sh`, the fail-closed G2 zero-panics gate exempting only `src/cmd/hook/seam.rs` (rows decision/zero-panics-gate, decision/fake-agent-hook-panic-seam). The gate behind «zero unlogged panics across the fleet verbs and console»; its one exemption must not widen.

@history_item n=9 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** — Placed the forced vt100 feed-panic test's home `viola-chaos-*` outside `target/e2e-home`, so outside G2, G4 and the secret scan (row decision/chaos-home-outside-gates). A known panic line the zero-panic reading must exclude by this carve-out, not count.

@history_item n=10 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — Fixed `v1-47`'s reading to after each job's end-to-end run with homes kept (`AGENT_RUN_KEEP_HOMES`, `if: always()`, chaos home out; row decision/end-to-end-homes-kept-after-each-job) and parked the five enum divergences as a CARRY on "Version done-check". Defines over which records the zero-panic and obs gates read, and is a precedent of a CARRY owed to the done-check.

@history_item n=11 marker=2026-10-27-pinned-copy-race-and-reproducible-builds
**2026-10-27-pinned-copy-race-and-reproducible-builds** — Recorded Measurement B (one tree builds two files) with acting on it owed to "Version done-check", disposed at 0.1.0's done-check as known. Precedent for disposing a carry as «known, no action» with its guard named.

@history_item n=12 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — Raised `GATE_MAX_WAIT` to 8.5 s and left the trap «any case that reads a verified literal-less screen through a clock that never advances now waits forever». The same hazard class as cry-x5wbcckc (the two `src/run/wait.rs` tests that hang under a test clock that never advances): each waiter needs a reachable end.

@history_item n=13 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — Built `wait` with its `WaitFeed` (one Mutex + Condvar, only hook lines signal, 20 ms clock re-reads) and the `after`/`timeout_ms` params (rows contract/channel-wait/*, decision/wait-blocks-nothing-polls). The mechanism cry-x5wbcckc's hanging tests exercise; any mend must keep «nothing polls».

@history_item n=14 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** — Pinned that `wait` wakes by event kind alone and that activity and harness-origin prompts never wake after a task-free turn end (rows contract/channel-methods/wait-wake-kinds, contract/channel-wait/wake-kinds). The chunk whose evidence (`chunks/2026-11-16-wait-wake-condition/evidence/control-2.txt`) shows the wait tests hanging once they fail.

@history_item n=15 marker=2026-11-17-booted-wrapper-does-not-outlive-its-test
**2026-11-17-booted-wrapper-does-not-outlive-its-test** — Registered `ROOT_TIED_TEST_CHILD` and `HARNESS_TIED_TEST_CHILD`, the test-only self-spawn markers that tie a booted wrapper's life to its test. Bears on cry-sh2hk5wm's hypothesis that a test ends a `viola` process by a signal mid-exit, which truncates its profile.

@history_item n=16 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — Raised the shared root wait `WITHIN` to 12 s and moved test channel sockets under a short `/tmp` root (rows decision/root-waits-share-one-bound, decision/test-sockets-under-short-tmp-root). The last chunk that brought the coverage and mutation baselines green; new tests for cry-77isipm2 use these bounds and roots.

@history_item n=17 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** — Registered `<socket dir>/viola-<h12>.lock` as the start arbiter beside the socket, in the per-user 0700 socket dir. The `.lock` sibling cry-5us6doa7 finds left behind (5234 of 5496 entries); no row says who removes it.

@history_item n=18 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — Added `socket-dir-refused` (exit 21's sixth cause; exit 1 for the start), the socket-dir check before bind and connect, the peer euid check, and ruled that a force-killed wrapper's socket file stays until a next bind takes it over, cleanup removing no leftover (rows decision/stale-socket-file-left, decision/cleanup-reads-refused-or-missing-socket-gone, decision/socket-dir-strict-check). Precedent for cry-5us6doa7 (leaving leftovers by choice) and the source of the frame-verb list cry-a3aymvgi says is stale.

@history_item n=19 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — Built `viola switch` and the `switch` channel method (switch in place, CLI-only, no user settings written, `launch` appended per switch, four new `not-delivered` details). `switch` is the ninth CLI frame verb cry-a3aymvgi counts, and v2-31's R6a/R6b real-CLI readings (cry-ejve3s6v) stay unmeasured over this build.

@history_item n=20 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — Added `run`/`revive` `--model`/`--effort`, `DEFAULT_PAIR`, config `default_model`/`default_effort`, the `launch` event and snapshot field, and decision/launch-pair-handed-not-verified (the pair is never read back). v2-30's fakes-level legs and the reason «runs on the pair» stays unmeasured (cry-fmziogna); `viola run --help` naming the flags is cry-4gddmrco's ask.

@history_item n=21 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — Built `viola adopt` with its refusal codes, the live-session refusal, and adopt joining the starts that hand a launch pair and read `CLAUDE_CONFIG_DIR`. One of the fleet verbs the zero-unlogged-panics reading covers and an adopt leg of v2-30.

@history_item n=22 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — Built `viola up` (selection rule, parents first, writes no state, exit codes 0/1/21, `boot-time-unread` and `not-live` process-exit details). cry-77isipm2's missing tests are for up's `not-live` outcome and `boot-time-unread` refusal (`src/cmd/up.rs`); the rows contract/viola-up-exit-codes/1 and contract/process-exit-detail/boot-time-unread state what they must assert.

@history_item n=23 marker=2026-11-29-console-floor-keys-and-a-named-up
**2026-11-29-console-floor-keys-and-a-named-up** — Made a named `up` take any gone instance whatever its heartbeat (rows decision/up-selection-rule, contract/cli-verbs/up). The current selection rule that new `up` tests must read.

@history_item n=24 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — Added the wrapper-only `child-exited` kind and made the one gone reader decide «exited» on it alone, an unnamed `up` leaving a self-exited child down (rows decision/one-gone-reader, contract/wrapper-event-appends/child-exited). The rule the up and console tests rest on.

@history_item n=25 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — Registered `viola console` (no `--json`, its own screen, console exit-1 refusals, `console` role log). The console is one of the surfaces the zero-unlogged-panics reading covers and the home of cry-77isipm2's untested paths.

@history_item n=26 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — Made the console's agents read ungated and named the console's mid-run strict-modes refusal the one exception to «a refused check writes no line» (rows decision/refused-check-writes-no-line, decision/strict-modes-check-before-log). Tests of the console's paths must respect this exception.

@history_item n=27 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — Added unicode-width for terminal column widths with the console's action keys. The verbs cry-77isipm2 says no test reads (a permission answered `n`, a plan answered `y`, the `busy` refusal; `src/console/mod.rs`).

@history_item n=28 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — Replaced up's own gone classification with the board read model's one gone reader shared with the console, its gone type carrying `cwd` (rows decision/one-gone-reader, decision/board-read-model-shape). New tests for up and the console must go through that one reader.

@history_item n=29 marker=2026-11-30T17-16-05Z-wrap
**2026-11-30T17-16-05Z-wrap** — The operator's «Ратифицировать всё» ended every PROVISIONAL mark standing at 46fae1f0 (one gone reader, unicode-width, the console exceptions, child-exited, the window record). The base this chunk starts from: no provisional mark stands in the masters.

@history_item n=30 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — Ratified the epoch's delegate marks (switch in place, switch CLI-only, compact window, hook connect deadline, up parents first, revive pair from record, lineage, model and effort, open, focus, adopt). Settles what v2-30/v2-31 rest on; only their real-CLI readings remain for the operator to rule.

@history_item n=31 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** — Added the `trust-record` relied row with Run F, verify's own trust record and the trust-writer code words (rows decision/trust-record-ledger-row, decision/verify-own-trust-record). cry-3aruqnl2: this row reads `pass` live on 2.1.325 only.

@history_item n=32 marker=2026-11-18-trust-record-row-read-live
**2026-11-18-trust-record-row-read-live** — Added `measured.first_screen` and `first_settle_ms` and the rig-only `--record-first-screens`. The no-start reads of what is stamped and recorded that the done test's «relied rows stamped» uses.

@history_item n=33 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — Made a verified start write the spawn folder's trust record (decision/run-start-order). The live reading of that start on 2.1.326/2.1.327 is still owed (cry-3aruqnl2).

@history_item n=34 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — Added `browser-tools-prompt`, the one relied row whose `absent` counts toward verified, and the `absent` step word (rows decision/browser-tools-prompt-ledger-row, decision/version-verified-all-relied-rows). cry-eqecli3c: its literal and the 24th row are read live on 2.1.325 only.

@history_item n=35 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** — Added the `cross-session-prefix` row and the print-mode sender `verify-sender` in Run B (rows decision/verify-child-set, decision/cross-session-prefix-ledger-row). cry-7jlshvj2: v2-33 proved live on 2.1.325 only.

@history_item n=36 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — Added the `identity-floor` relied row and `measured.env_probe`. Part of the relied-row set the done test counts against the stamped fixtures.

@history_item n=37 marker=2026-11-20-permissionrequest-question-answered
**2026-11-20-permissionrequest-question-answered** — Answered a question first raised by PermissionRequest through its own relied row and Run C probe (decision/permission-request-question-answered). One more relied row in the count; its strict-session residual stays unmeasured.

@history_item n=38 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — Added stdout-echo confirmation and the `local-command-echo` row probed by Run B's `/mcp disable viola-probe-absent` paste (decision/local-command-echo-probe). cry-kjnputld asks why that paste left no new `projects` entry on 2.1.328.

@history_item n=39 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — Added `local-command-context` and Run B's eighth paste (decision/local-command-context-probe). Another relied row the stamp count includes; widened verify's child set under a ratified probe.

@history_item n=40 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — Added Run B's one bounded `claude agents --json` read and the `agents-join` row, with `run::agents` reading under a 5 s kill. cry-knh33qy4: that read false-reds under a stalled host and owes a quiet/IO-throttled measurement, never a retry or a loosened bound.

@history_item n=41 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — Recorded verify's print-mode probe leaving an empty CLI project dir as an accepted residual beside Runs B–D's transcripts (decision/verify-transcripts-accepted-residual). Precedent for cry-khe2afuq and cry-kjnputld: which `projects` entries viola's probes leave is a known residual class, and nobody edits the operator's real config.

@history_item n=42 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — Named the SIGKILLed verify's leftover one-key trust record and marked the ExitPlanMode PermissionRequest arm unmeasured live. More of verify's named residuals the done-check's residual list carries forward.

@history_item n=43 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — Removed the budget gate and the `statusline-rate-limits` row, retired exit 11, and made a stamp holding a retired row verify on the relied rows alone (decision/mixed-version-tolerance). Explains why the done-check's «relied rows stamped» counts only the current relied set.

@history_item n=44 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — Removed the status-line interception and two status-line rows with every own-format `v` kept at 1. The other half of the row shrink behind cry-hgpcvcy7 (a 21-row 2.1.325 stamp reading unverified to this tree).

@history_item n=45 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — Added the start's automatic verify under `ledger/verify.lock`, never re-verifying a red version (rows decision/automatic-verify-attempt-lock, decision/run-start-order). Explains how a live home's stamps change and why a red stamp stays until re-verified by hand (cry-hgpcvcy7).

@history_item n=46 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — Relabelled a CLI-fired scheduled wake `harness` with the wheel kept. cry-7tv6tzc7: the dynamic scheduled-wake form was never fired live and a mouse-only prompt stays unmeasured.

@history_item n=47 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — Added the test-only `viola-live-rig` and `AGENT_RUN_RIG` and the rig's vt100 screen model. The rig whose `rig_rehearsal_reads_the_box_empty_after_x_and_del` red (cry-pwsitilr) stays unexplained; and the binary the scope's «no live start» boundary keeps idle.

@history_item n=48 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — Measured on Linux that real claude keeps a key typed right after a resize, so viola holds none (decision/human-key-never-held-behind-resize). The chunk cry-pwsitilr's hypothesis (the settle counts quiet from a byte received before the key) is carried from.

@history_item n=49 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** — Settled StopFailure as registered with no ledger row and no verify probe on one live reading (2.1.328, `server_error`). The `except` on the picked rows decision/capability-ledger and decision/cli-capability-ledger; the done test's relied-row count leaves StopFailure out by this ruling.

@history_item n=50 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — Read the 3600 s dialog-hold ceiling live and ruled it standing, ending a provisional mark first owed to "Version done-check". Precedent for closing a done-check carry by a recorded live reading taken in an earlier entry.

@history_item n=51 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — The 0.2.0 version census: no web or graphical frontend, the terminal fleet console the one view (matrix#v2-14), Windows and macOS gone. Defines the capability set this chunk reads «verified or deferred».

@history_item n=52 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — Built `UnreachableCause` and the `tests/cross_exit_causes.rs` exit-cause table, with the socket-dir code then owed. The table cry-a3aymvgi's frame-verb count and any new up/console exit test must stay consistent with.
