@history_item n=1 marker=2026-12-01-diagnostics-schema-for-adapters
**2026-12-01-diagnostics-schema-for-adapters** (amd-stuzs5uk) — `~ decision/hook-connect-deadline`: the 750 ms deadline bounds the connect and the reply wait after the append, "not its frame's write, always made once connected". This is the row the Part 1 carry reopens. The 500 ms `SEND_DEADLINE` (SO_SNDTIMEO) built at that chunk caps each blocked send, not the write in total. This chunk's TOTAL write bound must restate the row again, beside `contract/viola-hook/deadline` and `decision/hook-deadline-timing`.

@history_item n=2 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** (amd-shpxp2rn, amd-gsejrpdj, amd-55k67klj) — Spine and SessionEnd hooks now send `hook.event` as a request and wait for the wrapper's reply under the one deadline. The Activity tier still awaits no reply. A SessionEnd whose request went out makes no direct append, whether its reply came late, as a fault or in another shape. `channel-request` corr carries the request id. Each of these is a constraint on how a write cut at the send bound must read: `send-deadline`, then fail open.

@history_item n=3 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** — Named `viola_core::SPINE_DEADLINE` (1.0 s) as the perf gate's one source. The hook's `CONNECT_DEADLINE` (750 ms) is asserted below it (`decision/spine-deadline-single-source`, `decision/hook-deadline-timing`). The new total write bound must sit inside this budget, and the gate reads the product constant, never a literal.

@history_item n=4 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — Built `run --perf` over one `PerfSession` with synthetic payloads and the hyperfine max gate (`decision/hook-deadlines-gated-by-hyperfine`, `decision/perf-real-hook-path`). Landed the forced-panic fail-open case on the real binary. These are the precedents for timing a hook through the real channel path. Any change to the frame write is timed there.

@history_item n=5 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** (amd-7m34ynih) — Perf moved to five rows on ONE UNSTAMPED session (`stamp: false`), so `pre-tool-use` times the unverified-CLI path (`contract/perf-budgets/pre-tool-use`). This is the standing harness use of an unstamped session, which the "unstamped sessions" clause of this entry must keep working.

@history_item n=6 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — Several precedents:
- (amd-umfgzpfz) The latest perf reading puts the socket-dir check and the euid decision in the timed hook path: max 2.8 ms under `SPINE_DEADLINE`.
- (amd-n6sbx22x) A test placing an endpoint in a temp dir must make it through `create_private_dir`, never a bare `tempfile::tempdir()`. This is a trap for a slow-steady-reader test server.
- (amd-tjwwgl52) `cleanup`'s `endpoint_gone` on Unix reads a refused connect or an absent path, and the leftover socket file is not removed (`contract/harness-cleanup/endpoint-gone`).

@history_item n=7 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (amd-ecjzx2kw, amd-hwmom55r) — The hook fail-open matrices (`hook_fails_open_silently_within_the_spine_bound`, `hook_dialog_tier_fails_open_silently`) gained impostor rows. Each row exits 0 with empty streams under the 1.0 s `Instant` bound, and a test-owned `viola_channel::Server::bind` listener stands in as a fake server. This is the precedent and the home for a slow-reader server case at the hook boundary (`decision/hook-fails-open`, `decision/fail-open-spine-bound-at-unit-speed`).

@history_item n=8 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-3fwhzts6) — Trap: a remove-the-guard witness whose neutralised guard lets a product process start must be bounded by `WITHIN` through `tests/support/cli.rs` `Running`. An unbounded one hung 27 minutes under nextest's default profile. This applies to the slow-reader red witness of Part 1 (`decision/no-test-retries-or-sleeps`).

@history_item n=9 marker=2026-12-01-hook-and-readiness-seam
**2026-12-01-hook-and-readiness-seam** — `+ decision/control-edit-still-compiles`: a control over a fixed-size array moves its length with the line, and the adapter's mappings take a wildcard arm. The per-adapter readiness seam this chunk's harness readiness and status rest on came from this chunk.

@history_item n=10 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — Changes:
- `~ decision/r8-claude-env-strip` and `~ decision/child-env-strip`: `claude_env_keep` now holds for a claude child alone.
- `+ decision/claude-floor-witnessed-at-unit-tier` and `+ decision/no-flags-adapter-refused-at-unit-tier`: a branch that no existing adapter kind can reach is held at the unit tier.

