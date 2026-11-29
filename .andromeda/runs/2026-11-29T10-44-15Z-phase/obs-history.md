@history_item n=1 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** — set that a `gone` holder of a name is taken over with no exit-1 line (`run.collision_check` outcome `free`), while live and stale holders refuse. This is the base reading of "gone" that the unnamed `up` selection and the board's gone reader rest on, and this chunk widens which gone instances `up` takes.

@history_item n=2 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** — set the wrapper's running-turn state as in-memory only: it is ended by `turn-ended` / `session-start` / `session-end` and writes no event, span or line of its own. The scope names the wrapper's turn state (`src/run/send/slot.rs`) as a `session-end` reader, so a new wrapper-written kind beside `session-end` must not disturb it.

@history_item n=3 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — scoped the `wait` outcome to the waking kind or `timed-out`, derived once over the shared wake set, with the client alone adding `instance-unreachable` (`contract/wait-log-line/outcome`, `contract/wait-log-fields/channel-response-outcome`). `wait` wakes by kind alone (`src/cmd/wait.rs`), so the new events.ndjson kind must stay out of the wake set, or this outcome vocabulary moves.

@history_item n=4 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — grew `woken_kind` and the `channel-response` `outcome` list to the six kinds of `EventKind::WAIT_WAKE` (`…|session-end|dialog-expired`). This is the precedent for how a new `EventKind` reaches the wait contract (`contract/wait-span-attributes/run-wait-dispatch`). The new record should be log-only and not join `WAIT_WAKE`.

@history_item n=5 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — placed `state-recovered{detail:"torn-line-healed", file:"events.ndjson", offset}`: written only by the appender whose append healed, while the reader never heals or logs (`decision/appender-heals-torn-line`, `decision/reader-never-heals-torn-lines`). It also placed the replay spans in `crates/viola-state/src/replay.rs`. The new wrapper append to `events.ndjson` at the pump's end takes this heal path, and this chunk retires `ended_after_last_start` in that file.

@history_item n=6 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — set `board::read` as the call site of the one `parse-rejected{parser:"state-entry"}` line per nonzero scan count, with `board::scan` logging nothing. The board's log pass (`crates/viola-state/src/board.rs`) is where this chunk lands its new reading, so it must keep the board's existing line shape.

@history_item n=7 marker=2026-10-14-resume-and-compact-ledger-rows
**2026-10-14-resume-and-compact-ledger-rows** — the killed-child sub-entry. It measured that portable-pty reports an exit code for a signalled child, so a killed PTY child's `process-exit` carries `child_exit_status` (the pump's exit code). This is the trap this chunk meets: the PTY seam's `try_wait` → `exit_code()` maps a signal death to code 1 (`crates/viola-pty/src/lib.rs`). The record must tell a signal death from a clean exit without breaking `child_exit_status` / `exit_source` (`contract/claude-child-process-log/handle-wait-exit`).

@history_item n=8 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — retired `liveness-changed`: no process logs a liveness transition, `run` touches `heartbeat` every 1 s, and the stale flip is a beat older than 5 s (`decision/heartbeat-liveness`, `decision/heartbeat-staleness-threshold`). The `beat_before` half of `up`'s rule reads the heartbeat alone and must add no transition line.

@history_item n=9 marker=2026-10-17-end-to-end-path-binary-and-harness-legs
**2026-10-17-end-to-end-path-binary-and-harness-legs** — had `agent-run status` read `degraded` for a stale or absent booted instance, a gone instance being left out of `list`. It bounds how a gone instance shows to the harness and to the R4b rehearsal's readings.

@history_item n=10 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** — the span-tree sub-entry. It put `viola hook`'s event and dialog paths on one `connect` inside `hook.handle`, and a SessionEnd whose check fails takes the direct `append_session_end`. This is the direct-append path that both measured shutdown `session-end` lines took (channel unreachable), and the hook path F3 option 1 leaves unchanged.

@history_item n=11 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — two sub-entries apply:
- Replayed-snapshot sub-entry: a replayed or absent snapshot carries no `endpoint` / `pid` / `started_at`. Hook `connect` then fails open with `hook-decision{detail:"channel-unreachable"}` and a SessionEnd takes its direct append, and the collision check reads the heartbeat alone (`contract/replayed-snapshot/live-fields`, `contract/hook-decision-detail/channel-unreachable`).
- Hook instance-check sub-entry: an absent or refused instance makes no SessionEnd append (`decision/hook-silent-without-trusted-instance`).

Together they bound when a shutdown's `session-end` line exists at all.

@history_item n=12 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — the stale-holder sub-entry. A `stale` holder refuses `stale-heartbeat`, `already-live` is a live holder or a fresh replayed beat, and a `gone` holder is still taken over with no exit-1 line. It fixes the liveness reading of an instance `up` re-opens after a boot.

@history_item n=13 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — two sub-entries apply:
- ConPTY sub-entry: handle-detected child exit and the handle-wait `process-exit` lose their ConPTY qualifiers, openpty being the one backend.
- Perf/PID sub-entry: `exit_source:"kill-fallback"` stands, since `ExitSource::KillFallback` stays in `viola-pty`.

The PTY seam exit this chunk changes is that Linux-only openpty path (`contract/pty-seam-log/kill-fallback`, `decision/child-exit-from-handle-wait`).

