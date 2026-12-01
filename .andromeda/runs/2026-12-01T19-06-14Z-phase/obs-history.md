@history_item n=1 marker=2026-12-01-diagnostics-schema-for-adapters
**2026-12-01-diagnostics-schema-for-adapters** (6. Log Coverage, 1 of 2; amd-r2trh77r) — `~ contract/hook-decision-detail/fail-open-codes` gained `send-deadline`; `~ contract/hook-decision-detail/deadline` now reads "once connected the frame is written whatever the deadline left, which bounds only the reply wait"; `~ decision/unemittable-schema-words-removed` now says a closed word enters the schema only with its emitter. This is the landing the carry `cry-upsirxev` reopens. The 500 ms TOTAL bound changes what `send-deadline` means and how it relates to the 750 ms reply deadline. Any new word this chunk needs (for example a harness or agent-kind word) enters the schema only with its emitter.

@history_item n=2 marker=2026-12-01-diagnostics-schema-for-adapters
**2026-12-01-diagnostics-schema-for-adapters** (6. Log Coverage, 2 of 2; amd-aynaehgd) — `+ contract/hook-decision-detail/send-deadline`: "a spine or dialog hook whose frame write is cut at the send bound … a SessionEnd hook never reaches it, its frame too small to block". Today the row's "send bound" is the per-send `SO_SNDTIMEO` that the carry calls insufficient. The row must be re-read, and possibly re-worded, for a bound counted from the write's start. The operator ratified it (inputs#I8 «Подтверждаю все 14»).

@history_item n=3 marker=2026-12-01-diagnostics-schema-for-adapters
**2026-12-01-diagnostics-schema-for-adapters** (3. Harness Contract and 4. Span; amd-a5kb7xpx, amd-r45hvhcc) — `~ decision/diag-schema-matches-event-enum`: the event, process, parser and hook-decision detail enums must each equal the code's literals, asserted by a tests-owned check. `~ contract/dialog-spans/span-chain` dropped "on a thread of its own", because `request_until` carries `channel.request` on the calling thread. Constraints: any detail word the carry adds or moves has to stay equal across the schema and the code. A total-bound write that moves onto another thread or timer must not break the span-chain claim.

@history_item n=4 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** (6. Log Coverage and 3. Harness Contract; amd-wqwixwzm, amd-ctibdcru, amd-nulbff77) — `~ contract/hook-decision-detail/channel-unreachable` added the case where a spine or SessionEnd hook's frame meets a fault, an odd reply or a failed read: it fails open with no direct append. `+ contract/hook-decision-detail/deadline`: the spine and SessionEnd 750 ms deadline. `~ contract/corr-by-event/channel` and `~ contract/diagnostics-line/corr-on-channel-lines`: a Spine or SessionEnd hook.event is a request that carries its id as `corr`. These are the tier semantics the frame-write bound sits inside. The carry's witness and wording must keep the deadline and the channel-unreachable split, and keep no direct append.

@history_item n=5 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — Session-start became product record three, and the harness `boot` check of it was deferred. The hook's provisional 750 ms connect deadline sits below the tests-owned 1.0 s spine gate. This explains the old split of the boot readiness check, and the budget the 500 ms total send bound must fit under: send bound, then reply wait, all under `SPINE_DEADLINE`.

@history_item n=6 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — `~ decision/claude-env-strip`: every adapter's child loses every `CLAUDE*` name, and `claude_env_keep` is honoured for a claude child alone. This is the per-adapter precedent the boot `--agent` choice rests on. The fake stand-in program and any non-claude kind get the floor strip without the keep list, and the env fields stay names only.

@history_item n=7 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** (amd-ukkakjkk, amd-vyykzxnd) — `~ decision/launch-line-untraced`: the agent kind carried on the launch line reaches no process-log line, span or detail code. `~ decision/hook-lines-required`: a hook given an agent word outside the closed set writes neither hook line. Trap: a per-adapter readiness or status must read the kind from the snapshot or the launch line, never from the diagnostics. A test hook driven with a kind no code holds writes no hook lines.

@history_item n=8 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** — `+ decision/viola-agent-emits-no-telemetry`. The operator later ratified it (2026-12-01-agent-selection-and-kind, amd-6272n3oe and amd-dqz565h6, OF-3). The adapter crate emits nothing, so per-adapter readiness and status signals the harness reads must come from product surfaces (events, snapshot, list), not from new viola-agent instrumentation.

@history_item n=9 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** — In CI, verify runs only against the fake agent (`tests/cli_verify.rs`, harness `boot` step 4 unless `--unstamped`, `stamped_home`). The real-claude verify runs only through local `run --local-live`, refused under CI. The `boot` readiness stage `start_records` checks `events.ndjson` lines 1–3, with the missing code `<name>:events`. This is the direct precedent for "unstamped sessions" and the boot readiness this chunk makes per adapter. Rows: `decision/ci-verify-fake-agent-only` and `decision/real-cli-verify-never-in-ci`.

@history_item n=10 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** (amd-7tsldkoh) — This entry decided who owns the boot step-4 stamping and the boot line-3 readiness check. It made the hidden `hook --capture` arm uninstrumented by design (no `VIOLA_*`, no obs init, no hook lines). The fake stand-in, and any probe that runs the capture arm, write no role-file lines, so harness readiness cannot wait on hook lines from it.

@history_item n=11 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — `parse-rejected{ledger-stamps}` gained `strict-modes-failed`. An unreadable, malformed or refused stamps read is unverified (`cli_verified:false`). The five hyperfine hook rows run on an unstamped session. Rows: `decision/unreadable-ledger-is-unverified` and `contract/run-log-parse-rejected/ledger-stamps`. What a status promises for an unstamped session follows from this, `cli_verified:false` and its `parse-rejected` line included.

@history_item n=12 marker=2026-10-17-end-to-end-path-binary-and-harness-legs
**2026-10-17-end-to-end-path-binary-and-harness-legs** — `agent-run status` reads `state: degraded` when a booted instance's item is stale or absent. `status` runs `viola list` and derives its state from it (the test-plan §3 to obs-plan §3 bind). This is the standing reading behind `contract/agent-run-status/state-degraded`, which a per-adapter-kind status extends. Any change must move on both sides of the bind.

@history_item n=13 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** (amd-sa64rbtw) — No process logs a liveness transition: `run` touches the heartbeat every 1 s, the flip comes after more than 5 s, and readers expose `liveness` in `list --json` through `agent-run status` (`state: degraded`). Rows: heartbeat, `decision/heartbeat-file-not-logged` and `decision/gauges-from-harness-snapshots`. A per-adapter readiness must use the heartbeat and list, not a tick line.

@history_item n=14 marker=2026-10-06-local-command-and-paste-framing-rows
**2026-10-06-local-command-and-paste-framing-rows** — The fake-agent verify flag list in CI (`--screens --turn-stop --trusted-root … --dialogs --framing`) is bound to test-plan §3 boot step 4 and moves with it. If boot `--agent` or the fake stand-in changes boot step 4, the obs §4 CI bullet must move in the same pass.

@history_item n=15 marker=2026-10-05-dialog-rows-and-re-probe
**2026-10-05-dialog-rows-and-re-probe** — CI drives the fake agent's interactive runs, adding `--dialogs`. The capture arm, with `--answers`, prints one product-built decision body and stays otherwise uninstrumented. This is how the fake agent is driven in CI today; a fake stand-in on a test PATH has to stay compatible with it.

@history_item n=16 marker=2026-09-24-three-os-ci-headless-harness-skeleton
**2026-09-24-three-os-ci-headless-harness-skeleton** — `viola-e2e` alone carries its own `[lints.clippy]`. The fake agent is a `[[bin]]` of the root package, exempted by a crate-level `#![allow(clippy::print_stdout, clippy::print_stderr)]`. Row: `decision/no-print-macros` excepts viola-harness and the fake agent. A new fake stand-in program needs the same lint carve-out decision: as a root bin, or under `viola-e2e`.

@history_item n=17 marker=2026-10-02-epoch-2b-cleanup
**2026-10-02-epoch-2b-cleanup** — Neither harness `cleanup` nor a test home's drop deletes a home before G2, G4, the secret scan and the uploads; CI's `AGENT_RUN_KEEP_HOMES=1` keeps every home. Rows: `decision/homes-kept-until-gates-run` and `decision/test-homes-kept-until-gates`. The harness cleanup this chunk touches must keep that.

@history_item n=18 marker=2026-10-07-test-homes-off-the-contended-volume
**2026-10-07-test-homes-off-the-contended-volume** — On the dev host `target/e2e-home` is a link to tmpfs, and G2's `find` needs the trailing slash to descend it. A kept home's diagnostics are lost at a reboot. Trap for any new test home or test-PATH directory placed by boot: it must live under `target/e2e-home/` (rows `decision/test-homes-under-e2e-home` and `decision/test-homes-under-scan-root`).

@history_item n=19 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** (F4; amd-xejlprie) — The only home outside the scan root is `tests/chaos_feed_panic.rs`'s `TestHome::outside_scan()`. The founder named it a test-data carve-out. This is the precedent: a new home or PATH dir outside `target/e2e-home/` would be another carve-out, needing the same ruling.

@history_item n=20 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-p6sgo4de) — v1-47's secret-scan reading runs after each job's end-to-end run with `AGENT_RUN_KEEP_HOMES=1`. The 2026-11-01 wrap ratified it. Boot and cleanup changes in the harness must keep the scan's coverage of every booted home.

