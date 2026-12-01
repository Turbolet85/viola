@history_item n=1 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** (viola-channel landed: frame rules) — set that a frame is one line of at most `MAX_FRAME` and that only `hook.event` may be id-less, any other id-less frame logged `parse-rejected{channel-frame, malformed}` and not dispatched. Moving `hook.event` to the request form (an integer id) sits under this rule: `contract/wrapper-channel-frames/id-less-frames` then names a frame no product sender writes, and the rows that describe the id-less carve-out must be re-read with the five rewritten wire rows.

@history_item n=2 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** (seven exec-form hooks, `hook.event` served, 750 ms hook deadline) — made `hook.event` a served method `{ts, event:{kind, data}}`, re-validated and appended with `source:"hook"`, `-32603` on an append failure; set the spine hooks' `hooks.json` timeout at 5 s and the hook's 750 ms connect deadline; gave SessionEnd its fallback (channel under the same 750 ms, else `try_append_event`, else nothing). This is the origin of the fire-and-forget path the chunk replaces and of the `-32603` the hook would now see in a reply; the 5 s `timeout` is the outer bound the awaited append must stay well under.

@history_item n=3 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** (the `FAKE_AGENT_HOOK_PANIC` seam; perf arm registry and the `perf` CI job) — proved the fail-open contract on a real panic (exit 0, empty streams, `src/cmd/hook/seam.rs`) and landed the per-hook hyperfine exports (`perf-<hook>.json`) read by `gate --require perf` in its own job. These are the instruments for the scope's measure (c): the spine hook's present timing and the headroom an awaited append leaves; a slower hook must still pass the perf job, and the new fail-open arm must keep the panic seam's floor (no stream byte).

