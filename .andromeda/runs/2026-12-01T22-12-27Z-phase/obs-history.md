@history_item n=1 marker=2026-12-01-harness-boot-per-adapter
**2026-12-01-harness-boot-per-adapter** — the last chunk before this one: `~ contract/hook-decision-detail/send-deadline` (the send bound now bounds the whole frame write; the async tier writes it too), `~ contract/hook-decision-detail/deadline` (the frame is attempted, not always written) and `+ contract/hook-line-order/channel-response` (a hook's channel-response line precedes its reply). These hook-line shapes moved during the seam epoch, so a "reads as before the seam" comparison of claude hook lines must expect them as the new reading, not count them as regressions.

@history_item n=2 marker=2026-12-01-diagnostics-schema-for-adapters
**2026-12-01-diagnostics-schema-for-adapters** — `~ decision/diag-schema-matches-event-enum` (the schema's event, process, parser and hook-decision detail enums must each equal the code's literals), `~ decision/unemittable-schema-words-removed` (a word enters the schema only with its emitter), the fail-open codes gain `send-deadline` and lose `strict-modes-failed`/`unverified-cli`, the `paste-text` parser word left, and the dialog span chain dropped its thread claim. These are deliberate seam-epoch diffs to the claude diag lines. A parity check against the pre-seam schema (`schemas/diag-line.v1.json`) must name them, and it stays bound by `decision/diag-schema-additive-only`.

@history_item n=3 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — `~ decision/claude-env-strip`: the CLAUDE* floor now applies to every adapter's child, and `claude_env_keep` is honoured for a claude child alone. The claude child's `env_stripped_*`/`env_kept` fields on `process-start{subject:"claude-child"}` must read as before the seam. This is the strip a claude-parity check compares, under `decision/stripped-env-never-logged` and `decision/r8-strip-logged-as-names-only`.

@history_item n=4 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** — `~ contract/hook-decision-detail/channel-unreachable`, `+ contract/hook-decision-detail/deadline`, `~ contract/corr-by-event/channel` and `~ contract/diagnostics-line/corr-on-channel-lines`: a Spine- or SessionEnd-tier `hook.event` is now a request whose corr is its id, and only the Activity tier stays id-less. This is a claude hook-path change inside Epoch 1 that any before/after line comparison has to allow for.

@history_item n=5 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — `~ decision/launch-line-untraced` (the agent kind the launch line carries reaches no process-log line, span or detail code) and `~ decision/hook-lines-required` (a hook given an agent word outside the closed set writes neither line). The entry also ratified `decision/viola-agent-emits-no-telemetry` (OF-3, now standing). The default `claude` kind rides only the launch line and the snapshot, so a proof that claude logs as before must find no kind in process logs.

@history_item n=6 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** — `+ decision/viola-agent-emits-no-telemetry`: the seam's contract crate emits no log line and no span and has no log target, so the seam added no telemetry of its own. Clause 1's "every claude test green" rests on this: the seam must leave the claude telemetry surface unchanged.

@history_item n=7 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** — `~ contract/socket-dir-refused-exit/codes` and `~ contract/process-exit-detail/server-verify-failed`: these are the nine CLI frame verbs, with `switch` added. This is the viola-0.2.0 close reading, the «before» anchor (`c3b6223b9`) that the scope names for comparison.

@history_item n=8 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — the precedent live round on the real CLI (2.1.325): `~ contract/run-start-events/order` (`wheel{human-input}` before `session-start` when trust keys pass through the wrapper), `~ decision/product-order-from-events-log` (read the order from that start's own lines, not the log's first lines) and `~ decision/events-stream-never-rotated` (a reused instance name keeps earlier starts' lines at its head). Trap for the live drive's «green by named events»: read the drive's own start lines, never the head of `events.ndjson`.

@history_item n=9 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — the start order gains the lineage line (`~ contract/run-start-events/order`, `~ decision/product-order-from-events-log`, `+ decision/lineage-line-untraced`), and `~ decision/link-names-never-in-process-log`. This is part of the start order that a live claude drive's events must read.

@history_item n=10 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — `contract/run-start-events/order` now reads wheel, then lineage, then launch, then session-start; `+ decision/launch-line-untraced`; `contract/config-json/known-keys` goes to seven; `~ decision/config-observed-at-load` adds one malformed line per refused key. This is the current pre-seam start order that the live drive and any events parity check compare against.

@history_item n=11 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — `+ contract/run-start-events/window-line`, `~ contract/run-start-spans/span-chain` (`run.window` under `--origin`), `+ decision/window-line-untraced`, `~ contract/strict-modes-refusal-exit/1` (open) and `~ contract/process-exit-detail/exit-1` (terminal-not-found, not-live). Start-path rows that a live drive opened under a window must read as before.

@history_item n=12 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — `~ contract/run-start-events/window-line` (a start with no window step whose read found its window writes the line; a start whose read found nothing writes none) and `~ decision/window-line-untraced`. These decide whether a live drive's start writes a window line at all. Ratified at 2026-11-30T17-16-05Z.

@history_item n=13 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — `+ contract/diag-subject/auto-verify`, `contract/config-json/known-keys` gains `verify_new_cli`, and `+ contract/run-process-log/auto-verify-stop` (a stop in the start's verify window writes no `process-exit` of its own). PATH's claude reads 2.1.333 with no stamp in the tree, so a live drive may meet the automatic verify. Its `auto-verify` pair and stop shape are what that drive logs.

@history_item n=14 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — `~ contract/run-terminal-output/child-output` (a keyed start's automatic-verify lines and the verify child's output may reach the terminal before the child, none under `revive --json`) and `+ decision/standing-modal-reading-uninstrumented`. The entry also ratified the Epoch 4 marks (trust record, the CLAUDE_CONFIG_DIR read, the identity floor, paste-cut). A 2.1.333 live start that verifies first prints these lines, which is no regression.

@history_item n=15 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** — verify gains Run F (six PTY runs, nine spawn pairs). `~ decision/claude-internals-not-a-contract` and `~ decision/refusal-telemetry` gain the trust-record exceptions, `~ decision/r8-strip-logged-as-names-only` and `~ decision/env-vars-not-configuration` cover the one CLAUDE_CONFIG_DIR value read, and `+ decision/trust-record-write-uninstrumented`. This is the ledger row and verify spawn set whose reading clauses 2–3 compare.

@history_item n=16 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — `~ decision/claude-boundary-only-instrumentation` (the start's one trust-record line), `+ contract/start-trust-log/trust-record` (exactly one INFO line, closed set of 16 words, never refuses), `+ contract/diag-line-fields/trust-record`, and the run and revive start now read CLAUDE_CONFIG_DIR. A verified claude start's trust-record word is one of the named events a live drive reads green on.

@history_item n=17 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — `~ contract/verify-stdout/step-line` (`pass|absent|fail`), `~ contract/verify-stdout/summary-line` and `~ contract/verify-exit-codes/0`: an absent browser-tools-prompt row counts as passed. Trap for clause 2: «every relied ledger row green» includes `absent` for that row.

@history_item n=18 marker=2026-11-18-the-live-home-s-re-stamp-and-the-product-re-pin
**2026-11-18-the-live-home-s-re-stamp-and-the-product-re-pin** — `~ decision/browser-tools-prompt-reading-uninstrumented`: verify's one fixed stdout line on a met prompt is the only record that the prompt stood. It is also the precedent for re-stamping a live home and re-pinning the driving product, which this chunk's live drive (tree build vs the pinned `73919844`) has to decide.

@history_item n=19 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** — `+ contract/diag-subject/verify-sender`, `~ contract/verify-process-exit/child-exit-status-and-duration` (stated by rule, no count) and `~ contract/process-log/child-and-probe-lifecycle` (verify's print-mode sender). This is the verify spawn set a stamp/ledger parity check reads.

@history_item n=20 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — `~ decision/env-names-only` (the capture arm's env-names file and the verify stamp carry names only) and `~ decision/identity-floor-always-stripped` (floor plus the compile-time `NON_IDENTITY_HOOK_NAMES`). These are the env rows the claude strip parity rests on. Ratified at 2026-11-22T17-29-41Z.

@history_item n=21 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `+ decision/adopt-start-logs-as-run`. The home-tree, instance-check, strict-modes exit-1, socket-dir, trust-record, R8-strip and session-live rows were extended to adopt's start (`contract/exit-1-detail/session-live`, `contract/run-exit-1-detail/session-live`, `contract/start-trust-log/trust-record`, `decision/r8-strip-logged-as-names-only`). The adopt start is an in-scope claude surface whose lines must read as before.

@history_item n=22 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — `~ decision/adopt-start-logs-as-run` except: `not-resumed` on adopt's own self `process-exit` exit 1; `~ contract/process-exit-detail/exit-1-adopt`. This is the one detail word adopt's start owns.

@history_item n=23 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — `~ contract/claude-child-process-log/handle-wait-exit` (a respawned child gets its own pair), `~ contract/run-process-log/process-exit-self`, a launch line at every switch, `~ contract/send-refused-detail/turn-running` (a standing switch) and `+ contract/cli-log-file/switch`. This is the claude child lifecycle reading before the seam, and it sits under `decision/child-exit-from-process-handle`.

@history_item n=24 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — `+ decision/child-exited-line-untraced`: the wrapper's child-exited events line after the claude child's clean exit opens no span and writes no process-log line. It is part of the end-of-drive record a live drive reads. Ratified at 2026-11-30T17-16-05Z.

@history_item n=25 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — `~ decision/strict-modes-failure-lines` (a third line site: up's own `process-exit` after its board scan), `~ contract/process-exit-detail/strict-modes-failed`, `~ contract/strict-modes-refusal-exit/1` and `/21`, and `~ contract/process-log/child-and-probe-lifecycle` (the terminal gets a `process-start` alone). These are picked rows of the `up` surface that the scope names in.

@history_item n=26 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — `~ contract/process-exit-detail/strict-modes-failed` (console's mid-run board scan is a third carrier), `~ contract/strict-modes-refusal-exit/1`, `~ contract/diag-subject/agents-probe` (console's agents thread) and `+ decision/console-agents-probe-volume`. These are the current wording of picked strict-modes rows.

@history_item n=27 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — the process enum gained `console` (`contract/diag-line/process`, `contract/log-line/process`, `contract/process-log/process`, `decision/structured-json-process-logs`, `decision/log-file-basenames-follow-tests`), `~ decision/no-process-log-without-instance` except, and `~ decision/distinct-detail-code-per-exit-cause` except (the console's terminal check). These are the pre-seam role set the parity reading starts from.

@history_item n=28 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — `~ decision/claude-internals-not-a-contract` and `~ decision/transcripts-not-a-contract` (the transcript stdout-tag count is the one read), `~ decision/refusal-telemetry`, `~ decision/deterministic-event-emission`, `~ contract/send-path-log-events/event-order` and `+ decision/transcript-echo-read-uninstrumented`. These are claude-internals exceptions that a claude-behaviour proof must keep exactly as ratified (2026-11-17T05-21-35Z).

@history_item n=29 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — `~ decision/claude-internals-not-a-contract` (bundle strings and the MCP client's tool-call bound are never a contract), `~ contract/mcp-iserror/instance-unreachable` (`call-deadline`) and `~ decision/instance-unreachable-not-logged`. These are the MCP and claude rows of the scope's in-surface set. The bound is a per-version reading, so 2.1.333 may differ without any viola change.

@history_item n=30 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — `paste-cut` joins `contract/send-log-line/detail` and the refusal words, `~ contract/send-path-log-events/event-order` (a cut paste awaits no hook), `+ decision/send-cut-mark-uninstrumented`, and three PTY threads under `catch_unwind`. This is the send-path reading that a live claude send compares.

@history_item n=31 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — `~ decision/parse-failures-unknown-counter` and `~ decision/parse-failures-surface-as-unknown` except (a StopFailure error word outside the CLI's set reads `api-error` with one `parse-rejected` line), and `+ contract/parse-rejected-detail/unknown-value`. A newer CLI (2.1.333) may emit new error words: they read as this exception, not as a parity break.

@history_item n=32 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — the hyprctl exception enters `decision/parse-failures-unknown-counter`, `decision/parse-failures-surface-as-unknown` and `decision/per-parser-parse-failure-counts`; `hyprctl-probe` and `hyprctl-json` join the schema. This is the origin of the except clauses on picked rows.

@history_item n=33 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — `~ decision/diag-schema-additive-only` and `~ decision/log-fields-additive-only` narrowed («a field the product still emits»), `~ decision/exit-code-log-field` (11 retired), and the start order and span chain lost the budget steps. This is the precedent for how a removal reads under the additive rule that a pre/post-seam schema comparison must apply.

@history_item n=34 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — `~ decision/hook-stdout-decision-body-only`, `~ contract/hook-stdout/capture-arms` (one capture arm), `~ decision/hook-instance-check-before-obs-init`, `~ decision/hidden-capture-arms-uninstrumented`, `~ decision/hook-capture-arms-unlogged` and `~ contract/replayed-snapshot/live-fields`. These are the current wording of the picked hook rows.

@history_item n=35 marker=2026-11-13-epoch-8-cleanup
**2026-11-13-epoch-8-cleanup** — `~ decision/no-secrets-in-log-lines` and the secret-scan class rows: the Cookie class is retired, and the scan covers CLAUDE* values, the canary, mode 0600 and an unreadable file. This is the secret-scan guard that the claude test suite and any live-home reading run under.

@history_item n=36 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the master became rows, each verified against the code. Rows hold what a planner must respect and the code holds the rest. A row a parity check finds false is amended by row operation, not by prose.

@history_item n=37 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — portable-pty pinned at `=0.9.0`; `process-start` carries `pty_backend` `openpty` alone, `sideload_fallback` gone. This is the claude-child `process-start` field set of the «before» reading.

@history_item n=38 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — Linux only: one CI leg `ubuntu-latest`, the Unix socket alone, `batch-script-child` retired, the server check on Linux, and the strict-modes line sites cut to two (`ledger-stamps` read, verify's refused stamp write). This sets which pre-seam readings exist at all: no Windows or macOS «before».

@history_item n=39 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — verify writes its refusal codes (`program-not-found`, `pinned-hash-mismatch`, `version-unreadable`, `strict-modes-failed`, `unclean-fixture`) on `process-exit`; `stale-heartbeat` is split from `already-live`; and exit 21 names its cause. These are the exit-1/exit-21 detail rows picked here, which «reads as before» must hold.

@history_item n=40 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — the home-tree and instance checks run before log init across run, revive, verify, the hook and the frame verbs, and a refused check writes no line. The four snapshot readers moved onto the replay (`contract/replayed-snapshot/live-fields`). This is the origin of `decision/strict-modes-refusal-writes-no-line` and the hook-silent rows.

@history_item n=41 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — `socket-dir-refused` became a code on `process-exit` and `hook-decision`; a peer-euid check; the wrapper drops a refused peer with no line. This is the origin of the picked socket-dir-refused contract rows.

@history_item n=42 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** — `server-verify-failed` written by the CLI frame verbs and the hook fail-open path; MCP writes no line. This is the origin of the picked `server-verify-failed` rows.

@history_item n=43 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — the mcp role writes no self `process-exit`; an oversize line before initialize exits 1; `channel-response` detail is closed to three words; and the error-body census and witnesses. These are the MCP and error-surface readings in scope.

@history_item n=44 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — the `viola mcp` stdin line cap at `MAX_FRAME`, its one `parse-rejected{parser:"mcp-stdin"}` line, and the feed-panic passthrough witness. These back `contract/mcp-stdin/max-frame` and `contract/mcp-stdin/line-within-max-frame`.

@history_item n=45 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — the mcp sink is always `diagnostics/mcp.ndjson`, plus the list tool's agents-probe lines and invalid-params. This is the origin of `decision/mcp-log-file-sink` and `decision/mcp-log-sink`.

@history_item n=46 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `revive --list` logs as cli under a parsed VIOLA_NAME, and `state-recovered` gains `scanned`. This backs `contract/cli-log-file/revive-list`.

@history_item n=47 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — `session-live` and the agents-probe callers; `parse-rejected{claude-agents-json}` on oversize or malformed. This is the origin of `decision/agents-probe-parse-failure-unknown` and `decision/agents-probe-output-untrusted`, which read the claude `agents --json` output.

@history_item n=48 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — revive's start arm is role `run` into `run-<name>.ndjson`, with the exit-1 details `no-session`/`cwd-missing`. This backs `contract/cli-log-file/revive-start` and the revive exit-1 rows.

@history_item n=49 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — the expiry is the wrapper's: `dialog-answered{deadline_hit:true}`, and the hook writes `decision_emitted:false`. This backs `decision/expired-dialog-renders-for-human` and the dialog log-line rows.

@history_item n=50 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — `parse-rejected{parser:"ledger-stamps", detail:"strict-modes-failed"}` (run's version gate reads the refused stamps as unverified, `cli_verified:false`), and CI verify ran at the recorded 2.1.287. This is the version-gate/stamp line that clause 3 («every stamp green») reads.

@history_item n=51 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** — `verify-probe` joins the spawn subjects. In CI verify runs only against the fake agent, and the real-claude verify runs only through the local live run, refused under CI. The boot readiness checks the start records. This is the origin of `decision/ci-verify-fake-agent-only` and `decision/real-cli-verify-never-in-ci`, which bind where this chunk's live clause may run.

@history_item n=52 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** — verify's outcome is on stdout (step lines, `stamped <version>  N pass  N fail`), and the `hook --capture` arm is uninstrumented by design. This is the ledger/stamp reading surface that clauses 2–3 compare.

@history_item n=53 marker=2026-10-14-resume-and-compact-ledger-rows
**2026-10-14-resume-and-compact-ledger-rows** — verify's spawn pairs and relied-row count MM; a killed PTY child carries `child_exit_status`. This is the measured-false precedent: a wording read against the code was amended to the measured scope.

@history_item n=54 marker=2026-10-07-live-rows-and-paste-shapes-on-the-dev-host
**2026-10-07-live-rows-and-paste-shapes-on-the-dev-host** — E2's identity-floor sentence was corrected, with a Linux dev-host reading on claude 2.1.287 standing beside the origin. This is the precedent for a live claude reading on this host differing per CLI version without moving the logged names-only fields.

@history_item n=55 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — `process-start{subject:"claude-child"}` gained `env_kept` (D-34: every stripped and kept name logged, values never read). This is the origin of `contract/claude-child-process-start/env-kept`, `env-stripped-count` and `env-stripped-known`, the claude child fields a parity check reads.

@history_item n=56 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** — the corr rules are required in the line schema (`dialog-raised`, `dialog-answered`, `channel-*`, `send-*` wrapper side, `hook-decision`), and a mis-shaped conn is logged as `srv_conn`. These are the corr rules that the picked `process-log-corr/*` rows and the seam-epoch hook.event change build on.

@history_item n=57 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — G2 runs as `scripts/g2-zero-panics.sh` with its single exact-path seam exemption, and the perf rows are judged by `gate --require perf`. Any parity gate this chunk adds runs beside these gates, which stay green.

@history_item n=58 marker=2026-10-20-t06-58-31-wrap
**2026-10-20-t06-58-31-wrap** — the founder's Epoch 5 batch: every refused check's no-line shape stands as built. This is the ratification behind `decision/strict-modes-refusal-writes-no-line` and `decision/pre-open-strict-modes-refusal-silent`.