This is the direct precedent for how `--agent` naming a kind with no code is tested.

@history_item n=11 marker=2026-10-17-end-to-end-path-binary-and-harness-legs
**2026-10-17-end-to-end-path-binary-and-harness-legs** (amd-hwlpuxvg, amd-qqdv5cf3) — Changes:
- Built `boot --agents-mode` (written 0600 after step 4, before `supervise.json`, recorded as `agents_mode` in both session records; sets no env var).
- Built `harness_session` as a plain function and drop guard.
- `status` now runs `viola list --json` from `supervise.json`'s bin dir on the session PATH, bridge env removed, read through `take(MAX_FRAME + 1)`. It defines `ready` / `degraded` / `down` and `list-exit-<code>` / `list-exit-none`.
- `run --e2e` was built, retiring the unbuilt-selector example.

This is the template for adding `--agent` and a per-kind status reading (`contract/harness-boot/agents-mode`, `contract/status-state/*`, `decision/status-bounded-read`, `decision/unbuilt-surface-is-usage-error`).

@history_item n=12 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (amd-pqgjdskb) — `harness_session` takes `stamp: !opts.unstamped`, with `SessionOptions::unstamped` default false as the in-test form of `boot --unstamped`. This is the existing unstamped-session mechanism that the "unstamped sessions" clause extends.

@history_item n=13 marker=2026-10-27-pinned-copy-race-and-reproducible-builds
**2026-10-27-pinned-copy-race-and-reproducible-builds** (amd-s55bzyop) — Path 7's MCP leg boots the default `overseer` + `builder` pair unstamped (`SessionOptions { unstamped: true, .. }`). It is green on CI and witnesses two first starts on one fresh unstamped home. A standing consumer of unstamped boot (`contract/harness-boot/default-instances`).

@history_item n=14 marker=2026-09-24-three-os-ci-headless-harness-skeleton
**2026-09-24-three-os-ci-headless-harness-skeleton** (amd-3exwef4p) — Origin of the harness grammar:
- The supervisor is an ordinary child.
- Interim readiness reads `process-start` lines.
- A usage error carries `reason:"usage"` + `detail`, and an unbuilt selector is a usage error.
- `{"v","cmd","ok",…}` key order comes from serde_json `preserve_order`.
- New closed values need a Decisions Log record.

These hold the new `--agent` flag, its reasons and its document (`decision/unbuilt-surface-is-usage-error`, `contract/harness-stdout/document`, `decision/closed-enums-need-decisions-log`).

@history_item n=15 marker=2026-10-03-mutation-scoring-completion
**2026-10-03-mutation-scoring-completion** (amd-jqoguq3z) — Precedent: closed-enum changes to harness reasons, details and stages were recorded in the amendment in place of a Decisions Log entry. This applies to any new boot reason or usage detail `--agent` adds (`decision/closed-enums-need-decisions-log`).

@history_item n=16 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** — Made readiness staged: `process-start` lines, then the snapshot (`pid`, `started_at`, `child_pid`), then a heartbeat under 5 s. Each stage has its own `missing` code. Liveness was classified by a pure `classify(beat_age, same_process)`. This is the base of `contract/boot-readiness/*` and `decision/heartbeat-staleness-pure-classifier`, which a per-kind readiness re-reads.

@history_item n=17 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** — `boot` began requiring the snapshot `endpoint` (missing `<name>:endpoint`), and `cleanup` began reporting `endpoint_gone`. It fixed the channel corr rules and the oversize-frame close readings, and named `tests/support/ndjson.rs` as the one complete-lines reader (`decision/complete-lines-reader`, `contract/wrapper-channel/max-frame`).

@history_item n=18 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** — Changes:
- (amd-e4lqodj7) The stamped root seam: `stamped` holds only on exit 0 and a last line `stamped <ver>  <n> pass  0 fail`.
- (amd-e4lqodj7) `Wrapper::stop` waits for the endpoint to be unconnectable.
- (amd-e4lqodj7) `boot` readiness checks the `events.ndjson` start lines.
- (amd-npoy5txr) `run --local-live` refuses `live-in-ci` under CI before any build, and runs through the runner seam.

