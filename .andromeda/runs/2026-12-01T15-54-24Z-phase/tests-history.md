@history_item n=1 marker=2026-09-24-observability-gates
**2026-09-24-observability-gates** (amd-puxntbrv) — declared the internal `schema-check` and `secret-scan` subcommands with their output shapes, reasons and closed class enum (G4 is `schema-check`), and the scan-gated `diag-`/`harness-`/`junit-` uploads. These are the harness rows this chunk rests on (`contract/schema-check-output/*`, `contract/schema-check-reason/*`, `contract/ci-artifacts/diag`, `decision/artifacts-behind-secret-scan`). Any new diag-line enum word passes through G4 on the CI homes.

@history_item n=2 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** (amd-dvo6fdgz) — Log format: `diag-line.v1.json` requires `corr` exactly on the listed lines, and `channel-*` corr is null for an id-less `hook.event`. It also named `tests/support/ndjson.rs` the one complete-lines reader. This is the precedent for schema rules kept in step with the event rules (`decision/diag-line-schema-requires-corr`, `contract/log-line/null-encoding`, `decision/complete-lines-reader`). New words must keep the corr-required set exact.

@history_item n=3 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** (amd-npoy5txr) — added suite `local-live`, reason `live-in-ci` and the boot readiness missing codes (`<name>:events`), "a new closed value takes a Decisions Log entry". This is the precedent for `decision/closed-enums-need-decisions-log`, `contract/run-suite/local-live` and `contract/boot-readiness-missing/child-process-start`.

@history_item n=4 marker=2026-09-29-t15-07-57-wrap
**2026-09-29-t15-07-57-wrap** (amd-kzcr3v77) — the test-plan Decisions Log moved verbatim to `test-plan-amendments-archive.md` and its in-force items moved into the body. Trap: the scope says vocabulary enters "through Decisions Log entries", but test-plan keeps no live Decisions Log. Owners (obs-plan, architecture) and this amendment history carry the record (see `decision/closed-enums-need-decisions-log`, `decision/harness-log-fields-owned-by-test-plan`).

@history_item n=5 marker=2026-10-03-mutation-scoring-completion
**2026-10-03-mutation-scoring-completion** (amd-jqoguq3z) — closed-enum changes to `pre-push` were "recorded here in place of a Decisions Log entry". This is the precedent for how a closed-value change is logged in test-plan once the Decisions Log has left the body.

@history_item n=6 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** (amd-btx2rfv5) — `tests/chaos_feed_panic.rs` boots a `viola-chaos-*` home outside G2, G4 and the secret scan, and asserts its own `parse-rejected{vt100-feed, panicked}` line. This is the source of `decision/ci-homes-kept-until-gates`' except, and an existing `parser` word with a self-asserted schema check outside G4.

@history_item n=7 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** (amd-hlgfwft6) — the torn append as landed: the reader counts three names (`three_counts`), the appender heals (`torn_tail`) and writes one `state-recovered` line per heal. Because a local run removes its homes, the case holds that line to the diag-line schema itself. This is the source of `decision/defensive-log-reader`, `decision/torn-tail-healed-by-append` and `decision/torn-append-healed`, and the in-test schema check pattern beside G4.

@history_item n=8 marker=2026-10-10-session-links
**2026-10-10-session-links** (amd-tgf2f6sm) — `state_events.rs` round-trips the kinds by the rule "the length of `EventKind::ALL`", and an unknown kind is counted and not returned. This is the counted-by-rule precedent the event-enum↔schema equality test should mirror (no literal count), behind `decision/tolerant-event-reader` and `decision/unknown-events-counted-skipped`.

@history_item n=9 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** (amd-6grdlnwe) — `dialog-expired` joined: `EventKind::ALL` 16 and `WAIT_WAKE` 6, both "rule:" counts, held at viola-core and on-disk. This is the last event-kind addition with its wake-set reading (`contract/wait/wake-kinds`), and the template for adding an enum word with its tiers.

@history_item n=10 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** (amd-i6teogfx, amd-itkflyfh, amd-6mvkog3v) — the log-only `child-exited` kind joined outside the wake set (`contract/viola-wait/non-waking-records`). A killed wrapper's pid reading gone is not its endpoint gone (`decision/killed-wrapper-endpoint-wait`). Events read after a stop must keep the test home (`decision/events-read-after-stop-keeps-the-home`). This is the most recent event-enum widening.

@history_item n=11 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** (amd-yhvvmkub) — a harness-origin `prompt-submitted` never wakes a parked wait, which shaped `contract/viola-wait/non-waking-records`.

