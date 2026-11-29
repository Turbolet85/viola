@history_item n=1 marker=2026-11-29-console-floor-keys-and-a-named-up
**2026-11-29-console-floor-keys-and-a-named-up** (Established Decisions ×2, Conventions) — rewrote `decision/up-selection-rule` (rule and name) and `contract/cli-verbs/up`: a named gone instance is taken whatever its heartbeat and log end read; only unnamed ones need heartbeat-before-boot and no session-end after the last session-start. This is the rule this chunk changes for the unnamed arm. The named arm (`pick`'s `named ||`) must stay, on the operator's F8.

@history_item n=2 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Established Decisions: up-selection-rule, up-parents-first) — added the two rows this chunk extends. up re-opens only instances gone before the boot, an unnamed one ended on purpose staying down (fork U1 arm 1), and re-opens parents before children (T2). It is the origin of the "ended on purpose = session-end after last session-start" reading that this chunk makes false.

@history_item n=3 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Conventions: cli-verbs/up, exit codes 0/1/21; Occupied Resources: boot-time-unread, not-live, terminal-not-found; Standard Contracts: up-writes-no-state, cwd reader; Established Decisions: lineage-label-only) — registered up's closed line words, exit codes and process-exit details. It fixed that up writes no snapshot, event or stamp of its own, leaving them to the revive it spawns, and that lineage is read only to order re-opens. The new signal must be written by the wrapper, not by up. No new up outcome word is added (F2 option 1).

@history_item n=4 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (state flips and ratifications) — set `decision/up-parents-first` and `decision/up-writes-no-state` standing, and ratified every viola-up row, up-selection-rule included, on the operator's own word. A rewrite of up-selection-rule now amends a ratified row, so it needs its own fork and word (the operator's F1/F2 answers in inputs#I3).

@history_item n=5 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (Infrastructure Patterns) — added `decision/one-gone-reader` (provisional) and the `board-read-model-shape` except. up and the console read gone instances through the one board gone reader, and neither keeps its own classification; `GoneInstance` carries cwd. The new "ended on purpose" reading must land in `board.rs`'s log pass / `GoneInstance`, not in `up.rs` or in a second reader.

@history_item n=6 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Standard Contracts / Conventions: `window` kind) — the latest precedent for a new wrapper-written event kind. It touched `contract/normalised-event-kinds/window`, `decision/wrapper-events-log-only` (kind added to the log-only list), `contract/wrapper-event-appends/window`, `contract/event-data/window`, the snapshot/replay field lists and no `v` move. The new clean-exit kind follows the same set of rows.

@history_item n=7 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (Standard Contracts / Conventions: `launch` kind) — the second new-wrapper-kind precedent: `launch` was added as log-only, never waking `wait`, with its event-data row and the normalised-kinds row. It shows the row set to amend, and that a log-only wrapper kind joins `decision/wrapper-events-log-only`.

@history_item n=8 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (Standard Contracts / Conventions: `lineage` kind) — added `lineage` as the sixteenth normalised kind, wrapper-appended and log-only. Read with n=6 and n=7: each new wrapper kind is added only in `viola-core` (`decision/event-kinds-agent-neutral`), with a closed data shape and no `v` bump.

@history_item n=9 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (Established Decisions: switch-in-place; Standard Contracts: hook-event appended-line, launch/window at switch, child-pid) — a switch ends and reaps the wrapper's own child, then respawns it, and drops the old child's late `session-end` once. This chunk's record must not be written for a child the wrapper ended itself (kill, switch, respawn), so the record's writer must tell apart the switch reap of `decision/switch-in-place` and the late-end screen in `slot.rs`.

@history_item n=10 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — added `dialog-expired`, the one wrapper-appended kind that wakes `wait`, and fixed the six-kind wake set (`contract/channel-methods/wait-wake-kinds`). The new kind is not in that set, so it stays log-only and changes no wake.

@history_item n=11 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** (Standard Contracts) — `wait` wakes by event kind alone, and wrapper start/send/link records never wake (`contract/channel-wait/wake-kinds`). `session-end` keeps waking `wait` unchanged. The new wrapper line must join the non-waking list, not alter the reading of `session-end`.

@history_item n=12 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the hook's one connect and its fail-open) — SessionEnd takes the direct `try_lock` append when the endpoint is not reached or its server check fails. This is the path the shutdown's `session-end` lines took (`channel-unreachable`). It explains why the shutdown and `/exit` ends read the same, and it is the shape the R4b rehearsal must reproduce.

@history_item n=13 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (hook instance check before anything under the home; replay readers) — the SessionEnd direct append runs only after the hook's instance check has passed (`decision/hook-exits-on-untrusted-instance`). A replayed snapshot gives no endpoint, and its liveness rests on the heartbeat alone (`decision/replayed-snapshot-gives-no-live-endpoint`, `decision/replayed-snapshot-liveness`). The hook path is not changed (F3 option 1), but its fail-open shape bounds what the rehearsal's stand-in may do.