Rows that cover this: `contract/viola-verify/stamped-line`, `decision/verify-sole-stamp-writer`, `decision/live-verify-never-in-ci`, `decision/local-live-runner-seam`.

@history_item n=19 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (amd-c5n5bfiq) — `~ contract/boot-readiness/events`: lines 1–4 are wheel, lineage, launch and session-start. This is the latest Claude-shaped readiness record set, which "readiness per adapter kind" must keep or branch. Earlier steps of this row: 2026-11-14-budget-gate-removed (lines 1–2) and 2026-11-22-lineage-registry (lines 1–3).

@history_item n=20 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (amd-k26auyso) — Boot readiness moved to 3 lines, and `+ decision/supervisor-spawn-strips-bridge-env` was added: the supervisor's wrapper spawn removes the inherited `VIOLA_NAME` / `VIOLA_DIR` / `VIOLA_BIN` (guard `harness_session_boots_reports_logs_and_tears_down`). A new spawn path per adapter must keep the strip.

@history_item n=21 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (amd-kfavz72o) — `~ contract/boot-readiness/events` to lines 1–2, and the status document lost `budget` / `budget_paused` (`contract/agent-run-status-polled-fields/*`). This shows readiness and status rows moving together with the product's start records.

@history_item n=22 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (amd-4w6fpvv4) — `− contract/harness-boot/statusline-echo`: the boot flag and its planted source were removed. Boot's flag set is now `--agents-mode`, `--unstamped`, `--instance`, `--session` and the others the key file names.

@history_item n=23 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** (amd-amvotjij) — Set the `status` shape to `{v, cmd, ok, state, pid, uptime_ms, last_error, list, instances}`. Set the session record to `{v, session, home, instances, supervisor_pid, supervisor_started_at}`, which still parses older records because the harness has no `deny_unknown_fields` (`decision/harness-records-tolerate-unknown-fields`). It also set the `cleanup` document. A new `agent` field in the record must keep older records parsing.

@history_item n=24 marker=2026-10-16T14-58-10-wrap
**2026-10-16T14-58-10-wrap** — Changes:
- The status shape is `viola list --json` alone, with the item and `skipped` shapes taken from the list contract (`decision/status-shape-ownership`).
- `cleanup` has no UI step.
- The leftover nulls (`pid`, `uptime_ms`) stand (`contract/status-document/pid`, `contract/status-document/uptime-ms`).

@history_item n=25 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — The session record reads "an older record lacking `agents_mode` still parses" (`contract/harness-session-record/agents-mode`). This is the precedent for adding an adapter field to `session.json` / `supervise.json` with a serde default.

@history_item n=26 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** (amd-c4x5jj55) — `viola-fake-agent` was placed as `claude` in a test-scoped bin dir (`claude_bin`, `claude_in`, `empty_bin`), answering from files beside its exe with no env var. Every test-started `list` / `revive` runs under a test-scoped PATH, and `boot --agents-mode` writes that file. This is the origin of the "fake stand-in program on a test PATH" pattern (`decision/agents-stub-from-files-no-env`, `decision/fake-agent-on-test-path`).

@history_item n=27 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-n33ar24f) — `scripts/agent-run.sh` is the one thin shim (`decision/harness-logic-in-rust`). `boot` makes the home 0700 and copies the fake agent as `bin/claude` (no `.exe`). This is the scope's "agent-run.sh unchanged contract" and the current form of the boot-side stand-in plant (`decision/harness-scoped-path`).

@history_item n=28 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — The fake agent also stands as `hyprctl` by its own file name (mode from a file beside its exe), and `~ decision/ci-never-real-claude` now reads "or the real hyprctl". This is the precedent for one fake binary taking a new external-program persona selected by file name (`decision/fakes-for-external-services`, `contract/fake-agent-cli/argv-only-options`).

@history_item n=29 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — The fake agent stands as `foot`, the terminal stand-in (`~ decision/fake-agent-on-test-path`, `~ decision/fake-agent-as-claude`, `~ decision/fakes-for-external-services`). This is the latest widening of the stand-in personas that a new "fake stand-in program on a test PATH" would join.

@history_item n=30 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** (amd-2rhnl4jm) — `~ contract/fake-agent-cli/argv-only-options`: standing as `hyprctl` or as `foot`, the fake agent reads its mode from a file beside its exe. This is the current text a new persona must extend.

