@history_item n=1 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** — Part 1 of this seam added `+ decision/viola-agent-emits-no-telemetry`: the `viola-agent` contract crate emits no log line or span and has no log target. It is PROVISIONAL on the delegate's word (OF-3), and that word is still owed (`cry-gefgqk4y`). Part 2 grows the `Agent` trait with hook, dialog, readiness, send and listing methods, so every new method must stay telemetry-free in `viola-agent`. Lines stay at the call sites in `src/` and in `viola-agent-claude`.

@history_item n=2 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — (Kept) A proposal to make `viola-pty` and `viola-agent-claude` tracing-free was rejected as sequencing, because obs requires seam spans at every crate seam. This is the precedent for where spans sit once parse and readiness code is reached through the adapter. The `viola_agent_claude` target stays in `VIOLA_TARGETS`.

@history_item n=3 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** — Fixed the INFO filter's seven `VIOLA_TARGETS` (`viola_agent_claude` among them; `viola_agent` absent). This matches `decision/viola-crates-log-at-info`. The scope keeps "the tracing target list" in the host half's allow-list, so the seam must not move or rename a target.

@history_item n=4 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — G2 exempts from its count only a panic line whose `panic_location` is exactly `src/cmd/hook/seam.rs:<digits>`, and the hook perf rows were built (`run --perf`, `gate --require perf`). Trap: a hook refactor that moves or renames the panic seam file breaks G2's exemption. Hook latency stays bound by the spine gate.

