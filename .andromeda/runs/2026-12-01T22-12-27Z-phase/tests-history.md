@history_item n=1 marker=2026-12-01-harness-boot-per-adapter
**2026-12-01-harness-boot-per-adapter** — added `contract/harness-boot/agent` (`--agent` over the closed adapter set, default claude, only claude boots), `contract/session-json/agent` (a missing agent reads claude), reworded `decision/harness-boot-creates-stamps-and-starts` (stamps "where the booted adapter kind stamps") and `decision/harness-scoped-path` (stand-ins planted under every program name of the booted kind), and added `decision/hook-frame-bound-asserted-two-ways`. This is the seam's last step and HEAD's flip: the claude default's harness boot, stamping and PATH are what this chunk must prove read as before the seam.

@history_item n=2 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — `decision/r8-claude-env-strip` and `decision/child-env-strip` now keep `claude_env_keep` names "for a claude child alone"; added `decision/claude-floor-witnessed-at-unit-tier` (the floor and its join held at the unit tier under remove-the-guard controls, since only claude exists) and `decision/no-flags-adapter-refused-at-unit-tier`. The env strip is one of the claude behaviours that must read unchanged. Its parity is witnessed at the unit tier, not end to end.

@history_item n=3 marker=2026-12-01-diagnostics-schema-for-adapters
**2026-12-01-diagnostics-schema-for-adapters** — `decision/hook-connect-deadline` now says the deadline bounds the connect and the reply wait, not the frame's write, which is always made once connected. It is a seam-era change to the claude hook's timing that a "read as before" comparison must account for rather than flag as drift.

@history_item n=4 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** — spine and SessionEnd hooks now send `hook.event` as a request (`contract/log-event-corr/channel-request`), `decision/hook-connect-deadline` bounds the reply wait, and `decision/session-end-direct-append` makes no direct append once the request went out. These are deliberate behaviour changes inside the seam epoch. A clause comparing claude hook lines against the `9cebcc926` reading must expect them.

@history_item n=5 marker=2026-12-01-hook-and-readiness-seam
**2026-12-01-hook-and-readiness-seam** — added `decision/control-edit-still-compiles`: a remove-the-guard control over a fixed-size array moves its length with the line. Binds any census or parity control this chunk adds over the claude rows or relied-set arrays.

@history_item n=6 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — `contract/verify-output/step-line` and `contract/verify-output/summary-line` gained `absent` (browser-tools-prompt row alone), `decision/version-gate-needs-all-relied-rows` reads "counting" (pass, or absent on that one row), `contract/local-live-suite/pass` accepts one absent line, and `decision/ledger-row-verify-probe` names pass/absent/fail. "Every relied ledger row green" must take absent on browser-tools-prompt as counting, never as a red.

@history_item n=7 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — `decision/version-gate-needs-all-relied-rows` gained "a retired row it also holds changing nothing" (statusline-rate-limits retired). It also moved `contract/boot-readiness/events` and `contract/run-start-events/order`, and retired exit 11. Trap: a stamp holding retired row ids still verifies, so a ledger-and-stamp comparison must read the relied set, not every id a stamp holds.

@history_item n=8 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — the earlier version done-check: a live `viola verify` on unchanged 2.1.287 read `statusline-rate-limits` red (`23 pass  1 fail`) on the account's plan state, not the CLI. A live child fd reading was recorded as a local measurement, no suite. The always-admit survivor became the version's known limit (`decision/peer-admitted-survivor-known-limit`). Precedent: a live red can come from the account rather than the CLI, and a live reading is recorded as a measurement.

@history_item n=9 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — `LedgerRow::relied()` became all twenty-four rows on every build, and `STEPS_PASS`/`ROW_IDS`/`LEDGER_ROWS` became ungated literals. CI became one `ubuntu-latest` leg, and the OS-gate census flags a gate naming another OS. The relied-row literals a ledger comparison reads are single-OS, so a pre-seam reading has no per-OS split to reconcile.

@history_item n=10 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — `--local-live` passed alone runs no other suite. The live firing stamps the first `claude` on `PATH` because `verify` names no program. A route entry's live readings of a real session are that chunk's own local measurement, not a test layer. This matters directly here: PATH's `claude` reads 2.1.333, so a live verify would stamp that version, not the committed 2.1.328.

@history_item n=11 marker=2026-10-14-resume-and-compact-ledger-rows
**2026-10-14-resume-and-compact-ledger-rows** — the twenty-two-row live `--local-live` firing took six live starts and read `22 pass  0 fail`. The no-screen `verify_window_` case grew with Run E's settle and no kill moved. This is the measured live-start cost of one stamping verify, which P3 must weigh if 2.1.333 needs a stamp before the drive.