@history_item n=12 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** (amd-bqkz2mrf) — the `ui` process and the four web events left the closed obs vocabulary with their emitter (`process` became `run|hook|mcp|cli`). The key was kept equal to obs-plan §3's copy in the same pass. This is the direct precedent for `decision/unemittable-schema-words-removed` and for test-plan Log format moving with obs-plan (`contract/log-line/process`, `contract/log-streams/event-stream`).

@history_item n=13 marker=2026-10-16T14-58-10-wrap
**2026-10-16T14-58-10-wrap** (amd-gzxcxwvf) — the GUI closed obs vocabulary (`ui` process, `ui-<port>`, `http-request`, `sse-*`) was first kept and "marked reserved: no emitter". The next chunk then removed it. This is a trap: reserving a word with no emitter was undone, which bears on adding an adapter word ahead of its emitter.

@history_item n=14 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-uvcoizuv) — `batch-script-child` "left the closed words with its emitter", on the overseer's answer. This is a second precedent that a closed word with no emitter leaves the schema.

@history_item n=15 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-e7zvymxm) — `unclean-fixture` was made a member of the `process-exit` `detail` enum in `schemas/diag-line.v1.json` together with its emitter and witnesses. This is the precedent for a new closed schema word landing with its writer and case.

@history_item n=16 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-ztu6cp6i) — the schema closed `channel-response`'s `detail` from any string to three words, held by `link_verbs_log_the_channel_pair_and_no_names` and the schema. This is the precedent for narrowing a schema field to a closed set with a test pinning it.

@history_item n=17 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-btzw2oby) — `viola mcp` exits 1, both streams empty, with one `parse-rejected{parser:"mcp-stdin", detail:"oversize", count:1}` line at a line past `MAX_FRAME` before `initialize`. This is the source of `contract/viola-mcp-exit/oversize-before-initialize` and `contract/mcp-stdin/oversize-before-initialize`, and an existing `parser` word the enum must keep.

@history_item n=18 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (amd-3feqch4b) — `CappedLines` on `viola mcp` stdin. A line past `MAX_FRAME` ends the session with one `parse-rejected{mcp-stdin, oversize}` WARN line, valid against `schemas/diag-line.v1.json`. This is the source of `contract/mcp-stdin/oversize-line` and the precedent for a parser word witnessed against the schema in an E2E case.

@history_item n=19 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (amd-kjinpspo, amd-rtbhloai) — the last new process role: `console` joined `decision/structured-json-process-logs`, `contract/log-line/process` and `decision/process-logs-via-tracing-subscriber` (own role file `console.ndjson`). This landed PROVISIONAL on the delegate. It is the exact template for this chunk's new process role across these three rows.

@history_item n=20 marker=2026-11-30T17-16-05Z-wrap
**2026-11-30T17-16-05Z-wrap** (amd-whqszztg, amd-qsejcqvn) — ratified the console-scaffold role additions. The three process-list rows now stand on the operator's own word, so the role addition is a precedent with no PROVISIONAL mark left.

@history_item n=21 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (amd-rseb4e6d) — `decision/boot-paths-declared-once`: a new role's entry point must stand among the declared boot paths. A new process role (e.g. the hidden `viola emit` verb's) meets this rule.

@history_item n=22 marker=2026-09-24-three-os-ci-headless-harness-skeleton
**2026-09-24-three-os-ci-headless-harness-skeleton** (amd-3exwef4p) — interim readiness: the role file holds `process-start` lines for `self` and `claude-child`, both pids alive. This is the origin of `contract/boot-readiness/process-start` and the `child-process-start` missing code, the harness read a new child subject beside or in place of `claude-child` would touch.

@history_item n=23 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** (amd-6ct2ncg2) — introduced `IDENTITY_FLOOR` and the `env_stripped_count` / `env_stripped_known` / `env_kept` readings. This is the basis of `contract/process-start/claude-child` (strip counts and names only, never values).

@history_item n=24 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** (amd-a522hse3, amd-443fevb5) — the identity floor grew to 13, and rows now name the floor without a count. This is the precedent against literal counts in rows. It bears on what a non-Claude child subject's `process-start` record carries.

@history_item n=25 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** (amd-tkrgv7ob, amd-fcebcwfb, amd-gumuswxd) — this chunk's immediate predecessor on the adapter seam. `claude_env_keep` holds for a claude child alone. `decision/claude-floor-witnessed-at-unit-tier` exists because only claude exists. `decision/no-flags-adapter-refused-at-unit-tier` holds a refusal arm no kind reaches. This is the tier precedent for witnessing adapter vocabulary no live adapter emits.

