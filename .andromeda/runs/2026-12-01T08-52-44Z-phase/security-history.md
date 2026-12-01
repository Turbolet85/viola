@history_item n=1 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** (hook.event served; hook stdin row) — The wrapper began serving `hook.event` under the IPC controls, re-validated (five hook kinds, object `data`, `prompt-submitted` text/origin) and not appended when invalid. Hook stdin read through `take(MAX_FRAME + 1)` with the closed fail-open details `oversize-stdin` · `malformed-json` · `channel-unreachable`, and it was founder-ratified as a boundary widening because prompt text, `last_assistant_message` and tool data reach the endpoint. This is the origin of the fire-and-forget notification this chunk turns into a request. It is also the precedent that a new fail-open detail joins a closed word set, and that a reply crossing back to the hook is a boundary widening needing the founder's/operator's live word.

@history_item n=2 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** (test seam `FAKE_AGENT_HOOK_PANIC`, G2 exemption) — Added the second fake-agent-only test seam and the per-OS `perf` job that measures spine hooks. The ban now says another seam needs its own Decisions Log entry, and it was ratified live as a widening. This bears on research measure (c), the hook's perf budget under 750 ms, and on the order witness (e). Forcing the interleaving with any new env seam falls under `decision/new-env-read-needs-log-entry` and `decision/test-seams-fake-agent-only` and needs its own ruling.

@history_item n=3 marker=2026-09-26-local-linux-pre-push-gate
**2026-09-26-local-linux-pre-push-gate** (`FAKE_AGENT_PUMP_DELAY_MS` carve-out) — Created the pump-delay seam row: fake-agent only, a u64 of ms capped at 5 000, compiled out of release, configures nothing. This is the standing precedent (`decision/fake-agent-pump-delay-seam`) for a deterministic timing witness. A new delay seam to force two hooks' appends out of order would be a second such widening, not covered by this one.

@history_item n=4 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** (founder ratification of three standing boundary widenings) — Set the standing rule that a boundary widening halts the wrap for a live answer, and that an earlier direction never ratifies one. The scope already holds the operator's word for the reply crossing back to the hook. Any further widening met (a seam, a new reply field, a new channel method form) must be asked plainly and stop.

@history_item n=5 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** (sixth dated gap: answer and hook.dialog frames) — Served `hook.dialog` as a request the hook waits on: the reply read is bounded at `DIALOG_DEADLINE + 5 s`, with one stdout write and a malformed payload failing open. This is the in-tree precedent the scope says to re-read for what `deliver` shares: a hook waiting on a wrapper reply under a deadline while keeping the fail-open floor.

@history_item n=6 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** (the dialog reply bound at the ceiling) — Moved the hook's dialog reply read bound to `DIALOG_HOLD_MAX + 5 s`. A config key can never make the hold zero or unbounded (`decision/config-cannot-disable-controls`). Precedent: the event path's new reply wait needs a compiled bound that no config, env or flag can switch off (`decision/controls-not-switchable`).

@history_item n=7 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the dated gaps keep only their strict-modes half) — `viola hook`'s `hook.event` and `hook.dialog` go through `src/cmd/hook.rs`'s shared `connect` (`read_snapshot`, `connect_by`, `verify_server`) before any frame. The request form must keep this shared connect, and its checks, ahead of the first byte it writes.

@history_item n=8 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (a failed server check: no frame, and what each client reports) — A hook whose server check fails writes no frame, exits 0 with empty streams and logs `hook-decision` `server-verify-failed`. A failed SessionEnd goes through `append_session_end`. This sets the shape (`decision/hook-refusals-write-no-frame`, `contract/hook-decision-detail/server-verify-failed`) that the new past-deadline fail-open word must copy.

@history_item n=9 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the observed server pid and the verdict recorded as built) — Only a `Matches` verdict from `viola_state::liveness::verify_server` lets a frame out (`decision/only-matches-verdict-lets-a-frame-out`). The read writes and logs nothing. This holds for the request frame and for any reply read on that same verified stream.

@history_item n=10 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** (the served `link` / `unlink` methods behind the IPC controls) — Named the full channel surface as nine served methods plus the `hook.event` notification. It also recorded that a new channel method needs a Security Decisions Log entry mapping it to the IPC controls (`decision/new-listener-needs-log-entry`, `decision/all-or-nothing-channel-access`). Turning `hook.event` from a notification into a request changes that enumerated surface, so this chunk must map it to the controls.