@history_item n=12 marker=2026-10-19-newer-claude-cli-rows
**2026-10-19-newer-claude-cli-rows** — a newer CLI (2.1.302) gained a long-turn screen, a second input-box literal and a full recorded set. CI replays and stamps that set, and `contract_ledger_probes` stamps it beside 2.1.287. This is the precedent for what a CLI newer than the committed sets costs. The committed sets end at 2.1.328 while PATH reads 2.1.333.

@history_item n=13 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — `decision/single-writer-state-files` now names the verify a keyed start runs as a stamps writer. A start on an unstamped CLI can run verify itself, which bears on whether the live drive on 2.1.333 is preceded by an automatic stamp and what it costs in live starts.

@history_item n=14 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — added `decision/run-start-verify-and-trust-after-bind` (automatic verify after the bind, then the trust record on a verified verdict) and `decision/live-rig-reads-compiled-shapes`. Restored the full except of `decision/no-child-screen-assertions`, `decision/never-parse-rendered-child-screen`, `decision/discipline-at-every-layer` and `decision/no-screen-parsing`. Widened `decision/readiness-gate-tested-by-refusals` to one delivered case, and added the fake-args file to `contract/fake-agent-cli/argv-only-options`. It also ratified Epoch 4's provisional marks. These rows bound how the live drive and any rig step may read the screen.

@history_item n=15 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — replaced the live-readings row with `decision/standing-live-rig`: one committed test-only rig, rehearsals in CI, live starts by hand under the founder's start cap, each ledgered, live arm refused under CI. It also changed `decision/real-claude-local-only`, the rig's screen-read excepts and `decision/no-blanket-approval-tests`, and added the fake agent's trust form. The scope's "one live drive at the operator's cap" and "every rig rehearsed up to its capped step" must go through this rig and its rules.

@history_item n=16 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** — added `decision/live-failing-reading-not-verification` (a failing live reading recorded as read, never as verification; a confounded one leaves the row unverified and its re-read owed), `decision/verify-under-test-owned-user-home` and `decision/no-verify-start-outside-test-home`. It also moved `contract/verify-stop/signal`. These govern what "green" and "a red start" mean for the live drive, and where any comparison's verify starts may run.

@history_item n=17 marker=2026-11-18-trust-record-row-read-live
**2026-11-18-trust-record-row-read-live** — `decision/record-only-at-zero-failing-rows` gained the rig-only first-screen exception on a failed recording verify, and the `verify_window_` kill moved to 80 s (`decision/verify-window-80s-kill`). Binds any live verify or record step of this chunk and the kill lines its verify-driven tests sit on.

@history_item n=18 marker=2026-11-18-the-2-1-325-recorded-fixture-set
**2026-11-18-the-2-1-325-recorded-fixture-set** — `decision/record-home-names-no-home` extended to the rig's record arm, which refuses a home-named scratch base (exit 3, uncounted) before any credentials read or ledger line. This entry recorded a new CLI fixture set. If 2.1.333 needs a recorded set or a stamp, the scratch and home placement the live question asks about must keep this rule.

@history_item n=19 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** — `decision/standing-live-rig` gained the SF arm's local-only contained-rehearsal except. The StopFailure exception was settled on one contained live reading (2.1.328, one error word), with nothing claimed for other words or versions. Precedent for scoping a live reading's claim to exactly what was read, as v3-03's clause four must be.

@history_item n=20 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — added `decision/kr-after-key-settle`, `decision/kr-late-redraw-not-dirty-box`, `decision/refusal-rehearsal-reads-own-effects` and `decision/kr-seams-rehearse-only`, and the KR except on `decision/key-after-resize-waits-for-size`. These are the claude-arm rig rules the scope lists among the default adapter's surfaces ("the live rig's claude arms"), which must rehearse unchanged.

@history_item n=21 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `decision/real-claude-local-only` widened to the gated live-reading scripts, and `decision/adopt-proven-live` was added (real adopt proven only by R5). `decision/session-live-read-fails-open` now covers adopt, and `decision/verify-driven-tests-20s-kill` gained the `verify_window_` except. `adopt` is in scope, and its real-CLI half is owed to a gated live reading, not to this chunk's suites.