@history_item n=26 marker=2026-12-01-hook-and-readiness-seam
**2026-12-01-hook-and-readiness-seam** (amd-i533i55p) — `decision/control-edit-still-compiles`: a remove-the-guard control over a fixed-size array moves its length with the line, and the adapter's mappings take a wildcard arm. This binds the control for the enum↔schema equality test.

@history_item n=27 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** (amd-55k67klj) — a spine or SessionEnd hook now sends `hook.event` as a request whose `channel-request`/`channel-response` carry its id as corr, and only the Activity-tier notification is id-less (`contract/log-event-corr/channel-request`). This bears on the diag-line corr-required set (`decision/diag-line-schema-requires-corr`).

@history_item n=28 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** (amd-shpxp2rn) — `decision/hook-connect-deadline`: the 750 ms deadline bounds both the connect and the wait for the wrapper's reply after its append. This is the change the folded CI red's hypothesis names: the session-start record was missing at ci#46679644114, with watch "events 3". Research must read it against the failed run.

@history_item n=29 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** (amd-gsejrpdj) — `decision/session-end-direct-append`: a hook whose request went out makes no direct append, whether its reply came late, as a fault or in another shape. A SessionStart request answered late fails open with no record. This is a candidate mechanism for the missing session-start.

@history_item n=30 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** (amd-ehj3ctqx) — named `viola_core::SPINE_DEADLINE` (1.0 s) and the hook's `CONNECT_DEADLINE` (750 ms), asserted below it. This is the origin of `decision/hook-connect-deadline` and `contract/viola-hook/deadline`.

@history_item n=31 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (amd-s7q5zvo6) — `decision/hook-connect-deadline` went from provisional to standing. A mend that moves the deadline would amend a ratified row.

@history_item n=32 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (amd-k26auyso, amd-qibcnfiz) — a lineage line joined between `wheel` and session-start in `contract/run-start-events/order` and `contract/boot-readiness/events`, and the replay recovers lineage (`decision/snapshot-replay-fields`).

@history_item n=33 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (amd-vwmlqbwm, amd-c5n5bfiq) — a `launch` line was added third. Boot readiness reads four start lines, session-start fourth. The CI red's "events 3" means wheel, lineage and launch stood and session-start was missing.

@history_item n=34 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (amd-73ontppm) — a start under `--origin` appends one `window` line before session-start (`contract/run-start-events/order`). This is another wrapper-source kind in the start sequence the schema enum must hold.

@history_item n=35 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** (amd-5utbns2n) — the window line is also written for a start that read its window, the current form of `contract/run-start-events/order`.

@history_item n=36 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** (amd-aml2265l, amd-uwsvrnci) — `contract/event-log/start-wheel-record` gained the human-input wheel before session-start. `decision/start-lines-read-from-start-offset` was added: read a start's lines from its own offset, never line 1. This is the reading rule for any start-record wait, the failing `wait_human_lines_are_linear` included.

@history_item n=37 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (amd-wglepaoj, amd-wyfbpfsd) — the `budget-gate` event kind left `EventKind`, and the start order and boot readiness dropped its line. `decision/retired-words-as-fixtures` was added because a probe forbidding retired words and compatibility cases spelling them were jointly unsatisfiable. This is a trap and the precedent for an enum↔schema equality test that meets retired words.

@history_item n=38 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** (amd-eyjldzde) — Path 3 landed `tests/cli_wait_last.rs` with `tests/chaos_wait_vanish.rs`. This is the binary of the folded red case `viola::cli_wait_last wait_human_lines_are_linear`.

@history_item n=39 marker=2026-10-09-epoch-3-cleanup-ii
**2026-10-09-epoch-3-cleanup-ii** (amd-3qaxqoxx) — `tests/support/events.rs` holds the one `events.ndjson` reader, its wait and the `boot` that waits for the session-start record. `WITHIN` is shared by the root waits. This is where the red's wait for the session-start record lives (with `tests/support/watch.rs`).

@history_item n=40 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-gofdfhay) — shared start setups moved to `tests/support/start.rs` (`first_life`, `wait_session_start_hooks`, `kill_wrapper` …), and a root test file holds no copy of its own. A mend or a new case for the red uses these helpers.

@history_item n=41 marker=2026-09-27-browser-verdict-reachability
**2026-09-27-browser-verdict-reachability** (amd-5o5mqr3t) — set the root `booted_wrapper` bound and `WITHIN` in `tests/support/watch.rs`, with a streamed `viola-root-watch` report. That is the panic site `tests/support/watch.rs:56` of the folded red, and the report shape research reads.