@history_item n=4 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** ([Hook Transport] constants) — split the spine deadline into the product constant `viola_core::SPINE_DEADLINE` = 1 s (the perf gate's bound) and the hook's crate-private `CONNECT_DEADLINE` = 750 ms, asserted below it by a unit test (`decision/hook-connect-deadline`, `decision/spine-deadline`). The chunk's request must be bounded by the 750 ms deadline and still finish inside the 1 s spine deadline; the guard test asserting 750 < 1000 stays the trap if any new wait is added outside that bound.

@history_item n=5 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** (the relabel) — made the wrapper's `hook.event` append the place a `prompt-submitted` equal to the in-flight send's text is relabelled `driver` and only then settles the send. The wrapper's handling of a `hook.event` is not a bare append: whatever the hook now waits on includes the relabel and settle work done inside the same append path.

@history_item n=6 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** (`WaitFeed`, `last`) — put the hook line's append inside the `WaitFeed` lock, only hook lines signalling, and `last` updated under the same lock hold as the append; the fix came from a macOS red where `last` read the turn before one already on disk. Precedent that append order on disk is load-bearing for `wait` and `last` (`contract/channel-methods/last-after-seen-line`); an out-of-order pair of hook lines is the same class of race the chunk mends.

@history_item n=7 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** (the dialog tier served) — served `hook.dialog` as a request with an integer id answered `{dialog_id, response}`, the hook's reply read bounded and its one stdout write. This is the existing waiting path the scope says to re-read only to see what it shares: the request form, the id per connection and the bounded reply read are the precedent the event path now follows.

@history_item n=8 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** (the wheel as landed) — fixed that a human-filed `prompt-submitted` moves the wheel before its line is appended, the order measured as a CI race (`decision/human-prompt-confirms-wheel-take`). The wheel logic reads hook lines in arrival order, so a reversed pair of hook events (the residual's hypothesis) can mislabel a wheel take; this entry is why ordering the appends matters.

@history_item n=9 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** (the running-turn state) — made `append_hook_event` mark the running turn keyed on kind alone before the hook line is appended (`prompt-submitted` starts it, `turn-ended` / `session-start` / `session-end` end it), and recorded the residual that a SessionEnd appended directly by the hook leaves the turn marked. The running-turn mark is the second reader of hook order the residual names; a reversed `turn-ended` / `prompt-submitted` pair leaves it wrong. The direct SessionEnd append is a path the request form does not cover.

@history_item n=10 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** (send consumes the local-command list) — gave the `hook.event` relabel its one exception: a `/clear` send is claimed on a `session-start` of cause `clear` with a new id, the remembered session id held under the in-flight lock. Another order-sensitive reader of the hook lines handled inside the same append path the hook will now wait on.

@history_item n=11 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** (the next append heals a torn last line) — every appender reads the log's last byte under its lock and heals a torn line in one write, `append_event_at` returning the end offset. The append the hook now waits on is this healing append under the events lock; its cost and the lock it takes belong in the timing budget.

@history_item n=12 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** (the configurable dialog hold) — wrote `pending_dialog` before the dialog's event line (it was after) to answer a macOS CI red whose cause was an ordering race, and made `dialog-expired` the one wrapper-appended kind that wakes `wait`. Precedent of an ordering race fixed by reordering a write rather than by luck; the hold-end `null` reply (`contract/dialog-hold-end/null-reply`) is the dialog tier's existing answer shape.

@history_item n=13 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the hook's one connect and its fail-open) — the event and dialog paths share one connect (`read_snapshot`, `Client::connect_by`, `verify_server`); a failed server check sends no frame, records `server-verify-failed` and exits 0; `hook.event` is sent id-less only after the check; SessionEnd takes the direct append when the check fails. Sibling entries made the snapshot's pid/started_at the identity and wrote `hook-decision{detail:"server-verify-failed"}` at WARN. The chunk's request goes through this shared connect, and its new fail-open word joins `server-verify-failed` as a sibling `hook-decision` detail.

@history_item n=14 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the hook's instance check; the replay readers) — `viola hook` takes its instance only after `canonical` / `trusted`, before `diagnostics_level` and obs init; a refused or absent instance exits 0 with nothing read or written; SessionEnd's direct append only after the check; the hook's connect reads the snapshot through `read_snapshot_or_replay`, a replayed snapshot being `channel-unreachable`. Fixes the check order the request path must keep (`decision/frame-client-check-order`, `decision/hook-exits-on-untrusted-instance`, `decision/hook-fails-open-on-replayed-snapshot`) and rewrote `contract/hook-event/notification`'s precondition text the chunk now rewrites again.

@history_item n=15 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (`socket-dir-refused`; a client's refused socket directory; the peer euid on both sides) — added `socket-dir-refused` as a new closed word of `schemas/diag-line.v1.json`'s `hook-decision` detail enum, the hook writing one `hook-decision` at WARN with `decision_emitted:false` (`NotSent::SocketDir`); made both sides admit only a same-euid peer, the wrapper dropping a refused stream before any frame. The nearest precedent for the chunk's new closed fail-open detail word: a schema enum addition plus one WARN `hook-decision` line, exit 0 and empty streams.

@history_item n=16 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (Conventions; Established Decisions) — left `decision/protocol-version-bump-rule`'s except as the removals that kept every own-format `v` at 1 (ratified 2026-11-15T18-01-44-wrap), and cut the hook to one `--capture` arm, the `decision/hooks-fail-open` except. The bump rule says changing a field's meaning bumps `v`; turning `hook.event` from a notification into a request must be read against it, and the fail-open floor's one carve-out is the capture arm.

@history_item n=17 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** (Established Decisions; Conventions) — added StopFailure to the ordering spine (`contract/hook-tiers/ordering-spine`, `contract/hook-tiers/sync-spine`), mapped to `turn-ended` with a cause (`contract/hook-to-kind-map/stopfailure`, `contract/turn-end-cause/cause-set`). The order witness `hook_stop_failure_names_the_cause_of_each_cli_error_word` (tests/hook_events.rs) is this hook's case; StopFailure's event is one of the spine events whose order the chunk makes deterministic.

@history_item n=18 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** (Occupied Resources) — raised the shared root wait bound `WITHIN` from 7 s to 12 s and added `decision/test-sockets-under-short-tmp-root` (test channel sockets under a short `/tmp` root). The deterministic order witness the chunk builds will bind its test endpoint under that root and wait under that bound.

@history_item n=19 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** (Standard Contracts) — pinned that `wait` wakes by event kind alone and that `activity` and harness `prompt-submitted` lines never wake. A driver parked in `wait` reads the hook lines in their appended order, so an out-of-order pair reaches it as such; the chunk changes no line shape and so must leave these rows true.

@history_item n=20 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** (Standard Contracts; Established Decisions) — rewrote the driver relabel rows (`contract/hook-event/driver-relabel`, `contract/channel-methods/hook-event-driver-origin`) and added `decision/send-flight-lock`: the `hook.event` claim, the turn and wheel moves and a send's post-gate section (reads, link, `send-issued`, the paste) run under one wrapper flight lock. The hook's awaited append can therefore wait behind a send's paste holding that lock: this is the scope's measure (b), and the 750 ms deadline can pass while the frame sits queued.

@history_item n=21 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** (Conventions; Standard Contracts) — last rewrote two of the five wire rows the chunk re-writes: `contract/channel-methods/hook-event` and `contract/hook-event/notification` gained the optional `transcript` param, and `contract/hook-event/transcript` was added; ratified by the founder at 2026-11-17T05-21-35Z-wrap. The rewrite to the request form must carry the `transcript?` param and its session-start-only rule forward unchanged.

@history_item n=22 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** (Established Decisions; Standard Contracts) — added the fired-wake relabel to `decision/human-prompt-confirms-wheel-take`: an unsent human-filed prompt with no key since the last human prompt and a wake counted at the last turn end is relabelled `harness`, wheel kept (ratified 2026-11-22). This reads the count at the last turn end, so it depends on `turn-ended` landing before the next `prompt-submitted`; the residual names it as the relabel a reversed pair can break.

@history_item n=23 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** (Established Decisions; Design Philosophy) — bounded the paste at a compiled 5 s (`decision/paste-bound`, `decision/send-time-bound`), cut after its in-flight chunk, and reworded `decision/human-always-wins-wheel` to the in-flight chunk and closing marker. The 5 s paste is how long the flight lock can be held while a hook's `hook.event` waits for its claim: far above the hook's 750 ms, so a late append after the hook gave up is the case measure (b) must read.

@history_item n=24 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (Standard Contracts) — changed `contract/hook-event/appended-line` so that after a switch's respawn the old child's late `session-end` of the switched id is dropped once while the new child lives. A valid hook event is not always appended; the acknowledgement the hook awaits must be defined for a dropped event too (reply after the decision, nothing appended).

@history_item n=25 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (Established Decisions) — set `decision/hook-connect-deadline` standing (was provisional), the operator's own word. The 750 ms bound the request is now limited by is a ratified decision; reusing it for the awaited reply keeps it, and a different value would need the operator's word again.

@history_item n=26 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** (Standard Contracts) — wrote `contract/hook-event/kind` as the five hook kinds, never a wrapper kind such as `child-exited`, an invalid event not appended and an append failure `-32603`. The reply the hook now waits on for a refused kind and for a `-32603` must stay fail-open, exit 0 with no stream byte.

@history_item n=27 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** (Occupied Resources) — added `contract/viola-cli-arguments/hook-agent`: the hidden hook takes `--agent` with a fail-open refusal, the operator's own answer. The latest change to the hook's fail-open floor; the new unanswered-request arm must sit beside it without changing any other fail-open behaviour.