@history_item n=22 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added `decision/live-rig-clean-start` (the stand-in takes the wrapper's leading arguments, the rig unsets inherited `VIOLA_*`, and board reads run with no claude on PATH). Also widened `contract/viola-list-json/items`, `decision/fake-agent-as-claude` and `decision/fakes-for-external-services`. The live drive must start clean of the firing session, the trap R2's red measured.

@history_item n=23 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — added `decision/live-rig-root-outside-repositories` and `decision/child-fd-table-read-after-launch-settles`, widened `decision/strict-modes-before-any-log`, and added `decision/stand-in-terminal-tree-teardown`. The live drive's root must sit outside every repository, and the claude child-fd guard reads the table only after the launch settles.

@history_item n=24 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — the precedent closest to this chunk, a live round proving the product after removals. It measured trust keys passing through the wrapper as a `wheel{human, human-input}` line before session-start (`contract/event-log/start-wheel-record`), and added `decision/start-lines-read-from-start-offset`. Any live-drive "green by named events" must allow that line and read a reused name's log from its own start offset.

@history_item n=25 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — a "baselines green" chunk. It moved `WITHIN` to 12 s and the mutants default kill to 15 s (`decision/root-wait-bound`, `decision/within-7s-wait-bound`, `decision/mutants-kill-below-cargo-mutants-timeout`) and added `decision/record-home-names-no-home`. These are the standing bounds a full-suite green reading runs under, and precedent for a chunk whose deliverable is a whole-suite green.

@history_item n=26 marker=2026-09-28-mutation-testing-to-the-epoch-boundary
**2026-09-28-mutation-testing-to-the-epoch-boundary** — mutation moved off the chunk to the epoch boundary and `run --mutants` became named-only. That is the basis of `decision/mutation-at-epoch-boundary` and `decision/mutation-not-a-ci-gate`. This chunk closes Epoch 1, yet the scope forbids a mutation run in this phase, so the epoch-boundary audit stays a separate step.

@history_item n=27 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** — specified `run --local-live` (`live-in-ci` refused, exit 2, before any build). It builds into `target/harness`, then runs one verify against the real `claude` through the runner seam. It also set the suite's closed failure codes and made stamps come only from verify against the fake agent. Basis of `decision/live-verify-never-in-ci`, `decision/local-live-runner-seam` and the local-live contract rows: the harness path for a live ledger reading.

@history_item n=28 marker=2026-10-13-owed-ledger-rows
**2026-10-13-owed-ledger-rows** — the relied set became `LedgerRow::relied()` with `[NN/MM]` lines at its length, and `contract_ledger_probes` lists each relied id once. Records a 21-row live firing with its census empty. This is the structure "every relied ledger row green" reads, and an earlier dated live stamp reading to set a before-and-after comparison against.

@history_item n=29 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — relied rows reached 24 (`local-command-compact`), Run B made five added pastes, and the framing set reached 2.1.287's 34 files. It set the no-framing and tag-turn summaries and the older-stamp oracle. These are the literals that fixed the current relied count and the per-set file counts a fixture-set comparison reads.

@history_item n=30 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** — added `decision/one-verify-stamp-per-build` (one stamp per pair of built binaries, keyed by hash, under a lock). It also made `decision/fresh-home-per-test` read a stamped home as a copy, and moved `decision/verify-driven-tests-20s-kill`'s why. "Every stamp green" in the suite is this per-build stamp from verify against the fake agent, not a live stamp.

@history_item n=31 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — added `decision/stamping-verify-passes-transcript`: without `--transcript`, Run B's echo probe is skipped and a relied row fails. It also moved `decision/local-command-post-condition`, `contract/send-result/unconfirmable` and `decision/local-command-unconfirmable`. Any stamping helper this chunk adds for a comparison must pass `--transcript` or its stamp will not hold every relied row.

@history_item n=32 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** — added `decision/stamping-verify-test-owned-runtime-dir` (verify reads `XDG_RUNTIME_DIR` once). It gave `decision/fixture-drift-byte-compare` and `decision/fake-agent-matches-recordings` the send-tool except, and narrowed the hygiene and scrubbed-fixtures rows to home, drive-letter and user-folder paths. A stamping verify under a clean environment needs its own runtime dir, and the drift contract's coverage carries that except.

@history_item n=33 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — the identity floor grew from 11 to 13 (`decision/r8-claude-env-strip`, `decision/claude-env-strip`, `decision/literal-test-oracles`). It added `decision/strip-control-oracle-keeps-guarded-names` and the `Env.recorded-1.json` fixture class. The claude env strip's literal oracle and its control are among the claude tests whose unchanged reading this chunk proves.

@history_item n=34 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — `decision/literal-test-oracles` gained the except that the relied-row count is read from the ledger's count constant, held by one literal pin. It also added `decision/boot-paths-declared-once` (the entry point and the shared start of run, revive and adopt). A census or parity check over relied rows must read the count that way. A change to either boot-path member changes the boot path.

@history_item n=35 marker=2026-11-27-epoch-5-cleanup
**2026-11-27-epoch-5-cleanup** — the `verify_window_` class's 80 s kill now covers verify-driven tests named on its filter line, and the 20 s except follows (`decision/verify-window-80s-kill`, `decision/verify-driven-tests-20s-kill`). It also added `decision/r2-refuses-before-anything-starts`. A new verify-driven census or parity test must be placed on the right kill line, and a gated live reading refuses an unfit desktop or scratch before any start.

@history_item n=36 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — `contract/boot-readiness/events` moved to four lines (wheel, lineage, launch, session-start) and `contract/run-start-events/order` gained the launch line. `contract/fake-agent-receipt/start` carries model and effort, and `decision/bounded-readers-keep-the-cap` added the default-pair reader. These are the current start-record shapes a claude drive's "green by named events" reads, which differ from a pre-Epoch reading by design.

@history_item n=37 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — added `decision/inherited-path-reads-census` and `decision/rig-rehearsal-stand-in-compositor`. Gave `decision/fresh-home-per-test` the shared stand-in compositor except, `decision/test-viola-drops-session-vars` its origin-word except, and `contract/run-start-events/order` the read-window line. A new test spawning viola or reading PATH joins these censuses, and rig rehearsals take the stand-in compositor.

@history_item n=38 marker=2026-11-17-booted-wrapper-does-not-outlive-its-test
**2026-11-17-booted-wrapper-does-not-outlive-its-test** — added `decision/no-untied-viola-spawn` (a census over root test sources proven on a planted positive) and `decision/tied-child-spawn-thread`, and tied in-test supervisors (`decision/supervisor-ordinary-child`). Any comparison test this chunk adds that spawns viola must be tied or it fails the census.

@history_item n=39 marker=2026-11-17-supply-chain-green-and-booted-tests-end
**2026-11-17-supply-chain-green-and-booted-tests-end** — added `decision/no-untied-harness-boot` (a viola-e2e census) and `decision/tied-verify-kill-witness`. Split the supervisor's kill into SIGKILL and verify's into SIGTERM, and widened the `decision/rstest-case-tables` except. A harness boot in a new viola-e2e comparison test must be tied, and a shared helper's table rule applies.

@history_item n=40 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — built the fake agent's agents files and the test-scoped PATH, plus the Agents fixture class, the agents property and fuzz target, and the `agents-join` relied row. That is the basis of `decision/agents-json-fallback-unknown`, `decision/agents-parser-fails-to-unknown` and `contract/harness-session-record/agents-mode`. The claude agents read is one relied row and one claude surface the chunk must read unchanged.

@history_item n=41 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — added `contract/viola-run-start/settings` (no `--settings`, no settings.json, user settings left byte- and mtime-equal). Narrowed `decision/plugin-rewritten-on-start` and `decision/hook-instance-check-before-config`, and removed the StatusLine fixture family. These are current claude start surfaces, and a pre-seam comparison must not expect status-line rows or fixtures.

@history_item n=42 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** — `contract/readiness-gate/gate-max-wait` now reads the box up on its own rule and prompt rows. Added `decision/screen-fixture-box-rows-as-literals` and the rmcp advisory ignore excepts (`decision/no-advisory-ignored`, `decision/no-ignored-advisories`). The readiness gate is part of every claude send that a live drive exercises.

@history_item n=43 marker=2026-11-20-permissionrequest-question-answered
**2026-11-20-permissionrequest-question-answered** — `contract/hook-decision-body/question`, `contract/hook-decision/question` and `decision/dialog-answer-mapping` gained the PermissionRequest route for a question first raised there. These dialog bodies are claude behaviours pinned by insta, and the parity proof must read them as they stand now.

@history_item n=44 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — `decision/send-refusal-order` gained the paste-cut rungs, and `contract/viola-send/paste-cut` and `contract/viola-send/during-a-blocked-paste` were added. Part of the current claude send behaviour the chunk proves unchanged across the seam.

@history_item n=45 marker=2026-11-16-scheduled-wake-count
**2026-11-16-scheduled-wake-count** — `contract/event-data/turn-ended` reached four keys with `scheduled_wakes`, and `contract/dialog-data/scheduled-wakes` was added. These are claude turn-end data shapes a live drive's turn-ended reading meets.

@history_item n=46 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — added `decision/fired-wake-keeps-wheel` and `decision/rig-no-key-read-from-keys-word`, and widened `decision/live-rig-hint-cell-reading`. A rig rehearsal reads no-key from its own keys word, not the fake-agent receipt, which binds any rehearsal this chunk runs before its live step.

@history_item n=47 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the master's text became rows, each verified against the code. That is the origin of every picked row's handle. The "relied: 45 kept · 12 cut" fates are the relied-guard baseline a "every claude test green" census can name.
