@history_item n=1 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** (amd-morwrsmt, corr required rules) — made `corr` null on `channel-*` lines for the id-less `hook.event` notification, and made `schemas/diag-line.v1.json` require `corr` on `channel-request` unless `hook.event`, and on `channel-response` unless -32700/-32600. Why it matters: once `hook.event` is sent as a request it carries a JSON-RPC id. The `hook.event` exemption in the schema's corr-required rule and `contract/corr-by-event/channel` (one of the five wire rows to re-write) both rest on this entry. The test-plan §3 Log format is the bound twin and must move with it.

@history_item n=2 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** (amd-3nvpultt) — made `session-start{source:"hook"}` record three, sent through `hook.event`. Landed the concurrent-append check for the hook files (8 processes, D-28). Recorded the hook's provisional 750 ms connect deadline below the 1.0 s spine gate. Why it matters: this is where the 750 ms hook deadline the scope bounds the request by is recorded, and it shows the start's product order already depends on `hook.event` appends.

@history_item n=3 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** (amd-rc2od335, perf rows built) — built the hook perf rows, judged by `gate --require perf` on `target/agent-run/artifacts/perf-<hook>.json`. Added G2's exact-path exemption for the seam panic in `src/cmd/hook/seam.rs`. Why it matters: research measure (c) reads today's spine-hook numbers from these rows, and a waiting hook gets slower inside the gate they enforce.

@history_item n=4 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** (amd-agqcchpr, raw backtrace frames) — a forced-panic hook once ran 1.50 s against the 1.0 s spine bound because symbolising frames cost 351 ms, which is why backtraces are now raw frames. Why it matters: this is a precedent for added hook latency breaking the spine budget. The append wait is new time inside that same bound.

@history_item n=5 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** (amd-b7lxppqj) — the perf gate went to five hyperfine rows, `pre-tool-use` included, each required by name. Why it matters: these five rows are the timed spine hooks whose max must stay under the deadline once each one waits for its append.

@history_item n=6 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** (amd-s5eu6xzl) — the hold's expiry moved to the wrapper. On a `null` reply the hook writes `hook-decision{decision_emitted:false, deadline_hit:false}`, and the hook writes `deadline_hit:true` only at its own backstop read timeout (`DIALOG_HOLD_MAX + 5 s`). Why it matters: this is the dialog path's waiting precedent that the scope says to re-read. It also shows how `deadline_hit` is reserved for a hook's own read timeout and how a `null` wrapper reply is read, both of which the new unanswered-request fail-open arm must fit.

@history_item n=7 marker=2026-09-29-t15-07-57-wrap
**2026-09-29-t15-07-57-wrap** (amd-rxeb74yg, D-07 lifted) — a dialog hook's `invoked_at` is its true start, and non-dialog and pre-`dialog_id` hooks emit `hook-invoked{corr:null}` at once. Why it matters: the event-path hook lines keep `corr` null, which binds how the request-form event path writes `hook-invoked`/`hook-decision` (`contract/corr-by-event/hook`, `decision/dialog-hook-invoked-after-response`).

@history_item n=8 marker=2026-10-10-statusline-pass-through
**2026-10-10-statusline-pass-through** (amd-ae53fcub) — set the closed `hook-decision` fail-open codes at seven, `deadline` among them. The statusline arm used `deadline` for the bound on the user's command, not for a dialog deadline. Why it matters: `deadline` is an existing closed word with its own history of meanings. The new "past the deadline" fail-open detail must either reuse it or add a new member, and that choice has to be made explicitly.

@history_item n=9 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (amd-bp4wht3l and siblings) — retired `contract/hook-decision-detail/statusline-codes` and the statusline arm, and dropped `hook_event` to nine names. The capture arms went from two to one. Why it matters: since then no live arm writes the `deadline` fail-open code, so a new hook-event deadline word would be its first writer since this removal (see `contract/hook-decision-detail/fail-open-codes`).