@history_item n=21 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** (amd-rc2od335) — G2 runs as `scripts/g2-zero-panics.sh` with one exact-path seam exemption. The perf rows are judged by `gate --require perf` on `perf-<hook>.json`. The carry's slow-steady-reader witness and any change to the hook's write path stay inside this gate. Rows: `decision/perf-job-runs-g2` and `decision/perf-budget-asserted-on-max`.

@history_item n=22 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (amd-qev33uff, amd-xazfoiei) — The timed hook path holds the server check before the first frame, under the same spine gate. The hook writes `hook-decision{detail:"server-verify-failed"}` at WARN with no frame. Row `decision/spine-hook-perf-gate`: "timed over every check a frame-writing hook makes before its first frame". The total send bound comes after these checks, inside the same budget.

@history_item n=23 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-w5oiucs6, amd-zcus5hhs, amd-zxm2sqyg) — Every hook arm but `--capture` runs the instance check before obs init, and a refused or absent instance writes nothing. The check is in the timed path; the perf gate passes vacuously unless the timed instance passes it (row `decision/hook-benchmark-on-passing-instance`). A replayed or absent snapshot fails open as `channel-unreachable` (row `contract/replayed-snapshot/live-fields`). The harness's per-adapter boot has to produce instances that pass these checks, or hook lines and perf readings go silent.