@history_item n=14 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — moved the portable-pty pin to `=0.9.0`, `pty_backend()` still `openpty`, with its log target OFF and failures captured at the seam (`decision/portable-pty-log-target-off`). Any exit-status read this chunk adds at the seam (`try_wait` / `exit_code()` vs a signal) is against 0.9.0's API and is captured at the seam, never through the `log` bridge.

@history_item n=15 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — two sub-entries apply:
- `contract/events-log/budget-gate` retired with `EventKind::BudgetGate`.
- The additive-only rules were narrowed to "must not rename or remove a field the product still emits" (`decision/diag-schema-additive-only`, `decision/log-fields-additive-only`, `decision/log-schema-additive-only`), on the operator's Q2.

This is the precedent for changing the `EventKind` set and its pinned lists, and the rule any new field or `child_exit_status` reading must keep.

@history_item n=16 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — `decision/events-stream-never-rotated` now says a reused name keeps earlier starts' lines at the head, so a start's own lines are read from where that start begins. `decision/product-order-from-events-log` reads the order from that start's own lines. This is the rule the gone reader needs: the last end after the newest `session-start`, and the new record after it, read per start, never as the log's head.

@history_item n=17 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — gave `decision/deterministic-event-emission` and `decision/deterministic-emission` a named exception (transcript echo keyed on its stdout tag count). This is the precedent for naming an emission keyed outside hook events and events.ndjson offsets. The new record keys on the child's own exit while the wrapper lives, so its keying must be stated against these rows.

@history_item n=18 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — added `contract/run-process-log/auto-verify-stop`: a stop in the start's verify window ends the start by the signal with no `process-exit` of its own. Measured fact plus T1 (no signal handler in `run`): a wrapper ended by a signal writes no line, matching the shutdown shape this chunk must take.

@history_item n=19 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — the three PTY threads now run under `catch_unwind`, and a worker panic is sent to main, which kills the child and takes exit 1 `internal-error` (`decision/run-threads-inside-catch-unwind`, `decision/run-worker-panic-ends-run`). A child the wrapper kills is no end asked for in the session, so the record must not be written on that path.

@history_item n=20 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — two sub-entries apply:
- It added the lineage line to the start order (`contract/run-start-events/order`, `decision/product-order-from-events-log`).
- It added `decision/lineage-line-untraced`: log-only product audit data that wakes no wait and writes no process-log line, span or terminal byte.

This is the nearest precedent for the new wrapper-written `events.ndjson` kind: its obs rows, its wake-set exclusion and its untraced shape. It also sets `parents_first` lineage, which `up` reuses.

@history_item n=21 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — added the launch line after lineage and `decision/launch-line-untraced`, as the lineage line's sibling. This is the second precedent for a new log-only wrapper kind with no span or process-log line.

@history_item n=22 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added `contract/run-start-events/window-line` and `decision/window-line-untraced`, kept untraced as the launch line is. It also added the `terminal` subject and the exit-1 words `not-live` / `terminal-not-found`, which `up` reuses (`contract/process-exit-detail/exit-1`). This is the third untraced-kind precedent, and the source of the `not-live` detail `up` reports.

@history_item n=23 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — the rows this chunk's `viola up` change rests on:
- `contract/cli-log-file/up`
- `contract/process-exit-detail/exit-1-up` (`not-live` when any instance reads not-live)
- `contract/process-exit-detail/boot-time-unread`
- the terminal's process-start alone (`contract/process-log/child-and-probe-lifecycle`)
- `decision/symlink-skip-logged-as-count`'s `up` exception
- `strict-modes-failed` on `up`'s exit 1

The new selection rule must keep these log shapes, and must add no outcome word (F2 option 1).

@history_item n=24 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `decision/adopt-start-logs-as-run`: adopt's start runs `run::start` and writes the lineage and launch lines. A child that ends at the pump's end of an adopted (or revived) start goes through the same `run` path, so the new record's write covers every start that logs as `run`.

@history_item n=25 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — added adopt's exit-1 `not-resumed`, written after the `claude-child` `process-exit` when the resumed child ends before its session starts (`contract/process-exit-detail/exit-1-adopt`). This is a nearby case of a child ending by itself while the wrapper lives, which this chunk's clean-exit rule must place (record or none).

@history_item n=26 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — changed `contract/claude-child-process-log/handle-wait-exit` and `contract/run-process-log/process-exit-self`: a switch writes the old child's `process-exit` and the new child's `process-start`, and the replaced child's exit is followed by no self `process-exit`. It also extended `contract/send-refused-detail/turn-running` to a standing switch. The scope bars the record for a child the wrapper ends by switch or respawn, so these rows mark the exact place where the record must not be written.

@history_item n=27 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — moved `decision/launch-line-untraced`, `decision/lineage-line-untraced` and `decision/window-line-untraced` from provisional to standing. It ratified the `viola-up` rows (`cli-log-file/up`, `exit-1-up`, the terminal and `strict-modes-failed` sets) and the switch rows. The precedents and `up` rows this chunk extends now stand on the operator's word, not a delegate's.

@history_item n=28 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — gave `decision/symlink-skip-logged-as-count` its console exception (the line only when the scan's counts change), and the console now writes `state-recovered` into `console.ndjson`. The console reads `gone_instances` from the same board reader this chunk changes, so the new reading must not move the console's lines.