@history_item n=42 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** (amd-tveox2hq, amd-kmpo2mdb, amd-gjhi22be) — `WITHIN` moved 7→12 s and the mutants default kill 10→15 s (`decision/root-wait-bound`, `decision/within-7s-wait-bound`, `decision/mutants-kill-below-cargo-mutants-timeout`), a recorded departure from "never raise the default". This bears on the scope's rule that a mend that only lengthens a wait is a fork.

@history_item n=43 marker=2026-10-19-newer-claude-cli-rows
**2026-10-19-newer-claude-cli-rows** (amd-g7wbfdxe) — `decision/readiness-stall-report`: `wait_ready` appends the stalled wrapper's last event, wchan and state before the panic. The founder closed a chunk with an unlocated flake left as a route WATCH and the report as its witness, a departure from §10's in-chunk quarantine. This is the precedent for the red's residual-OPEN acceptance.

@history_item n=44 marker=2026-10-07-test-homes-off-the-contended-volume
**2026-10-07-test-homes-off-the-contended-volume** (amd-3j55jjnw) — standing rule: a stalled-start red is a finding, stopped on and reported, never re-run for green. No kill, `WITHIN` or retry moved. Kept homes are on tmpfs on the dev host (`decision/session-home-retention`). This binds the folded red's handling.

@history_item n=45 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-oixuyjd4) — `AGENT_RUN_KEEP_HOMES` `"1"` job-wide with `if: always()`, and the scans run after each job's end-to-end run (`decision/ci-keeps-test-homes`). This is what makes the failed run's kept homes and role files readable for the red's research.

@history_item n=46 marker=2026-11-13-epoch-8-cleanup
**2026-11-13-epoch-8-cleanup** (amd-gnt3gcnz, amd-cqwqu43f) — the secret scan's cookie class was retired, and `decision/logs-carry-no-secrets` / `decision/no-secrets-in-logs` now name only stripped `CLAUDE*` values. New adapter-child log fields stay under these scans.

@history_item n=47 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-wd5hieih) — `strict::check_diagnostics` gates the diagnostics opens (role and detail files) before any narrowing. This holds `diagnostics/` 0700 / files 0600 in `decision/no-secrets-in-logs`, and a new role file opens through it.

@history_item n=48 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-5awucuml) — the hook's event and dialog paths take the instance check before any `config.json` read or obs init. Cases that expect lines run in a viola-made instance dir. This is the source of `decision/hook-instance-check-first`, `decision/hook-line-cases-in-made-instance-dir`, `contract/viola-hook/viola-dir` and `contract/strict-modes-refusal/hook`.

@history_item n=49 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (amd-inxtgx7y, amd-53cvkxi4) — the capture arms went from two to one ("the `hook <event> --capture` arm stays ahead of the check"), and `viola hook <event>` always exits 0. This is the current form of `decision/hook-instance-check-before-config` and `contract/viola-hook/exit-code`.

@history_item n=50 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** (amd-msyhy3y5) — the forced hook panic writes one role line and one detail line (`hook_forced_panic_fails_open_with_one_role_line_and_one_detail_line`). This is the guard of `decision/hook-panic-payload-to-detail-file` and `decision/codes-only-role-logs`.

@history_item n=51 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (amd-ecjzx2kw) — the hook fail-open matrices are named by function (`hook_fails_open_silently_within_the_spine_bound`, `hook_dialog_tier_fails_open_silently`), with impostor rows writing one `hook-decision{detail:"server-verify-failed"}`. These are the guards of `decision/hook-fails-open` and `decision/fail-open-spine-bound-at-unit-speed`.

@history_item n=52 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (amd-enlb46ez, amd-akcdh6jz) — `contract/strict-modes-refusal/no-line` narrowed to the console's start. `decision/tests-never-read-host-sessions` binds every start of a verb that reads the agents list in the background.

@history_item n=53 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (amd-h4gpb7h6) — `decision/real-claude-local-only` gained the gated live-reading scripts. The scope's boundary ("no real claude, no live arm") stands against it.

@history_item n=54 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** (amd-rxbjdtib, amd-pfdqr7rr) — `decision/ci-never-real-claude` extended to hyprctl. The fake agent stands as hyprctl by file name, and `contract/fake-agent-cli/argv-only-options` gained its file-beside-exe exception.

@history_item n=55 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (amd-s7tr7co2, amd-4e674c4h, amd-yyjvnoux) — the fake agent also stands as foot (`decision/fake-agent-on-test-path`, `decision/fake-agent-as-claude`, `decision/fakes-for-external-services`).