@history_item n=31 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — Changes:
- (amd-zt4mirze, amd-ufypq5a6) The fake agent reads a fake-args file beside its exe ahead of argv, argv winning, never the env. This is the mechanism by which per-instance `fake_args` reach a planted stand-in (`contract/harness-session-record/instances`).
- (amd-obvdblbu) `~ decision/human-never-blocked` gained the start's verify window exception.

@history_item n=32 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — Rows for stand-in programs on a test PATH:
- `+ decision/inherited-path-reads-census`: every inherited-PATH read under the tests is a census row, and a new unlisted read fails.
- `~ decision/fresh-home-per-test` except: one shared stand-in compositor directory under `CARGO_TARGET_TMPDIR` goes first on every child PATH.
- `+ decision/unit-start-read-seam-in-code`.

These directly bind a new stand-in program on a test PATH.

@history_item n=33 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (amd-akcdh6jz) — `~ decision/tests-never-read-host-sessions`: every start of a verb that reads the claude agents list runs with PATH set to one bin dir alone. The fake agent is planted as `claude` only by shared code: two test-support helpers and the e2e harness boot. A new plant site must be one of these.

@history_item n=34 marker=2026-11-17-booted-wrapper-does-not-outlive-its-test
**2026-11-17-booted-wrapper-does-not-outlive-its-test** — Changes:
- `~ decision/supervisor-ordinary-child`: the CLI boot leaves the supervisor untied, while an in-test session ties it to the test thread.
- `+ decision/tied-child-spawn-thread` and `+ decision/no-untied-viola-spawn`.

Any new spawn in boot or supervise must keep the tie.

@history_item n=35 marker=2026-11-17-supply-chain-green-and-booted-tests-end
**2026-11-17-supply-chain-green-and-booted-tests-end** — Changes:
- The supervisor is tied by parent-death SIGKILL and its stamping verify by SIGTERM.
- `+ decision/no-untied-harness-boot`, with a census proven on a planted positive.
- `+ decision/tied-verify-kill-witness`.

The rules for any per-adapter boot path in viola-e2e.

@history_item n=36 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — Changes:
- `+ decision/harness-abort-wait-below-ci-kill`: after a failed readiness, boot waits at most 15 s for its abort, so a stuck boot ends below the 20 s ci kill of the harness lifecycle binary.
- The `verify_window_` 80 s class widened.

A per-kind readiness wait must stay inside these bounds (`contract/harness-boot/timeout`, `decision/boot-deadline-not-a-budget`).

@history_item n=37 marker=2026-09-24-observability-gates
**2026-09-24-observability-gates** — The root `booted_wrapper` readiness was made exit-aware and bounded below harness `boot`, which keeps its 20 s. These boot deadlines were fixed by cause and by value, the origin of `contract/harness-boot/timeout` and `decision/boot-deadline-not-a-budget`.