@history_item n=10 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (amd-kym7fwce, `hook-decision` 7 to 8) — added `socket-dir-refused` to the `hook-decision` fail-open codes, counted from the schema enum's members. Why it matters: this is the most recent precedent for adding a closed fail-open word. The schema's `hook-decision` `detail` enum gains a member and the counts in `contract/hook-decision-detail/fail-open-codes` move with it.

@history_item n=11 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (amd-zcfso7re, socket directory at the hook; amd-z5xwucjh, timed path) — hook `connect` became `read_snapshot_or_replay` › `check_endpoint_dir` › `connect_by` › `peer_admitted` › `verify_server`, and each refusal is one WARN `hook-decision` with no frame. Perf read means of 2.0–2.3 ms and a max of 2.8 ms over the five hook rows. Why it matters: this is the pre-frame chain the request form sends after, and today's perf baseline for the headroom under 750 ms and `SPINE_DEADLINE`.

@history_item n=12 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (amd-j7aomtnl, refused peer dropped) — the wrapper drops a stream from a refused peer euid on the accept thread with no line, and the peer reads end-of-file. Why it matters: a hook waiting on a `hook.event` reply can now meet EOF with no answer. That case belongs to the new no-answer fail-open arm and has no wrapper-side line to join against.

@history_item n=13 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (amd-xazfoiei, amd-eocbfgyz, amd-qev33uff) — `viola hook` writes `hook-decision{detail:"server-verify-failed"}` at WARN. The event and dialog paths share one `connect` inside `hook.handle`, and a SessionEnd whose check fails takes the direct `append_session_end`. The server check sits inside the timed spine path. Why it matters: these are the shared connect and fail-open shapes the request-form event path keeps. The SessionEnd direct-append fallback is something else that depends on how the event path delivers (research measure (d)).

@history_item n=14 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-w5oiucs6, amd-zxm2sqyg, amd-zcus5hhs, amd-477gj7qu) — the hook's instance check runs before obs init: a refused instance exits silently with no line and no frame. A replayed or absent snapshot fails open as `channel-unreachable`, with SessionEnd taking its direct append. The instance check is in the timed path (max 2.5/2.4/2.4/2.4/3.3 ms). `state.snapshot_recover` sits under `hook.handle`. Why it matters: these are the fail-open floor the new arm must leave unchanged, and the timed-path baseline the added wait sits on.

@history_item n=15 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-f2xmjszb, channel-response detail closed) — closed `channel-response`'s `detail` to `unsupported-version`/`invalid-params`/`release-from-driver`, on `-32602` only. Why it matters: the new fail-open word belongs on the hook's own `hook-decision`/delivery line, never on a `channel-response` line, whose detail enum is closed. The request's response lines carry only `result_class`/`error_code`.

@history_item n=16 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (amd-5d5ziqzc, where -32603 is proved) — no failpoint drives a `-32603` in a scanned home, and the unit layer holds that fault. Why it matters: a `hook.event` request whose wrapper append fails could now be answered `-32603` back to a waiting hook. Covering that fault follows this precedent: proved at the unit layer, not in a scanned home.

@history_item n=17 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** (amd-lgiosyn4) — `channel-response` logs `method` only for a name on the closed method list. Why it matters: the request form of `hook.event` now writes a `channel-response` pair, and its `method` key depends on `hook.event` being on that closed list.

@history_item n=18 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** (amd-trr6pu6x) — `state-recovered{detail:"torn-line-healed", file:"events.ndjson", offset}` is written by the process whose append healed, with none from `try_append_event` under a held lock. Why it matters: this is the wrapper's `events.ndjson` append path that the hook now waits on. A healed append still writes its line before the reply.

@history_item n=19 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (amd-k7ixdpoh, OS target Linux) — append atomicity is POSIX `O_APPEND` alone, and the concurrent-append check runs on `ubuntu-latest`. Why it matters: `decision/log-append-atomicity` and `decision/shared-log-files-concurrent-append` cover concurrent hook writers to the role file. They are about the log file, not the ordering of `events.ndjson` appends this chunk mends.