@history_item n=24 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (amd-zcfso7re, amd-z5xwucjh) — The hook's `connect` chain is `read_snapshot_or_replay`, `check_endpoint_dir`, `connect_by`, `peer_admitted`, `verify_server`. A refused socket dir writes one `hook-decision{socket-dir-refused}` (rows `contract/hook-decision/socket-dir-refused` and `contract/hook-decision-detail/socket-dir-refused`). Both checks are in the timed path, max 2.8 ms. This is the order before the frame write that the carry bounds.

@history_item n=25 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — The hook's `deadline_hit:true` is only its backstop at `DIALOG_HOLD_MAX + 5 s` (3605 s); the wrapper owns the expiry (row `contract/hook-decision/deadline-hit`). A dialog hook's frame write cut at the send bound is `send-deadline`, not `deadline_hit`. Keep the two apart when re-bounding the write.

@history_item n=26 marker=2026-11-27-epoch-5-cleanup
**2026-11-27-epoch-5-cleanup** — `~ decision/spine-hook-budget`: the spine deadline is 1.0 s, no longer provisional. The 2026-11-27T19-07-11Z-wrap ratified it standing. This is the hard ceiling the 500 ms total send bound and the 750 ms reply deadline must sit under.

@history_item n=27 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** (amd-f6sm2xg4, amd-6wgajan7) — A paste write bounded by a writer thread under `catch_unwind`, cut as `send-refused{paste-cut}` with no hook awaited. `+ decision/send-cut-mark-uninstrumented`. This is the precedent for a whole-write bound enforced by the product rather than the socket, and for keeping the cut mark uninstrumented apart from its one detail word.

@history_item n=28 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** — `corr` is required where §3 always defines it, null for an id-less `hook.event` and on a dialog `hook-invoked` before `dialog_id`. A `hook-decision` with `detail` may be null. Rows `contract/corr-by-event/hook` and `contract/process-log-line/corr`. A `send-deadline` hook-decision carries detail, so its `corr` may be null.

@history_item n=29 marker=2026-09-24-diagnostics-plane
**2026-09-24-diagnostics-plane** — The schema's default-deny is a top-level `unevaluatedProperties: false`, and `obs_event!` attaches no `corr` of its own (row `decision/schema-top-level-unevaluated-properties`). A new field or word for the carry or for per-adapter readings fails G4 unless it is named in the schema.