@history_item n=11 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (`viola hook`'s event and dialog paths check the instance before obs init) — Retired the hook's first dated gap. The event and dialog paths canonicalise `VIOLA_DIR` and run `check_instance` before diagnostics level and obs init. A refused or absent instance exits 0 with no config, stdin, line, frame or SessionEnd append. The request path must keep this order (`decision/hook-strict-check-first`, `decision/hook-instance-check-first`, `contract/strict-modes-refusal/hook`).

@history_item n=12 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the snapshot readers move onto `read_snapshot_or_replay`) — Hook `connect` reads the snapshot once through `read_snapshot_or_replay`. Over a replayed snapshot it writes no frame, fails open as `channel-unreachable`, and appends a SessionEnd directly. A wrapper that is gone or replayed (research measure d) keeps this fail-open, distinct from the new past-deadline word.

@history_item n=13 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (dated strict-modes gaps retired; the frame ban met in full by every frame) — Every client, the hook's `hook.event` included, reads the snapshot only after `check_instance` and verifies the server before any frame (`decision/verify-server-before-frame`, `decision/strict-modes-before-snapshot-read`). No dated exception remains for any frame to borrow.

@history_item n=14 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (channel-response's closed detail word) — `channel-response` `detail` is closed to `unsupported-version` · `invalid-params` · `release-from-driver`, with every other response line having no detail (`contract/channel-response-log/detail`). A `hook.event` request now gets a response and a response line. Any new detail would widen that closed enum in `schemas/diag-line.v1.json`.

@history_item n=15 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (the clients' screen of a peer's reply) — Clients read a peer's reply only through `viola_channel::sanitised_fault` and `viola_core::is_code_word`, so nothing of the peer's but closed values reaches an output (`decision/client-reads-closed-values-only`, `decision/reply-code-words-validated`, `decision/channel-faults-sanitised`). The hook is becoming a reply reader for `hook.event`, so its read of the `null` acknowledgement, a fault or an unexpected shape must stay inside this screen and fail open.

@history_item n=16 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (the error bodies' census) — `tests/contract_error_bodies.rs` (`product_error_writers_are_each_named`) fails on an unnamed product error writer (`decision/every-error-writer-named`). A new fail-open arm or reply-handling error path in `src/cmd/hook.rs` must be named there or excluded by name.

@history_item n=17 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (the bounded-reader census) — `tests/contract_bounded_readers.rs` (`product_readers_are_each_bounded_or_named`) requires every product reader call to be bounded in its statement or named (`decision/bounded-readers-census`). The hook's new read of the wrapper's reply is a new external read that must sit under `MAX_FRAME` and the deadline, with a witness in `BOUNDARIES`.

@history_item n=18 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (serde_json's `unbounded_depth` banned in `deny.toml`) — `deny.toml` bans serde_json's `unbounded_depth`, so every parse of external bytes keeps the default depth limit (`decision/serde-json-unbounded-depth-banned`, `decision/channel-json-default-depth-limit`). The hook's parse of the reply frame stays under that limit.

@history_item n=19 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (a refused socket directory at a hook and at a start) — A hook on a refused socket directory exits 0 with empty streams and no frame, writing one `hook-decision` of detail `socket-dir-refused` at WARN. That form was taken because a diagnostics note was disproved. It is the template the new past-deadline detail follows: one closed word on the `hook-decision` line with no stream byte (`contract/hook-decision-detail/socket-dir-refused`, `contract/socket-dir-refusal/hook`).

@history_item n=20 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the client's peer euid check and the order at a seam) — Fixed the order at every client seam, `cmd::hook::connect` included: socket-directory check, connect, peer euid decision, then server verification. An unreadable euid is refused and read as `server-verify-failed` (`decision/client-seam-check-order`, `decision/client-peer-euid-check`). The request form must keep this order before the frame and must not reorder the reply wait ahead of it.

@history_item n=21 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the wrapper's drop of a peer of another euid, on the one sync server) — Recorded that one sync server's `accept_loop` gives each admitted stream its own worker thread. This per-connection threading is the race's own mechanism in residual `res-wmwjrte7`: two hooks' appends can land reversed. It is what the awaited reply must order.

@history_item n=22 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the tests holding the directory and peer checks, and no seam to drive them) — Added the ban: NEVER add an env, flag or feature seam to force a refusing peer-euid decision. Those decisions are proven over injected values instead. This is a trap and a precedent for the order witness (e): prefer an injected or structural forcing of the interleaving over a new runtime seam.

@history_item n=23 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the Unix socket's place in the threat model) — The endpoint sits in a verified per-user 0700 directory, never the `/tmp` root. A loosened or foreign directory is refused with no frame (`decision/socket-in-owner-only-dir`, `decision/socket-in-per-user-dir`). The request and its reply travel on this same socket, so no new transport is added.

@history_item n=24 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (client server verification is one Linux flow) — Every frame-writing client, the hook included, checks the socket directory, the peer euid and the peer pid plus start time before the first frame, with no carve-out (`decision/server-verified-before-any-frame`). This is the full check set the request-form `deliver` inherits.

@history_item n=25 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** (Threat Model Summary: `contract/wrapper-channel-methods/hook-event`) — Last set this row's promise: «A notification from the hook to the wrapper; for a SessionStart it may carry the optional transcript param…». It is one of the five wire rows this chunk rewrites to the request form, and the transcript param's wrapper re-check (`decision/transcript-path-shape-check`, `decision/transcript-path-redacted`) must survive the rewrite.

@history_item n=26 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** (Input Validation: hook-event-revalidation, ten hook events) — Added StopFailure (ten events) and the turn-end cause check to the wrapper's `hook.event` re-validation (`contract/channel-frames/hook-event-revalidation`, `decision/hook-unknown-event-silent-exit`). The witness test `hook_stop_failure_names_the_cause_of_each_cli_error_word` exercises this StopFailure path. The wrapper's reply now acknowledges these appends, and an invalid event that is not appended still needs a defined reply.

@history_item n=27 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** (Input Validation: hook-event-revalidation) — Widened the re-checked turn-end cause set to nine closed words (`contract/channel-frames/hook-event-revalidation`, `decision/api-error-turn-end-text-dropped`). This is the cause set the ordering witness reads across 15 causes, and the request form must not loosen the re-check.

@history_item n=28 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** (Input Validation: hook-event-revalidation) — Latest change to the `hook.event` re-validation promise: the wrapper-written `child-exited` kind is no hook kind, and a `hook.event` of that kind is refused, not appended. What the hook reads back for a refused or invalid event under the request form must stay closed and fail open.

@history_item n=29 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** (Input Validation: 3 rows; Threat Model Summary) — The immediately preceding chunk added `--agent` to `viola hook`: a word outside the closed set exits 0 with nothing read or written (`decision/hook-unknown-event-silent-exit`). It also added the agent-kind check to `decision/cli-input-trust-boundary`. The hook entry this chunk edits already carries that silent-exit floor.

@history_item n=30 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** (Error Handling: call-deadline) — Precedent for a new closed word when a call reaches its deadline: `call-deadline` joined the closed unreachable-cause set on MCP alone, as its own contract row. The hook's new past-deadline fail-open detail is the same kind of addition to the closed `hook-decision` detail set and needs its own row beside `channel-unreachable`, `server-verify-failed` and `socket-dir-refused`.

@history_item n=31 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** (Threat Model Summary; Error Handling: paste-cut) — Bounded the send's paste write, which is cut at its compiled bound and refused `paste-cut`. This bears on research measure (b): a send holding the flight guard for up to 5 s can delay the wrapper's `hook.event` append and reply past the hook's 750 ms deadline. That leaves a late append the awaited reply does not order.

@history_item n=32 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** (own state files on read: the appender's heal) — Every `events.ndjson` append holds the log's lock and heals a torn last line in one write. This fixes what one append guarantees. The order between two hooks' appends is not covered by it, and that gap is what the awaited reply is meant to fix.

@history_item n=33 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** (Security Anti-Patterns: harness-prefix-literals except) — Added the wrapper's relabel of a keyless human-filed prompt told as a CLI-scheduled wake to origin harness (`decision/harness-prefix-literals` except). This relabel reads `events.ndjson` order, and residual `res-wmwjrte7` names it as what a reversed hook pair can mislabel.

@history_item n=34 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** (the human's terminal on `viola run`'s stdin) — Created the attack-surface vector for the human's stdin classifier, which decides the wheel take (`decision/human-typing-takes-wheel`, `contract/wheel-event/human-input`). The running-turn mark and the wheel take read the event order that the hook race can reverse.