@history_item n=20 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** (amd-jyfsqyis) — the running turn is in-memory wrapper state, marked by a `prompt-submitted` and ended by `turn-ended`/`session-start`/`session-end`, with no event, span or line of its own. Why it matters: the race's hypothesised harm is that a reversed hook pair in `events.ndjson` mislabels this turn state. The fix changes how the hook delivers, not the wrapper's turn or wheel instrumentation.

@history_item n=21 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** (amd-cuupwpkv) — `turn-running` covers only a turn the wrapper knows of before the paste, under one flight lock. A turn whose UserPromptSubmit arrives after the paste stays undetected. Why it matters: research measure (b) asks what a hook does when the paste holds the flight guard up to 5 s past its deadline, and whether a late append then lands out of order.

@history_item n=22 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** (amd-wjhwsv6p) — added `decision/wheel-typed-mark-uninstrumented`: the wheel's typed mark and held wakes count are in-memory and uninstrumented. Why it matters: the fired-wake relabel named in the race's mechanism reads hook order through this uninstrumented state, so the order witness has to be read from `events.ndjson`, not from any log line.

@history_item n=23 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** (amd-ls7lyzkg, amd-b3kn6ucj) — the start product order is verified from that start's own lines of `events.ndjson`. The events stream is never rotated or rewritten, and a reused name keeps the earlier starts' lines at its head. Why it matters: a deterministic order witness must read the pair from that run's own lines and never assume they are the head of the log (`decision/product-order-from-events-log`, `decision/events-stream-never-rotated`).

@history_item n=24 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (amd-xp7a45vz) — the start product order became `wheel{cause:"start"}` then lineage then launch, before `session-start{source:"hook"}`. Why it matters: this is the current text of `decision/product-order-from-events-log`. The hook's `session-start` append, which now waits on the wrapper, is the step in that order this chunk's delivery change touches.

@history_item n=25 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** (amd-sbykmd3j) — added an exception to `decision/deterministic-event-emission` (a local command's echo keyed on the transcript tag). The send path's event order names which hook lines a send awaits. Why it matters: emission is keyed on hook events and `events.ndjson` offsets, so the order in which hook appends land is exactly what that determinism rests on.

@history_item n=26 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** (amd-eidfhtgr) — `hook_event` gained `stop-failure` (ten closed names). Why it matters: the StopFailure hook is the subject of `hook_stop_failure_names_the_cause_of_each_cli_error_word`, the test the scope makes the race's witness.

@history_item n=27 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** (amd-nouzwb5y, amd-lqfol5pf) — added `parse-rejected{parser:"hook-stdin", detail:"unknown-value"}` for a StopFailure error word outside the CLI's 13, while the event is still delivered as an api-error turn end. Why it matters: this is the delivery path and line set of the witness test, whose 15 causes once read two swapped. Its codes-only line must keep its place when delivery becomes a waited request.

@history_item n=28 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** (amd-vyykzxnd) — `decision/hook-lines-required` gained the exception that a hook given an agent word outside the closed set writes neither line. Why it matters: this is the latest wording of the row requiring `hook-invoked`/`hook-decision` on every trusted hook. The new fail-open arm must still write both lines within this rule.

@history_item n=29 marker=2026-11-27-epoch-5-cleanup
**2026-11-27-epoch-5-cleanup** (amd-6qygssc5) — `decision/spine-hook-budget` was ratified at 1.0 s, no longer provisional. Why it matters: the hook's own 750 ms deadline and the added append wait must both fit under this now-standing bound (research measure (c)).

@history_item n=30 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (amd-vzibbx6o, amd-rg4iquwi, amd-2nptbhad, amd-2hfcr52l) — narrowed the additive-only schema rules to "must not rename or remove a field the product still emits". Why it matters: adding the new fail-open detail word and re-writing the `hook.event` corr rule are additive under `decision/diag-schema-additive-only` and its siblings, and each needs its schema enum and the bound test-plan copy moved together.

@history_item n=31 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** (amd-t5wp7qe7) — a `/clear` confirmation waits for the session-start hook's `hook-invoked{hook_event:"session-start", corr:null}`, and the confirm window closes on that hook's product line. Why it matters: send confirmation depends on hook appends arriving in order. Making the hook wait for its append changes when these confirming lines land relative to the window.