@history_item n=30 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (amd-vzibbx6o, amd-rg4iquwi, amd-2nptbhad, amd-2hfcr52l) — `~ decision/diag-schema-additive-only`, `~ decision/log-fields-additive-only` and `~ decision/obs-aligns-to-tests-log-format` were narrowed to "must not rename or remove a field the product still emits" (operator Q2, «Сузить правило»). A schema field or word may leave only with its emitter. This is the rule for retiring a word if the carry re-shapes send-deadline.

@history_item n=31 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-nh5gs6li, amd-7tvqnh5t, amd-a3dzas4e) — One CI leg, `ubuntu-latest`. The `logs` path names `scripts/agent-run.sh` alone; the `.ps1` twin is retired. The OS-gated census faults a `windows` or `macos` gate. `os` is closed to `linux` (row `contract/diag-line-schema/os`). The strip matches `CLAUDE*` exactly. `scripts/agent-run.sh` is the thin shim this chunk keeps, and any new test gating must pass the census.

@history_item n=32 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — Start order: `wheel{start}`, with `wheel{human-input}` too where trust keys pass through, before session-start. It is read from that start's own lines, because a reused name keeps earlier starts' lines at the head of events.ndjson. Trap: the boot readiness `start_records` reading events lines 1–3 is false for a reused name and for trust-key starts.

@history_item n=33 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — The start order gained a lineage line before session-start: `wheel`, `lineage`, `session-start`. `+ decision/lineage-line-untraced`. The operator ratified it on 2026-11-27. The boot readiness check of start records has to count this record, and it differs per start.

@history_item n=34 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — The start order gained a launch line (`wheel`, `lineage`, `launch`, `session-start`). `+ decision/launch-line-untraced`, now carrying the agent kind (n=7). There are seven config keys, and a refused value writes one `config-json malformed` line. The per-adapter boot readiness reads this order, and the launch line is where the booted kind is recorded.

@history_item n=35 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — `~ decision/claude-boundary-only-instrumentation`: the start's one trust-record line. `+ contract/start-trust-log/trust-record`: written only on a verified CLI. `~ decision/r8-strip-logged-as-names-only` and `~ decision/env-vars-not-configuration`: `CLAUDE_CONFIG_DIR` is read by the start. All were ratified on 2026-11-22. For unstamped sessions an unverified start writes no trust-record line, so a status or readiness must not expect one.

@history_item n=36 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (amd-6pluk4bc, amd-2whzt7ul, amd-m3r652po) — The trust-record line and the `CLAUDE_CONFIG_DIR` read exception were extended to adopt's start. The operator ratified them as his (W5). These are the current wording of `contract/start-trust-log/trust-record`, `decision/r8-strip-logged-as-names-only` and `decision/env-vars-not-configuration`, which any per-adapter start reading extends.

@history_item n=37 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** (amd-mupfskrf) — `~ decision/claude-internals-not-a-contract`: bundle strings, the MCP client's tool-call bound among them, are never read as a contract. The fake stand-in must not encode claude internals as harness truth.

@history_item n=38 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — Named exceptions on `decision/claude-internals-not-a-contract`, `decision/transcripts-not-a-contract` and `decision/deterministic-event-emission` / `decision/deterministic-emission`: a local command's echo confirmation is the transcript stdout tag count. These rows' exceptions are drawn tight. A per-adapter readiness reading screen or transcript content would need its own named exception (see also `decision/no-telemetry-from-screen-content`).

@history_item n=39 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (amd-isrnmfof, amd-u2v2pm5c) — `+ decision/standing-modal-reading-uninstrumented`. `~ contract/run-terminal-output/child-output`: a keyed start's automatic-verify lines and the verify child's own output reach the terminal before the child. A readiness wait per adapter adds no line, field or detail of its own for the screen reading.

@history_item n=40 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — `verify_new_cli` config key; `+ contract/diag-subject/auto-verify`; `+ contract/run-process-log/auto-verify-stop`. Ratified 2026-11-22. A start can stamp itself through a verify child. Unstamped harness sessions must keep `verify_new_cli` off, or the session stops being unstamped, and boot's readiness must expect the auto-verify pair.

@history_item n=41 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — `~ decision/env-names-only` covers the capture arm's env-names file and the verify stamp. `~ decision/identity-floor-always-stripped` covers the floor plus `NON_IDENTITY_HOOK_NAMES`. Ratified 2026-11-22. A fake stand-in on a test PATH sees the stripped env, and nothing it records may carry a value.

