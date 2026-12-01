@history_item n=1 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** (pre-push VM release, endpoint readiness, channel corr rules) — set the Log format rule that `channel-*` corr is null for an id-less `hook.event` notification and made `diag-line.v1.json` require `corr` everywhere else, and named `tests/support/ndjson.rs` as the one complete-lines reader. This is where `contract/log-event-corr/channel-request` and `decision/diag-line-schema-requires-corr` ("channel-request unless hook.event") come from. Once `hook.event` is a request with an id, both rows have to be rewritten, and so do the schema's exemption and any test that pins `corr:null` on the hook's channel-request line.

@history_item n=2 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** (forced panic and perf to the "Hook perf gate" tail) — first landed the hook fail-open matrix. Set the hook's own `SPINE_DEADLINE` at 750 ms against the gate's provisional 1.0 s, kept the matrix's `< 1.0 s` as the interim bound, and landed the concurrent-append check for the hook files. These are the roots of the hook's deadline, the fail-open floor and the appenders that the new request path waits on.

@history_item n=3 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** (`run --perf` built, four rows; forced panic on the real binary) — built the per-row hook perf gate (`gate --require perf`, one timed session through the real channel path, a zero-panic check) and `hook_forced_panic_fails_open_with_one_role_line_and_one_detail_line`. The host read `max` at 72.8–73.7 ms. Each spine hook now waits for the append, so this gate and its rows (`decision/perf-real-hook-path`, `decision/perf-panic-check`) are where the added latency shows. The panic case is one row of the fail-open matrix the new detail joins.

@history_item n=4 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** — named `viola_core::SPINE_DEADLINE` (1.0 s) as the perf gate's bound, read from the product constant. Set the hook's `CONNECT_DEADLINE` at 750 ms, asserted below it. This is the source of `decision/spine-deadline-single-source` and `decision/hook-connect-deadline`. The scope bounds the awaited request by this 750 ms deadline, and the headroom question (P3 measure (c)) is read against these two constants.

@history_item n=5 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** (five perf rows on an unstamped session) — moved perf to five required rows on one unstamped session, adding `pre-tool-use` on the unverified-CLI path, and set `--build-timeout=400` for mutants. This is the shape of `contract/perf-budgets/*` and `decision/perf-gate-spine-deadline` that the slower spine hooks must still pass.

@history_item n=6 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** (the fake agent quiesces its hooks before it exits; Path 5 and Path 2 span the running turn) — the fake agent now waits for a running hook and starts no other before it exits. A running turn refuses `send`, so tests end turns with a scripted Stop. The wrapper's running-turn mark reads event order, which is what the hook-order race can mislabel (residual `res-wmwjrte7`). The fake agent's sequential hook firing also bears on whether "awaiting the append orders the pair" holds.

@history_item n=7 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** (the torn append as landed) — the torn-append chaos case stops the wrapper and shortens the log, the reader counts three names, and the next append heals onto a fresh line with one `state-recovered` line. The scope leaves what the wrapper appends and the line shape out of bounds, so the append the hook now waits on keeps this heal behaviour (`decision/chaos-tests-required`, `decision/complete-lines-reader`).

@history_item n=8 marker=2026-10-20-epoch-5-cleanup
**2026-10-20-epoch-5-cleanup** (the headroom floor, the hook hangup named) — on Unix every command the fake agent spawns, each hook, runs in a process group of its own, so a PTY hangup no longer cuts a `viola hook`'s exit-time coverage write (`decision/fake-agent-children-own-process-group`). A hook that now lives longer, waiting on the reply, widens the window this guards.

@history_item n=9 marker=2026-10-25-windows-endpoint-admission
**2026-10-25-windows-endpoint-admission** (scoped log captures through with_scoped_default) — every scoped log capture in the root bin's unit tests goes through the pinned-dispatch helper, so no line is lost. A unit case that asserts the new fail-open detail on a hook line must capture through this helper (`decision/scoped-capture-pinned-dispatch`).

@history_item n=10 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (hook fail-open matrices' impostor rows; root bin's server-check unit cases; hook perf rows with the server check) — named the matrices `hook_fails_open_silently_within_the_spine_bound` and `hook_dialog_tier_fails_open_silently` and added impostor rows, each logging one `hook-decision` line with a closed `detail`. Added `ask_writes_no_frame_to_a_server_that_is_not_the_recorded_wrapper`, and the SessionEnd direct-append fallback when its check fails (`decision/session-end-direct-append`). Perf read 2.2–2.4 ms with the check. This is the precedent for adding a fail-open cause with its own closed detail word and for keeping it under the 1.0 s `Instant` bound. The SessionEnd fallback is a path the new waiting delivery must not break.

@history_item n=11 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the hook's instance check; hook perf rows with the instance check; remove-the-guard witnesses bounded by `WITHIN`) — the hook's event and dialog paths run the instance check first, and a replayed or absent snapshot reads `channel-unreachable`, failing open. The hook fail-open line-cases run in a viola-made dir (`Env::Made`; `decision/hook-line-cases-in-made-instance-dir`). Perf read up to 3.3 ms. Trap: a remove-the-guard witness whose neutralised guard lets a product process start needs a `WITHIN`-bounded spawn, because one hung 27 minutes. The order witness's "fails on today's tree" control is exactly such a witness.

