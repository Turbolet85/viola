@history_item n=1 marker=2026-09-24-three-os-ci-headless-harness-skeleton
**2026-09-24-three-os-ci-headless-harness-skeleton** (run's process log location, logging rows) — made `run`'s codes-only process log the home-level `diagnostics/run-<name>.ndjson`, with content-bearing detail kept in the instance, and added tracing + tracing-subscriber (root only) to the Stack. This is the origin of decision/tracing-process-logs and the first role file. A new process role extends this layout.

@history_item n=2 marker=2026-09-24-diagnostics-plane
**2026-09-24-diagnostics-plane** — registered `schemas/diag-line.v1.json` and `schemas/diag-detail.v1.json`. Fixed the role-file set (run-/hook-/mcp-/ui-/cli-) and named the owner-only `detail-<role>.ndjson` files. Wrote the `v` exception: process-log lines carry no `v`, and their version lives in the schema filename. That exception is decision/versioned-records-no-migrations' except, so a vocabulary change to diag-line is bounded by the v1 filename. This chunk edits the same two schemas.

@history_item n=3 marker=2026-09-24-log-redaction-and-never-log-floor
**2026-09-24-log-redaction-and-never-log-floor** — routed anyhow context chains only into the owner-only instance detail file (`chain` in `detail-<role>.ndjson`), never a role line, stdout or stderr. These are decision/error-context-detail-file-only and decision/error-chain-to-diagnostics-only, part of the NEVER-log floor the scope keeps standing.

@history_item n=4 marker=2026-09-24-observability-gates
**2026-09-24-observability-gates** — banned the tracing level macros through `clippy.toml` `disallowed-macros` and added the raw `event!` grep and the lint probes. This made `obs_event!` the only emitter (decision/obs-event-only-emitter). Any new emitted kind or role must go through `obs_event!`, under the G1/G3 gates.

@history_item n=5 marker=2026-09-26-local-linux-pre-push-gate
**2026-09-26-local-linux-pre-push-gate** — ratified `FAKE_AGENT_PUMP_DELAY_MS` as a test seam: fake-agent feature only, capped at 5 s, configuring nothing (decision/fake-agent-pump-delay-seam, decision/test-seams-not-configuration). Relevant to the CI red research: the seam holds the pump back after the child starts.

@history_item n=6 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** — an id-less frame other than `hook.event` writes `parse-rejected{channel-frame, malformed}`. This is a precedent for a `parse-rejected` parser word added together with the code path that emits it, the kind of word this chunk adds.

@history_item n=7 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — registered the exec-form hooks and served `hook.event` (5 hook kinds, re-validated, `source:"hook"`). Set the 750 ms hook connect deadline and the SessionEnd channel-else-direct-append path, and gave `diagnostics/` its second producer (`hook`). These are the hook-tier and role-file rows. They also bear on the CI red's missing session-start record.

@history_item n=8 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** (FAKE_AGENT_HOOK_PANIC) — ratified the second seam: hook panics only on exact `1`, giving one codes-only `panic` role line and a `detail-hook.ndjson` line, with G2's exact-path exemption (decision/fake-agent-hook-panic-seam). This is a standing obs-vocabulary use that any schema enum edit must keep valid.

@history_item n=9 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** (the version gate placed) — the version gate writes a `version-probe` start/exit pair and puts `cli_version`/`cli_verified` into the `claude-child` `process-start`. This is where the `claude-child` subject and the subject words of spawn pairs come from. This chunk adds a child subject beside it.

@history_item n=10 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** — two changes:
- verify's spawn pairs became `version-probe` then `verify-probe`, each `process-start{subject}` / `process-exit{subject, child_exit_status, duration_ms}`.
- a malformed or strict-refused stamps read writes `parse-rejected{parser:"ledger-stamps"}` (decision/malformed-stamps-unverified).

Both are precedents for subject and parser words.

@history_item n=11 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** — added the wrapper-appended, log-only kinds `send-issued` / `send-confirmed` / `send-refused`, and one `oversize` parse-rejected line per vt100 poisoning episode. This is a precedent for normalised kinds added in viola-core, which the event-enum/schema equality test will hold.

@history_item n=12 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — built `wait`/`last`:
- the start offset is `after` or the log end at the call;
- the `WaitFeed` wakes on one Mutex + Condvar, and only hook lines signal.

These are the contract/channel-wait/* rows. `tests/cli_wait_last.rs`' `wait_human_lines_are_linear` is the CI red this chunk folds in.

@history_item n=13 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** (registry rows) — verify's `diagnostics/` spawn pairs grew to four with `verify-pty-probe` ×2. Later entries (dialog rows ×4, Run E ×7) grew the same list. This is the standing practice of adding subject words for each new child.

@history_item n=14 marker=2026-10-09-epoch-3-cleanup-ii
**2026-10-09-epoch-3-cleanup-ii** — retired the ordinal count of root waits on the `WITHIN` bound for a pattern rule. Trap: a wait written through `EXIT_WITHIN` or a qualified path is outside the count. This matters for the CI red's `tests/support/watch.rs:56` timeout.

@history_item n=15 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — the next append heals a torn last line and writes one `state-recovered` line per heal. `events::read_from` counts `unknown_kinds`, `unknown_fields` and `torn_lines` and does not log them. These are decision/append-heals-torn-line, decision/torn-last-line-healed, decision/reader-counts-skipped-lines and contract/diag-line/state-recovered.

@history_item n=16 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** (the `revive` verb registered) — `run-<name>.ndjson` gained a second producer, revive's start arm, which logs as process `run`. `role_of` filed `revive` beside `run`. This is the precedent that a new start path reuses an existing role instead of minting one.

@history_item n=17 marker=2026-10-10-budget-governor
**2026-10-10-budget-governor** — two precedents:
- bad config values write one `parse-rejected{parser:"config-json", detail:"malformed"}` per key.
- a refused instance check opens no log and writes no line, because opening a log narrows the home.

Both are precedents for parser words and for the check-before-log order that roles must keep.

@history_item n=18 marker=2026-10-10-session-links
**2026-10-10-session-links** (the link set in the replay) — `link` and `unlink` became known kinds that are returned and no longer counted as `unknown_kinds`. This shows that adding a kind changes the reader's counts as well as the enum, which is relevant to keeping the event enum and the schema equal.

@history_item n=19 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — `list` became a `cli` producer under `VIOLA_NAME` only (self pair, `state-entry`, `state-recovered`, `config-json`), writing none on a refused scan. This is the rule for naming a role file by the caller's name (contract/diagnostics-role-files/cli-name).

@history_item n=20 marker=2026-10-16T14-58-10-wrap
**2026-10-16T14-58-10-wrap** — 0.1.0 became a pure CLI. The `ui-<port>` role file left with the GUI, so the role set went from five to four. This is a precedent for removing a process role along with its emitter.

@history_item n=21 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — added the `agents-probe` subject pair and `parse-rejected{parser:"claude-agents-json"}` for oversize or malformed agents reads, holding no row text, id, cwd or path. This is the most recent precedent for adding a subject word and a parser word together with their emitter.

@history_item n=22 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — `role_of` excludes `mcp` from `cli`, and `Role::Mcp` exits like `Other`. `mcp.ndjson` got its producer (contract/diagnostics-role-files/mcp). This is how a role maps in `src/main.rs`, and a new process role must be placed in the same `role_of` mapping.

@history_item n=23 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `role_of` files `revive --list` under `cli` and every other `revive` beside `run`. It is the precedent for argv-based role selection, which matters for the hidden `viola emit` verb's role.

@history_item n=24 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — added the normalised kind `dialog-expired`. It is the one wrapper-appended kind that wakes `wait`, which made "only hook lines signal" an exception rule (decision/wrapper-events-log-only except). This is a kind the equality test must carry.

@history_item n=25 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the diagnostics lines a failed server check writes) — `server-verify-failed` already stood in `schemas/diag-line.v1.json`'s `process-exit` and `hook-decision` detail enums, and this build was the first to write it. This is a direct precedent for a schema word standing ahead of its emitter, which P3 weighs against obs-plan's decision/unemittable-schema-words-removed.

@history_item n=26 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — two changes:
- `schemas/diag-line.v1.json`'s `sideload_fallback` enum gained `strict-modes-failed` together with its writer.
- `open_role_file` / `write_detail` run `check_diagnostics` before narrowing anything, and a refused check opens no role file.

A new role's file must go through the same opens.

@history_item n=27 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — three changes:
- `parse-rejected.parser` gained `mcp-stdin` (decision/mcp-stdin-line-cap, contract/mcp-stdin-oversize/parse-rejected).
- the vt100 feed's `detail` was corrected to `panicked`/`oversize` (contract/parse-rejected-event/vt100-feed).
- the bounded-readers census binary was added.

These are precedents for parser words and for a contract test holding a table against the source.

@history_item n=28 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — three changes:
- `channel-response`'s `detail` was closed in `schemas/diag-line.v1.json` to three words.
- `mcp.ndjson` was measured to hold no self `process-exit`.
- the contract binary `tests/contract_error_bodies.rs` holds tables against a census of writers.

This is the model for a test that keeps an enum and a schema equal.

@history_item n=29 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — `schemas/diag-line.v1.json`'s `process-exit` detail enum gained six words, each with its emitter. `tests/cross_exit_causes.rs` holds the cause table and checks every code against `is_code_word`. This is a precedent for adding schema words and for code-word rules on new vocabulary.

@history_item n=30 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (`v1-47`'s reading over the homes CI keeps) — each CI job keeps its harness and test homes after its end-to-end run (`AGENT_RUN_KEEP_HOMES` "1", `if: always()`), the `viola-chaos-*` home excluded (decision/end-to-end-homes-kept-after-each-job). The CI red research reads the failed run's kept home from this.

@history_item n=31 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — `socket-dir-refused` became a word of both the `process-exit` and the `hook-decision` detail enums, written at WARN by the hook (contract/hook-diagnostics/socket-dir-refused, contract/hook-decision-detail/socket-dir-refused). It is the latest hook-side diag word added with its emitter.

@history_item n=32 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the `batch-script-child` refusal retired) — "a closed word no build can emit leaves with its emitter" (overseer's technical answer). Revive's and verify's code sets shrank. This is the origin of the rule the scope cites (obs-plan decision/unemittable-schema-words-removed) and stands against adding the new adapter words ahead of any emitter.

@history_item n=33 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the ConPTY companions retired) — retired `sideload_fallback` and `run.conpty_sideload` along with their code. This is a second precedent for removing schema vocabulary together with its emitter.

@history_item n=34 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — removed the `budget-gate` normalised kind and the `budget-paused` refusal. The removal was recorded as an exception to decision/protocol-version-bump-rule: every own-format `v` stays 1 and readers skip the removed kind. This is a precedent for changing the event-kind enum, which the equality test now locks to the schema.

@history_item n=35 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — widened the protocol-version-bump exception (statusline_command and two stamp row ids removed with `v` at 1). Retired the hook word `statusline`, which now maps to no hook event (− name/other/hook-statusline). This is the current text of the bump rule's except, which any vocabulary change must respect.

@history_item n=36 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — raised the shared root wait bound `WITHIN` from 7 s to 12 s (decision/root-waits-share-one-bound). The CI red timed out under this bound. A mend that only lengthens the wait is a fork for the overseer.

@history_item n=37 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — StopFailure joined the ordering spine with a 5 s timeout (contract/hook-tiers/ordering-spine, sync-spine), registered as `hook stop-failure` with no ledger row. The `turn-ended` cause set was added in viola-core. This bears on hook-tier delivery in the CI red and on the kinds the equality test covers.

@history_item n=38 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — decision/unparseable-external-values-unknown gained its except: a StopFailure error word outside the CLI's known words reads the cause `api-error`. A hyprctl unparseable reply is the seam's malformed error (2026-11-14-hyprland-seam). This is the current exception text of a picked row.

@history_item n=39 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** — pinned that `wait` wakes on event kind alone. An activity record and a harness-origin prompt-submitted never wake, even after a task-free turn end (contract/channel-wait/wake-kinds, contract/channel-methods/wait-wake-kinds). The CI red's `wait` case rests on this.

@history_item n=40 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — `hook.event` gained the optional sibling param `transcript`, sent only for SessionStart and never inside event data (contract/hook-event/transcript). This is part of the session-start delivery path the CI red's missing record depends on.

@history_item n=41 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — restored the current text of the test-only exception on decision/claude-shapes-isolated, claude-shapes-in-one-crate and claude-first-behind-adapter-contract. The text grew through the 2026-11-17 to 2026-11-19 rig entries. The scope keeps "no Claude shape leaves the adapter crate", so a non-Claude child subject or word must not widen this list.

@history_item n=42 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — rewrote decision/run-start-order to its current form: bind, any automatic verify, the trust record on a verified verdict, then the first snapshot, heartbeat and start events before the spawn. This order decides when the session-start can land, which matters for the CI red.

@history_item n=43 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — added the normalised kind `lineage`, wrapper-appended and log-only, together with its event data and replay rule. This is one in the series of kinds added to the closed set that the event-enum/schema equality test must hold.

@history_item n=44 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — added the normalised kind `launch` (contract/normalised-event-kinds/launch, contract/wrapper-event-appends/launch) and its event data. This is a kind in the closed enum and in the schema.

@history_item n=45 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added the normalised kind `window`, wrapper-appended and log-only (contract/normalised-event-kinds/window, contract/wrapper-event-appends/window). Added `terminal-not-found` and `not-live` to the diag-line `process-exit` detail enum for `viola open`. These are precedents for kinds and diag words added with their emitter.

@history_item n=46 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — added six words to the diag-line `process-exit` detail enum, each registered as an occupied row (contract/process-exit-detail/*), and named focus in contract/diagnostics-role-files/cli-name. This is the row form a new diag word takes in Occupied Resources.

@history_item n=47 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — the `process-exit` detail enum gained `boot-time-unread`, and existing words were re-scoped as "occupied by viola open and viola up". This is the convention of naming each word's emitters on its row.

@history_item n=48 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — two changes:
- `run-<name>.ndjson` includes adopt's start, and adopt's start joined the silent roles at the catch site (decision/silent-roles-at-internal-error-catch).
- env-strip's except gained adopt.

This is a precedent that a new start logs under the existing `run` role instead of a new one.

@history_item n=49 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — added `untrusted-folder` both to verify's process-exit detail (Conventions) and to the diag-line schema's `process-exit` enum (Occupied Resources). This is the two-row pattern for a new diag word.

@history_item n=50 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — decision/codes-only-process-logs' role list grew from four to five with `console`, on the delegate's word, later ratified (2026-11-30T17-16-05Z-wrap). This is the direct precedent for adding a process role beside run/hook/mcp/cli/console, and it is the row this chunk extends.

@history_item n=51 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — added the wrapper-only kind `child-exited`, log-only and never waking `wait`. contract/hook-event/kind now names it as never hook-appendable. This is the latest addition to the closed kind set the equality test covers.

@history_item n=52 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** — retired decision/claude-first-no-adapter-trait in favour of decision/claude-first-behind-adapter-contract, with Claude the one adapter. Added the crate `viola-agent` (ratified, OF-3), the sync-crate tokio ban list, and the fake-agent feature members. This is the adapter seam the new diagnostics vocabulary serves.

@history_item n=53 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — the `launch` line carries the agent kind (contract/wrapper-event-appends/launch, event-data/launch). Added `--agent claude` to run, open and hook. Re-wrote decision/second-agent-sibling-crate: a second agent is a sibling adapter crate named by a closed agent-kind word. The child subject beside `claude-child` must fit this closed kind.

@history_item n=54 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** — three changes:
- spine and SessionEnd hooks send `hook.event` as a request and wait for the wrapper's null reply after the append (decision/sync-hooks-wait-for-the-append, contract/hook-event/notification, contract/channel-methods/hook-event).
- the 750 ms deadline bounds the reply wait.
- the hook role file gained `channel-request`/`channel-response` lines with `corr`.

This is the scope's first hypothesis for the CI red, where the SessionStart hook waits on the reply.

@history_item n=55 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — the child env strip became two tiers: the adapter's own strip joined with a CLAUDE* floor for every child, with `claude_env_keep` honoured for a claude child only. The launch pair now goes only to adapters that declare it. This bears on contract/process-start-claude-child/env-kept and env-stripped-known, the fields a non-Claude child subject would also carry.