@history_item n=56 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (amd-zt4mirze, amd-ufypq5a6) — the fake agent reads a fake-args file ahead of argv, argv winning (`contract/fake-agent-cli/argv-only-options`, `decision/fake-agent-argv-only` except).

@history_item n=57 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** (amd-2rhnl4jm) — `contract/fake-agent-cli/argv-only-options` names foot's mode file beside hyprctl's, the row's current form.

@history_item n=58 marker=2026-11-14-hyprland-exact-frame-bound-pinned
**2026-11-14-hyprland-exact-frame-bound-pinned** (amd-jqhveuv3) — `decision/fakes-for-external-services` except: viola-hyprland's own unit tests use a planted shell stub because cargo-mutants runs only the mutated package's tests. A crate-local test is needed where a crate owns the enum.

@history_item n=59 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** (amd-evvb37py) — `--resume-absent` was added. `contract/fake-agent-events/session-start` now reads that no SessionStart fires under it, a no-session-start path beside the red's missing record.

@history_item n=60 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** (amd-lbeg2hcc) — the fake agent holds its launch SessionStart behind the trust form under `--screens` with an untrusted cwd. This is a cause of a delayed session-start to rule in or out for the red.

@history_item n=61 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** (amd-k45nrzue) — `contract/fake-agent-exit/exit-triggers` gained the `--session-end-on-term` SIGTERM exit (the row's current form).

@history_item n=62 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** (amd-3guo53vm, amd-hrko7c24) — `contract/fake-agent-hooks/stdin-payload` and the `decision/fake-agent-replays-recorded-bytes` except gained the sender's synthetic send-tool hooks.

@history_item n=63 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** (amd-hoaxvjwv) — added `contract/fake-agent-hooks/session-start-env`: SessionStart hook children get the recorded env names with the value `fake-agent`.

@history_item n=64 marker=2026-10-27-pinned-copy-race-and-reproducible-builds
**2026-10-27-pinned-copy-race-and-reproducible-builds** (amd-5fhlewod) — the `hook` receipt carries `spawn_os_error` (`contract/fake-agent-receipt/hook`). The receipt let a missing first-start hook be read by errno (ETXTBSY) rather than inferred, a reading tool for the red.

@history_item n=65 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (amd-5bz3flwz) — `contract/fake-agent-cli/trust-config` models the CLI's walk. Added `decision/trust-start-folders-outside-repository`.

@history_item n=66 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-rwjurb4g, amd-con7cy2d) — `endpoint-lost` with `during:"call"` (`contract/viola-wait/endpoint-lost`, `contract/wait-and-last/killed-wrapper`). `decision/real-process-faults` covers real kills and the `Frozen` SIGSTOP guard.

@history_item n=67 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** (amd-qoo7oxzm) — `decision/time-faked-through-seams` gained the MCP adapter's injected deadline provider, fired by a signal, with no paused Tokio clock.

@history_item n=68 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** (amd-4cs5rgtp) — `torn_lines` on `list --json` and the forward-compat `list --json` leg (`chaos_forward_compat.rs`) landed. This is the guard of `decision/forward-compatible-log-reading`, `contract/viola-list-json/skipped` and `contract/list-json/skipped-counts`.

@history_item n=69 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-64rglrie) — `run` checks the home tree before its log opens (`run_refuses_a_widened_home_tree_before_its_log`). This is the guard of `decision/run-checks-before-child-spawn`.

@history_item n=70 marker=2026-10-02-epoch-2b-cleanup
**2026-10-02-epoch-2b-cleanup** (amd-znzhhgbc) — a failing root test keeps its home only under `AGENT_RUN_KEEP_FAILED=1` (`decision/keep-failed-home-opt-in`). The scope requires that an entry firing the red case keeps a failed home.

@history_item n=71 marker=2026-09-27-epoch-2-cleanup
**2026-09-27-epoch-2-cleanup** (amd-6aaoejju) — the run document gained `archived` (`target/run-archive/<n>`, newest 10). This is the source of `contract/run-document/archived`.

@history_item n=72 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-hnqrnlsp) — CI is one `ubuntu-latest` leg and the `ci` kill line counts its `binary(…)` names (`decision/ci-stamped-home-kill-line`). A new test binary that starts from a stamped home joins that line and its count rule.

@history_item n=73 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (amd-hp4lv3vi) — `decision/discipline-at-every-layer` except returned to its full members (the live rig's closed-word screen read and trust grant). This is the row's current form.