@history_item n=14 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — registered SessionEnd's tier: no `hooks.json` timeout, the channel within the connect deadline, else `try_append_event`, else nothing (`contract/hook-tiers/session-end`). It is also where SessionEnd's data became `{}` (`contract/event-data/session-end`). F3 keeps the CLI's `reason` dropped, so no hook field crosses into `events.ndjson`.

@history_item n=15 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** — the running turn ends on `session-end` by kind alone. Its recorded residual: a SessionEnd the hook appends directly leaves the turn marked. These are the `slot.rs` readers of `session-end` this chunk must leave as they are when it adds a sibling wrapper line.

@history_item n=16 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — the next append heals a torn last line, and `events::read_from` counts unknown kinds, fields and torn lines (`decision/append-heals-torn-line`, `decision/reader-counts-skipped-lines`). The replay is library code. An older reader meets the new kind as an unknown kind, skipped and counted, and the wrapper's single-write append rules bind the new line.

@history_item n=17 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (Conventions: protocol-version-bump-rule) — widened the except of `decision/protocol-version-bump-rule`. The rule itself stands: adding a kind is additive and needs no `v` bump. The new kind and its closed data land with every own-format `v` kept at 1.

@history_item n=18 marker=2026-10-14-resume-and-compact-ledger-rows
**2026-10-14-resume-and-compact-ledger-rows** (Run E's resources and a killed PTY child's exit status) — measured that an interactive PTY child killed at a stop closes with a `child_exit_status`, the PTY pump's exit code. The scope's finding that the seam's `try_wait → exit_code()` turns a signal death into code 1 is the same mechanism. This chunk must widen the seam so a clean exit can be told from a signal death.

@history_item n=19 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** ([PTY]: openpty alone) — the PTY seam is openpty-only, and child exit is still detected on the handle wait, never on EOF (`decision/child-exit-on-process-handle`). Its rationale was re-pointed to the pinned portable-pty. Any exit-status change must keep the handle wait and the seam's shape.

@history_item n=20 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (portable-pty pinned at =0.9.0) — set `decision/portable-pty-behind-pty-seam`: exact pin `=0.9.0`, with `viola-pty` building unchanged on it. Reading the signal from the exit status must use what 0.9.0's `ExitStatus` exposes (or libc), with no version move.

@history_item n=21 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — made `PtyError` the hand-written exception (fixed Display/Error), with viola-pty's dependencies portable-pty, tracing and libc only (`decision/pty-error-hand-written`, `decision/pty-knows-no-agent`). An exit-status type added to the seam must keep that dependency set and the no-agent rule.

@history_item n=22 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (bounded readers census) — `tests/contract_bounded_readers.rs` names each bounded read and its witness, and its census goes red on an unnamed reader (`decision/bounded-readers`). Retiring `replay::ended_after_last_start` onto the one gone reader means editing its census witness rows (`:279-286`), and any new log read must be bounded.

@history_item n=23 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** — liveness: pid plus OS start time decide `gone` whatever the beat, and the heartbeat is primary (`decision/liveness-heartbeat-and-pid`, `contract/session-liveness/gone`). up's boot comparison reads the heartbeat file. At a shutdown the wrapper dies with no line, so only the beat and the log end are left to read.

@history_item n=24 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (`stale-heartbeat`, a stale holder's own code) — split a stale holder into `stale-heartbeat` apart from `already-live`. up's exit-0 line words (live, already-live, stale-heartbeat, would-open) rest on it. F2 adds no new outcome word, so these words stay closed.

@history_item n=25 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (a force-killed wrapper's socket file) — the socket file of a killed wrapper stays until a next bind of that name takes it over (`decision/stale-socket-file-left`). The rehearsal's TERM-ended wrappers leave such files, and up/revive must bind over them.

@history_item n=26 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** (Occupied Resources: the fake agent's agents mode) — new fake-agent behaviour came from files beside the exe or argv, never a third env seam, on the founder's word (`decision/fake-agent-test-seams`, `decision/test-seams-not-configuration`). The stand-in's new "fire the recorded SessionEnd on SIGTERM" option must be an argv option or mode word, never a new `FAKE_AGENT_*` variable.

@history_item n=27 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** (the StopFailure exception settled) — the capability-ledger rule: a relied CLI behaviour is a ledger row with a probe, unless it is named as an exception (`decision/cli-capability-ledger`). If the new record relies on the CLI exiting 0 at `/exit` (Q1's measurement), that reliance needs a row or a named exception ruled by the founder. This entry shows the form such an exception takes.