@history_item n=38 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** (amd-2iuivqew) — The harness test `verify_window_boot_with_an_unknown_cli_version_is_verify_failed` joined the `verify_window_` class by name (its 4× gate wait sits above the package's 30 s kill). This is the existing `verify-failed` boot witness (`contract/harness-boot-reason/verify-failed`) a per-adapter boot must keep under its kill.

@history_item n=39 marker=2026-11-27-epoch-5-cleanup
**2026-11-27-epoch-5-cleanup** (amd-ldwkn66l) — `~ decision/verify-window-80s-kill` and `~ decision/verify-driven-tests-20s-kill`: verify-driven tests named on the class's filter line take 80 s. A new boot test that stamps through verify goes on one of these kill lines by name.

@history_item n=40 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** — `+ decision/one-verify-stamp-per-build`: stamped homes copy one stamp per build, taken under a lock. `~ decision/fresh-home-per-test`: a stamped home is a copy, never a link. `~ decision/verify-driven-tests-20s-kill` why. An unstamped session takes no stamp; a stamped one must keep the shared-stamp rule.

@history_item n=41 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** (amd-5m6sscbm) — `+ decision/stamping-verify-passes-transcript`: the harness boot's stamping verify passes `--transcript` beside `--framing`. A convention every stamping helper must keep. It binds only the stamped (claude) arm of a per-adapter boot.

@history_item n=42 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** (amd-3hj4t24n) — `+ decision/stamping-verify-test-owned-runtime-dir`: every harness verify that stamps gets a short owner-only runtime dir. A further stamping-arm constraint the boot keeps.

@history_item n=43 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** — `+ decision/verify-under-test-owned-user-home` and `+ decision/no-verify-start-outside-test-home`: a census holds every test-started verify start tied to a test-owned home. The harness boot's stamping verify is a member.

@history_item n=44 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (amd-qynxzky5) — `+ decision/harness-wrappers-under-session-user-home` and `+ decision/run-under-test-owned-user-home`: a stamped session's supervised wrappers run under a session user home seeded empty, because the start's trust step writes the Claude config. A per-kind boot must decide whether a non-claude kind still needs it.

@history_item n=45 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — Boot step 4 runs verify against the fake agent with `--screens --turn-stop --trusted-root`, and `supervise` passes `--screens --trusted-root <cwd>` (`decision/wrapper-boots-pass-trusted-screens`). These are the Claude-specific stamping arguments boot hardcodes today.

@history_item n=46 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** (amd-zlzmc2mh) — `~ contract/local-live-suite/pass`: `absent` is accepted on the browser-tools-prompt row alone. `~ decision/version-gate-needs-all-relied-rows` counts "counting" rows. This is what boot's `verify-failed` reads as stamped (`contract/viola-verify/stamped-line`).

@history_item n=47 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (amd-wxxquupj) — `~ decision/single-writer-state-files`: only verify writes `stamps.json`, the verify a keyed start runs included. An unstamped harness session must still never write stamps (`decision/stamps-written-only-by-verify`, `decision/stamps-only-from-verify`).

@history_item n=48 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** (amd-itkflyfh, amd-k45nrzue) — `~ decision/killed-wrapper-endpoint-wait`: a killed wrapper's pid reading gone is not the endpoint gone, so wait until the endpoint's holder is gone. The fake agent's exit triggers gain `--session-end-on-term`. Both bind cleanup's checks after a per-kind boot (`contract/cleanup-document/*`).

@history_item n=49 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — `supervise` owns an outer PTY per instance, and cleanup re-presses Ctrl-C every 500 ms (`decision/cleanup-ctrl-c-repeated-until-exit`). This is the stop path a non-claude stand-in child must answer, or be force-killed after 10 s.

@history_item n=50 marker=2026-09-24-fake-agent-and-test-data-fixtures
**2026-09-24-fake-agent-and-test-data-fixtures** (amd-gotsfh2z) — `boot` passes the parent `--fixtures <root>/fixtures/claude`, and the fake agent joins `<cli-version>`. Claude-specific fixture plumbing in boot that a per-adapter boot keeps or branches.

@history_item n=51 marker=2026-10-07-test-homes-off-the-contended-volume
**2026-10-07-test-homes-off-the-contended-volume** — `boot` step 2 prepares `target/e2e-home` through `Workspace::ensure_e2e_home`, and a refused base reads `build-failed` with no reason added. 2026-10-20-epoch-5-cleanup added the headroom floor, also read as `build-failed`. This is the boot reason set (`contract/harness-boot-reason/*`) a new failure must fit or extend by decision.

@history_item n=52 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — `WITHIN` moved to 12 s, the mutants default kill to 15 s, and `~ decision/mutants-kill-below-cargo-mutants-timeout`. These are the bounds every new in-test wait sits under: the slow-reader witness and per-kind readiness waits.

@history_item n=53 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — `+ decision/start-lines-read-from-start-offset`: a start's lines are read from its own offset, never line 1, since a reused name keeps earlier lines. This binds a per-kind readiness that reads events.

@history_item n=54 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — `~ decision/real-claude-local-only` names the standing rig's live starts. 2026-11-24-viola-adopt added the gated live-reading scripts. The scope bars any real `claude` / `agy` / `pi` / `hermes` start and any live rig arm, so every witness stays on the fake.

@history_item n=55 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — `~ decision/r8-claude-env-strip`, `~ decision/claude-env-strip` and `~ decision/literal-test-oracles`: the floor is named without a count, and expected names are literals in the test. This binds any env oracle over a per-adapter child.