@history_item n=5 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — Landed hook events as normalised kinds: `session-start{source:"hook"}` is record three, sent through `hook.event`. The D-28 concurrent hook-file appends and the spine deadline (with the hook's own connect deadline below it) frame the hook path whose parse this chunk moves behind the contract.

@history_item n=6 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** — Fixed the `corr` rules the hook and dialog lines carry. `hook-invoked` never requires corr. A dialog `hook-invoked` before `dialog_id`, and a `hook-decision` with `detail`, may be null. `channel-*` corr is null for an id-less `hook.event`. These underlie `contract/corr-by-event/hook` and `contract/process-log-corr/hook-*`, which must not change.

@history_item n=7 marker=2026-09-29-t15-07-57-wrap
**2026-09-29-t15-07-57-wrap** — The Decisions Log migration lifted D-07 into the body. A dialog hook's `invoked_at` is its true start, and non-dialog and pre-`dialog_id` hooks emit `hook-invoked{corr:null}` at once. This is the origin of `decision/dialog-hook-invoked-after-response`, which the dialog path behind the contract must keep.

@history_item n=8 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** — Made the hidden `hook --capture` arm uninstrumented by design (no `VIOLA_*` read, no obs init, no hook lines). This is §10's bounded exemption 5. The arm lives in `src/cmd/hook.rs` with verify's host half, so the seam split must leave it running ahead of the instance check and unlogged.

@history_item n=9 marker=2026-10-05-dialog-rows-and-re-probe
**2026-10-05-dialog-rows-and-re-probe** — With `--answers`, the capture arm prints one product-built decision body for a dialog event and nothing on any failure (`contract/hook-stdout/capture-arms`). The decision body's builder is shared between the capture arm and the dialog path that moves behind the contract.

@history_item n=10 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — Retired the statusline arm, its spans and its codes. The hook keeps one capture arm (`~ decision/hook-instance-check-before-obs-init`, `~ decision/hidden-capture-arms-uninstrumented`, `~ decision/hook-capture-arms-unlogged`). Hook stdout became the decision body only (`~ decision/hook-stdout-decision-body-only`, `~ contract/stdout-by-role/hook`). `hook_event` went to nine names, and `statusline` is now an unknown hook event. The parse moved behind the contract must keep that word unknown.

@history_item n=11 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — `~ contract/diag-line-fields/hook-events`: `hook_event` gained `stop-failure`, making ten closed names. The StopFailure hook is the subject of carried freight `cry-q23354ui` (the 15 turn-end causes test). Any order fork the phase decides touches this hook path.

@history_item n=12 marker=2026-11-16T06-05-33-wrap
**2026-11-16T06-05-33-wrap** — Ratified on the founder's word: StopFailure stands with no ledger row and no verify probe, and the send confirmation's trailing-whitespace-only tolerance is final (`contract/confirm-window-close/ordinary-send`). A leading trim waits for a live reading. The moved confirmation must not widen the match.

@history_item n=13 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — `+ contract/parse-rejected-detail/unknown-value`, `+ contract/parse-rejected/hook-stdin-unknown-value`, and `~ decision/parse-failures-unknown-counter` / `~ decision/parse-failures-surface-as-unknown` (except). A StopFailure error word outside the CLI's 13 writes one WARN `parse-rejected{parser:"hook-stdin", detail:"unknown-value", count:1}` and is delivered as `api-error`, never `unknown`. If the hook-stdin parser moves into the Claude adapter, this one line and its writer must survive.

@history_item n=14 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — This is the precedent for a seam's parse-failure telemetry. A new parser word (`hyprctl-json`) took its own `parse-rejected` rows and an exception in `decision/parse-failures-*`, and `hyprland` joined the closed `decision/span-naming` area list. The adapter seam adds no area or parser word unless it has an emitter and a row.

@history_item n=15 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — (`w5oiucs6`, `zcus5hhs`) Every hook arm but `--capture` runs the instance check before `read_diagnostics_level` and obs init. A refused or absent instance exits 0 with nothing read or written (`decision/hook-refused-instance-silent`, `decision/hook-silent-without-trusted-instance`). Hook `connect` reads the snapshot through `read_snapshot_or_replay`. The check sits inside the timed spine path. The hook's order (check, then obs init, then parse) must hold when the parse moves to the adapter.

@history_item n=16 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** — The hook's event and dialog paths share one `connect` inside `hook.handle` (`read_snapshot`, `connect_by`, `verify_server`). Its failure is `hook-decision{detail:"server-verify-failed"}` and fails open. On the dialog path, `hook-invoked{corr:null}` comes first. The captured-span guard `hook_refuses_an_unverified_server_inside_hook_handle` pins the refusal inside `hook.handle`, so it constrains how `src/cmd/hook.rs` may be split.

@history_item n=17 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — (`zcfso7re`, `z5xwucjh`, `vipsbci5`) Hook `connect` became `read_snapshot_or_replay`, `check_endpoint_dir`, `connect_by`, the euid decision, then `verify_server`. A refused socket directory is one `hook-decision{detail:"socket-dir-refused"}` at WARN inside `hook.handle`, and `hook_refuses_a_loosened_socket_directory_inside_hook_handle` guards its place. These are host-side channel steps, not agent behaviour, so they stay outside the adapter.

@history_item n=18 marker=2026-11-27-epoch-5-cleanup
**2026-11-27-epoch-5-cleanup** — `~ decision/spine-hook-budget`: the spine hooks and `pre-tool-use` complete under the 1.0 s spine deadline (the word "provisionally" was dropped). This binds the `cry-q23354ui` fork: making `viola hook` wait for the append is a latency change that this row and the `run --perf` hook rows must absorb.

@history_item n=19 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — `~ contract/run-start-events/order`, `~ decision/product-order-from-events-log`, `~ decision/events-stream-never-rotated`. These are the order promises the events log makes, read from a start's own lines. The `cry-q23354ui` fork needs to know whether a master row promises an event order: these rows promise the start order only, and `decision/deterministic-event-emission` keys on hook events and offsets.

@history_item n=20 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** — The vt100 panic is caught on `run`'s feed thread in `src/run/gate.rs`, around each feed and resize. Each poisoning gives one `parse-rejected{parser:"vt100-feed", detail:"panicked"}` at WARN, and `run` continues (`decision/vt100-panics-contained`, `decision/vt100-feed-panic-contained`). The gate's readiness predicate moves behind the contract, but the catch and its line must stay on the feed thread.

@history_item n=21 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** — `vt100-feed` `oversize` was added (a dropped copy poisons the model, one line per episode). `tests/chaos_feed_panic.rs` witnesses the contained panic and the `input-not-ready` refusal that follows. That test belongs to the suite that must stay green with no expectation edited.

@history_item n=22 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — `+ decision/standing-modal-reading-uninstrumented`: the gate's standing-modal reading writes no line, span field, event or detail. A standing modal refuses `input-not-ready`. The same wrap ratified the paste-write-bounded rows (`decision/send-cut-mark-uninstrumented`, `contract/send-refused-detail/paste-cut`, `contract/send-log-line/detail`). Screen signatures stay in the Claude adapter, still uninstrumented.

@history_item n=23 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — `+ decision/browser-tools-prompt-reading-uninstrumented`. Reading the CLI's browser-tools prompt as a modal is a screen signature with no telemetry of its own. It is one of the Claude-specific readiness readings that stays compiled in the adapter.

@history_item n=24 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — `send-confirmed.duration_ms` runs from the send's arrival and includes the readiness gate's wait (up to `GATE_MAX_WAIT`). Routing the gate through the contract must not move where the clock starts.

@history_item n=25 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** — `turn-running` covers a running turn or another send in flight. The running turn is in-memory wrapper state that writes no event, span or line of its own, and its refusal has no cursor (corr is the end offset) and no `send-issued`. This is the base of `contract/send-refused-detail/turn-running`.

@history_item n=26 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — `~ contract/confirm-window-close/ordinary-send` (prompt equality with a trailing-whitespace tolerance) and `~ contract/send-refused-detail/turn-running`. Here the turn read, link record, `send-issued` and paste run under one flight lock, and a turn arriving after the paste goes undetected. The delivery confirmation moving behind the contract must keep both.

@history_item n=27 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — `~ contract/send-refused-detail/turn-running` gained a third cause: a switch standing from its request until the new child's session-start. The send gate reached through the contract keeps this cause with no new field.

@history_item n=28 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** — Introduced the compiled local-command list in `send`. An unconfirmable send opens no `run.confirm_window`, ends at `pty.paste_write`, and logs one `send-issued` plus one `send-confirmed{confirmed:false}`. `/clear` on a verified CLI closes on the `session-start` of cause `clear`. The local-command list and post-conditions are what `src/run/send/classify.rs` hands to the contract.

@history_item n=29 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — `/compact` closes on the same-session `session-start` of cause `compact`. Its window is `COMPACT_CONFIRM_WINDOW` (40 s), against 10 s for every other confirmed send, and `window_ms` reads `SendSlot::window()`. These are the post-conditions in `slot.rs` that the contract must reproduce exactly (`contract/confirm-window-close/compact`, `contract/send-span-attributes/window-ms`).

@history_item n=30 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — `~ decision/compact-confirm-window` moved from provisional to standing on the operator's word (40 s for `/compact`, 10 s otherwise). The compact window is no longer a soft value the seam could re-tune.

@history_item n=31 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — Added excepts to `decision/claude-internals-not-a-contract`, `decision/transcripts-not-a-contract`, `decision/refusal-telemetry`, `decision/deterministic-event-emission` and `decision/deterministic-emission`. Also `~ contract/send-path-log-events/event-order`, `~ contract/send-log-fields/hook-invoked`, `~ contract/send-refused-detail/no-prompt-submitted` and `+ decision/transcript-echo-read-uninstrumented`. The transcript echo read (`src/run/send/echo.rs`) is the one ratified transcript read: it writes no line or span and its result shows only as `send-confirmed` inside `run.confirm_window`. It is a Claude behaviour, so it belongs behind the adapter, with these excepts unchanged.

@history_item n=32 marker=2026-11-17T05-21-35Z-wrap
**2026-11-17T05-21-35Z-wrap** — The founder ratified the local-command-delivery rows (the claude-internals, refusal-telemetry, transcripts, event-order and deterministic-emission excepts). The echo-confirmation exceptions are standing, not provisional.

@history_item n=33 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — `+ contract/confirm-window-close/context`: `/context` closes on a new local-command-stdout tag within the fallback window. On an unverified CLI, or before the transcript exists, it is unconfirmable. This is one more listed-command post-condition the contract must carry.

@history_item n=34 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — `+ contract/confirm-window-close/failed-snapshot-write`. A claimed `/clear` or `/compact` session-start whose snapshot write fails leaves the send unclaimed and ends as `no-prompt-submitted` at the window deadline. This is slot behaviour that must not change when the confirmation moves.

@history_item n=35 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — Added `paste-cut` to `contract/send-refused-detail/refusal-reason-words` and `contract/send-log-line/detail`, plus `+ decision/send-cut-mark-uninstrumented`, `+ contract/send-refused-detail/paste-cut` and `~ contract/send-path-log-events/event-order` (no hook awaited for a cut paste). Three run PTY threads now run under `catch_unwind` (`decision/run-threads-inside-catch-unwind`, `decision/panic-caught-at-every-role`). The send path behind the contract must keep these lines and the paste writer's panic handling.

@history_item n=36 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** — Added the `empty-text` refusal detail, written by each deciding side (`contract/send-refused-client/empty-text`, `decision/send-refused-by-each-deciding-side`). Validation details are logged by client and wrapper alike without the text, so the send validation reached through the contract must keep both sides' lines.

@history_item n=37 marker=2026-10-09-inner-cr-and-crlf-in-a-sent-text
**2026-10-09-inner-cr-and-crlf-in-a-sent-text** — `text_bytes` is the typed text's length (CR LF pairs and lone CRs counted as one LF, trailing CR and LF removed) on `pty.paste_write` and `send-issued`. This is `contract/send-span-attributes/text-bytes`. The normaliser's move must not change the value.

@history_item n=38 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** — The first narrowing of `text_bytes` to the typed text (without trailing LF), on the founder's ruling. It is the precedent behind the current `text_bytes` rule (`decision/sent-text-never-logged`, `decision/no-text-in-telemetry`).

@history_item n=39 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — `+ decision/wheel-typed-mark-uninstrumented`: the stdin typed mark and the held wakes count are in-memory wrapper state with no span or line. They feed the send gate's `human-typing` refusal (`contract/send-refused/human-typing`).

@history_item n=40 marker=2026-10-10-session-links
**2026-10-10-session-links** — The implicit link is recorded inside an issued `send` (directly before `send-issued`) or a taken `answer` (before `dialog-answered`). A failed record is `-32603`: nothing is issued, or the dialog stays held with no `dialog-answered` (`contract/answer-link-record/failure`). The send and dialog bodies moved through the contract must keep this placement.

@history_item n=41 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — The dialog expiry belongs to the wrapper. It appends `dialog-expired` and writes `dialog-answered{deadline_hit:true}`. The hook, handed `null`, writes `hook-decision{decision_emitted:false}`. The hook's own `deadline_hit:true` comes only from its backstop at `DIALOG_HOLD_MAX + 5 s`. The start reads `dialog_hold_s` (`contract/config-json/dialog-hold-s`, `contract/events-log/dialog-expired`, `contract/hook-decision/deadline-hit`). This is the dialog hold in `src/run/dialog.rs`, which moves behind the contract.

@history_item n=42 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — `dialog-answered` carries `from` / `from_trust` only on an answer that carried a `from`, absent otherwise and on the expiry line. This is `contract/dialog-log-fields/dialog-answered`, to keep as the answer body moves.

@history_item n=43 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — Added `parse-rejected{parser:"ledger-stamps"}` `strict-modes-failed` (an unreadable ledger reads as unverified). `pre-tool-use` (the dialog hook) joined the perf gate as the fifth hyperfine row. The dialog's `unverified-cli` path and the hook perf rows both bound this chunk.

@history_item n=44 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — `run::agents::read_logged` writes the `agents-probe` pair for `list`, for revive's session-live reading and for verify's Run B. `run_bounded` and `run_capped` stay unlogged. `oversize` became a `claude-agents-json` detail. `src/run/agents.rs` is the listing this chunk reads through a neutral row type: the pair, its subject and the `parse-rejected{claude-agents-json}` line must keep their writers and files.

@history_item n=45 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — The `agents-probe` pair added a writer, `viola mcp`'s `list` tool, into `mcp.ndjson`. The listing behind the contract keeps that writer.

@history_item n=46 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `~ decision/session-live-check-fails-open` (a failed, oversize or malformed agents read passes revive's and adopt's check) and `~ contract/diag-subject/agents-probe` (adopt's session-live reading is a writer). These are callers of the live-session listing that must keep failing open with the same lines.

@history_item n=47 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — `~ contract/diag-subject/agents-probe` (viola console's agents thread writes the pair into `console.ndjson`) and `+ decision/console-agents-probe-volume`. Another consumer of `src/run/agents.rs` whose lines must not move with the neutral row type.

@history_item n=48 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — `list` opens `cli-<name>.ndjson` only after its scan passes and only under a `VIOLA_NAME`, under span `cli.list`. A refused scan writes no line. `src/cmd/list.rs` is one of the files whose `viola_agent_claude` names this chunk removes, and its log shape must stay as built.

@history_item n=49 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — `viola_agent_claude::Refusal` was folded into `AgentError`, bringing the `thiserror` derives to nine with fixed messages (`decision/typed-errors-fixed-display`). A new error type for the contract's methods would move the census and must keep a fixed `Display` that interpolates nothing (`decision/error-messages-interpolate-nothing`).

@history_item n=50 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — Re-worded the `thiserror` derive census to the product sources (`src` and `crates` outside `crates/viola-e2e`), still 9. Any derive the seam adds is counted by this rule.

@history_item n=51 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (`uo5ljwnp`) The `viola-agent-claude` entity reads "child program resolution", and `AgentError`'s named variant is `ProgramNotFound` alone. This is the current obs description of the adapter crate whose surface this chunk widens.

@history_item n=52 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — Gave `decision/claude-internals-not-a-contract` and `decision/refusal-telemetry` their current excepts, and widened `~ decision/claude-boundary-only-instrumentation` with the start's trust-record line. These Claude host-half writes (verify, the trust record) stay out of the seam on the scope's allow-list. The excepts' wording carries both the host half and the echo read that moves.

@history_item n=53 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — `~ decision/claude-internals-not-a-contract`: the CLI's bundle strings (the MCP client's tool-call bound) are never read as a contract. This row binds what the adapter may claim to know about Claude.

@history_item n=54 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — `~ decision/env-names-only`: the hook capture arm's env-names file joins the names-only rule. The capture arm stays in the host half, but its SessionStart filing sits in `src/cmd/hook.rs` beside the parse this chunk moves.