@history_item n=42 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — `process-start{claude-child}` gained `env_kept`. D-34: every stripped and kept name is logged and no value is read. This is the origin of `contract/claude-child-process-start/env-kept`, `env-stripped-count` and `env-stripped-known`, which hold for each adapter's child.

@history_item n=43 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (amd-fks5e7vs) — The `process-start` row: `pty_backend` reads `openpty` alone, and `sideload_fallback` is gone. This is the current form of `contract/run-process-log/process-start-claude-child` and `contract/diag-line-fields/process-start`.

@history_item n=44 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** (amd-vsf7jrp5, amd-kgupq5ps) — `~ contract/process-log/child-and-probe-lifecycle` added verify's print-mode sender. `~ contract/diag-line-fields/process-start` now names the subject by the enum, not a list. A new spawn, such as a fake stand-in launched under another kind, takes its subject from the closed enum: a new word needs its own row and the schema check (n=3).

@history_item n=45 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (amd-4ohqryia, amd-zigefsdw) — The terminal that `open` or `up` spawns gets a `process-start` alone. `~ decision/strict-modes-failure-lines` added up's home-tree refusal. These are the current wording of `contract/process-log/child-and-probe-lifecycle` and `decision/strict-modes-failure-lines`.

@history_item n=46 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-tnjfck73, amd-ykbpvuii) — Founder Direction 4 gives a distinct code per exit cause. The strict-modes carve-out (refused before any log, no line) is the root of `decision/distinct-detail-code-per-exit-cause`. A strict-modes failure has a line only in named places. Any refusal boot adds for an unknown `--agent` kind stays a harness-side cause, not a new product detail.

@history_item n=47 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — `run::agents::read_logged` writes the `agents-probe` pair. `oversize` became a `claude-agents-json` detail. This is the origin of the agents-probe readings behind `decision/agents-probe-parse-failure-unknown` and `decision/agents-probe-output-untrusted`. A per-kind status for a non-claude adapter has no claude agents read.

@history_item n=48 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** (amd-lqfol5pf) — `~ decision/parse-failures-surface-as-unknown` except: hyprctl oversize or malformed, and a StopFailure word outside the set reads `api-error`. The closed list of exceptions to unknown-plus-counter. A per-adapter parse adds to it only by a named exception.

@history_item n=49 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** (amd-b6657mge, amd-vflsty3z) — `~ decision/instrument-call-sites-not-os-internals` and `~ decision/os-apis-at-call-sites` added the hyprctl spawn, along with the first parse-failure exception. This is the precedent for a new external program being instrumented only at viola's call site.

@history_item n=50 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — `~ contract/diag-line-fields/hook-events` gives ten closed hook names (stop-failure). The founder ratified it on 2026-11-16 (2026-11-16T06-05-33-wrap). The hook-event set the carry's witness and the fake stand-in's hooks draw from.

@history_item n=51 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (amd-gd6hcmsy, amd-2pjhjvk3) — One capture arm remains. `~ decision/hook-latency-budget` drops its statusline except. `~ decision/hidden-capture-arms-uninstrumented` and `~ decision/hook-capture-arms-unlogged` keep `hook <event> --capture` alone and unlogged. The `--capture` exception in `decision/hook-lines-required` refers to this one arm.

@history_item n=52 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (amd-wfo7ogkh, amd-k6n2anto, amd-frnmhdpg, amd-6efu3ipl, amd-w5s5ntcs) — The process roles became five with `console` (`contract/diag-line/process`, `contract/log-line/process`, `decision/log-file-basenames-follow-tests`, `contract/diagnostics-files/paths`, `decision/zero-unlogged-panics`). `decision/distinct-detail-code-per-exit-cause` excepts console's terminal check. Ratified 2026-11-30. The schema's process enum is held equal to code (n=3), so the harness and any adapter add no role without both moving.

@history_item n=53 marker=2026-11-13-epoch-8-cleanup
**2026-11-13-epoch-8-cleanup** — The Cookie clauses left `decision/secrets-never-logged`, `decision/no-secrets-in-log-lines` and `decision/claude-env-and-cookie-never-logged`, and the scan's classes are now `CLAUDE*` values, the canary, 0600 and an unreadable file. This is the current never-log floor a fake stand-in's fixtures and boot's environment must respect.