@history_item n=12 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (`channel-response`'s closed `detail` and the wire bodies) — closed `channel-response` `detail` to `unsupported-version` · `invalid-params` · `release-from-driver`, on both the server's and the client's line at WARN. The seven `ProtocolError` bodies stay literal, and `-32603` is `internal error` / null. A `hook.event` request now gets a reply and a client-side response line, so these closed rows (`contract/channel-response-detail/*`, `contract/wrapper-channel/*`) bind what the hook logs and reads back.

@history_item n=13 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (a wrapper lost under an open call; MCP's lost-cause witness) — added `endpoint-lost` with `during:"call"` for a wrapper lost while a call is open. The lost-wrapper fault is a real kill (`kill_wrapper`, `tests/support/start.rs`), never a double (`decision/real-process-faults`). This is the precedent for the new state of a hook with an open request whose wrapper goes away, and for how a test drives it.

@history_item n=14 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the hook's two new fail-open causes; the timed hook path's two checks) — added `socket-dir-refused` and other-euid `server-verify-failed` hook fail-open causes, each logging one `hook-decision` line at WARN with a closed `detail` and `decision_emitted:false`. Put both checks in the timed path, with `max` 2.8 ms under `SPINE_DEADLINE`. This is the closest precedent for this chunk's new closed fail-open detail word and for where its hook-line and perf witnesses go.

@history_item n=15 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — narrowed `contract/viola-hook/exit-code`, `contract/viola-hook/stdout` and `decision/hook-deadline-driver` to `viola hook <event>` alone, and left only the `hook <event> --capture` arm ahead of the instance check. These are the current wordings of the hook rows that must stay true when the hook waits for its reply.

@history_item n=16 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — registered StopFailure as the tenth hook event with a synthetic payload and no ledger row. Added `cause` to `contract/event-data/turn-ended`, and an API-error turn end clears the running turn (`contract/viola-send/turn-running`). This is the origin of the StopFailure path that `hook_stop_failure_names_the_cause_of_each_cli_error_word` (`tests/hook_events.rs`) drives, the case this chunk turns into its order witness.

@history_item n=17 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — made the turn-end `cause` one of nine closed words (`contract/event-data/turn-ended`). The witness case reads one cause per CLI error word in strict order, and one run read two of the 15 swapped. That set is the data the ordering witness asserts on.

@history_item n=18 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — moved `WITHIN` and the root wait bound from 7 s to 12 s and the mutants default kill from 10 s to 15 s, still below cargo-mutants' 20 s floor (`decision/root-wait-bound`, `decision/within-7s-wait-bound`, `decision/mutants-kill-below-cargo-mutants-timeout`). These are the bounds any new order or fail-open witness waits under, and a stated departure from "never raise the default".

@history_item n=19 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — `contract/event-log/start-wheel-record`: where folder-trust keys pass, a human-input wheel line comes before session-start. Added `decision/start-lines-read-from-start-offset`. An order witness that reads hook records from `events.ndjson` has to read from its own start's offset and allow for these interleavings.

@history_item n=20 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — added `decision/fired-wake-keeps-wheel`, the relabel of a keyless human-filed prompt-submitted that keys on the last turn end. Also added the fake agent's `--stop-crons` and `--wake-after-ms`. This is the fired-wake relabel the residual names as order-sensitive: a reversed Stop/UserPromptSubmit pair can mislabel it, so it is a candidate consumer to witness.

@history_item n=21 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — added `contract/viola-send/during-a-blocked-paste`: a hook record made during a blocked paste lands within the 5 s paste bound. Added the paste-cut refusal rungs and the fake agent's `--stop-reading`. This is the exact case behind P3 measure (b). A hook now waiting for the append can be held up to the paste bound, far past its 750 ms deadline, so this row and the new fail-open arm meet here.

@history_item n=22 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — added a wrapper `lineage` line between `wheel` and `session-start` in `contract/run-start-events/order` and `contract/boot-readiness/events`. This began the wrapper-written start records that a reordered hook append could interleave with.

@history_item n=23 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — `contract/run-start-events/order` now reads wheel, lineage, launch, an optional window line, then the hook's session-start. This is the current start order, which mixes wrapper-source and hook-source lines and which the hook delivery change must leave intact.

@history_item n=24 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — added the fake agent's `--session-end-on-term` (it fires SessionEnd and waits for its hook on SIGTERM), `decision/events-read-after-stop-keeps-the-home`, and the killed-wrapper rule that a dead pid is not a gone endpoint. These bear on SessionEnd's delivery under the new request form and on how a witness reads the log after stopping a wrapper.

@history_item n=25 marker=2026-11-17-booted-wrapper-does-not-outlive-its-test
**2026-11-17-booted-wrapper-does-not-outlive-its-test** — every long-lived viola child a root test spawns is tied to its test thread by a parent-death kill, held by a census (`decision/no-untied-viola-spawn`). A new order witness that boots a wrapper or drives hooks must spawn through the tied helpers.

@history_item n=26 marker=2026-12-01-hook-and-readiness-seam
**2026-12-01-hook-and-readiness-seam** — the adapter seam put the hook behind the contract and added `decision/control-edit-still-compiles`: a remove-the-guard control edit must still compile. This chunk reshapes the same hook delivery path, and its "fails on today's tree" control must follow this rule.
