@history_item n=1 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** (Threat Model Summary: 2 rows) — `~ contract/wrapper-channel-methods/hook-event` (Spine and SessionEnd hooks send hook.event as a request answered null after the append, Activity hooks keep the notification) and `+ decision/hook-event-request-behind-ipc-controls`. Why it matters: this is the delivery path the CI red's hypothesis names (the SessionStart record the failing `cli_wait_last wait_human_lines_are_linear` waits for); any mend of the session-start delivery stays behind the same IPC controls and the fail-open hook rule.

@history_item n=2 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** (Error Handling: 2 rows) — `~ contract/hook-decision-detail/channel-unreachable` (now also a fault reply, a reply of another shape or a failed read after the frame) and `+ contract/hook-decision-detail/deadline` (a Spine or SessionEnd hook.event request unanswered by its 750 ms deadline). Why it matters: research (b) of the CI red reads the failed run's log for exactly these hook-decision details; a mend that only lengthens the 750 ms wait is the overseer's fork. These are also hook-decision detail words of the diag-line schema this chunk keeps equal to the code.

@history_item n=3 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — `~ decision/r8-claude-env-strip` (every adapter's child loses every inherited CLAUDE* name, the adapter's own strip joined to the floor; claude_env_keep for a claude child alone), `~ contract/config-json/claude-env-keep`, `~ decision/launch-pair-argv-crossing` (pair crosses only for an adapter declaring the flags). Why it matters: a non-Claude child subject beside `claude-child` inherits the R8 names-only rule; its process-start line may carry env_kept / env_stripped names only, never values (the picked `contract/claude-child-process-start/*` rows).

@history_item n=4 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — `+ decision/agent-kind-authenticates-nothing`, `+ decision/agent-kind-kept-to-snapshot-and-event-log` (the kind is kept only in the snapshot's launch member and the events log's launch lines, no reader shows it), `~ decision/agent-contract-shared-validators` (agent kind enum in viola-agent), `~ decision/hook-unknown-event-silent-exit` (--agent outside the closed set exits 0 silently), `~ decision/cli-input-trust-boundary`. Why it matters: a new process role or child subject must not carry the agent kind onto a process-log line — the kind's keeping row confines it to the snapshot and event log; the closed agent set and its silent-exit rule bound any new word.

@history_item n=5 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** — `+ decision/agent-contract-shared-validators` (response parsing, DialogKind, Permit, Verdict and typed_text in the contract crate viola-agent, adapters re-export; ratified 2026-12-01, OF-3). Why it matters: the contract crate is where adapter-neutral closed vocabulary lives; the boundary «no viola-agent-claude widening» keeps adapter-specific words out of the core and the Claude crate.

@history_item n=6 marker=2026-12-01-hook-and-readiness-seam
**2026-12-01-hook-and-readiness-seam** — `~ decision/claude-agents-read-fail-open`: the agents read's failure crosses the agent contract as a plain enum with the closed words oversize and malformed alone, no upstream text crossing with a failure. Why it matters: precedent for how an adapter's parser failure becomes a closed `parse-rejected` detail word with no upstream text; the new parser words must follow it.

@history_item n=7 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — `~ decision/api-error-classes-adapter-only` (classification stays inside the Claude adapter; only one of the nine cause words crosses), `~ decision/api-error-turn-end-text-dropped`, `~ contract/channel-frames/hook-event-revalidation` (closed nine-word cause set). Why it matters: the standing pattern for an adapter's words crossing outward as a closed set with no error text — the chunk's «no Claude shape leaves the adapter crate» boundary rests on it.

@history_item n=8 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — `~ decision/hook-unknown-event-silent-exit` (closed hook event set nine → ten with StopFailure), `~ contract/channel-frames/hook-event-revalidation`, `+ decision/api-error-classes-adapter-only`, `+ decision/api-error-turn-end-text-dropped`. Why it matters: the last widening of the closed hook event set and event re-validation; precedent for growing a closed enum and its schema together.

@history_item n=9 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — `~ contract/channel-frames/hook-event-revalidation`: the event kind set grew by the wrapper-written `child-exited` while the hook kinds stay five, and a hook.event of that kind is refused. Why it matters: the latest change to the event-kind enum; the code-enum ↔ schema-enum equality test this chunk adds must hold `child-exited` and the hook-kind subset apart.

@history_item n=10 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (child program resolution; the ConPTY sideload retired) — `batch-script-child` left the closed words with its emitter (revive --json codes 11 → 10, verify's refusal codes 6 → 5), and the `sideload_fallback` codes left with the ConPTY sideload. Why it matters: direct precedent for obs-plan `decision/unemittable-schema-words-removed` — a closed word no build emits leaves the schema with its emitter; P3 must weigh it before admitting a word ahead of its emitter.

@history_item n=11 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (a failed server check: no frame, and what each client reports) — `server-verify-failed` «was already in the `process-exit` and `hook-decision` detail enums, and this build is the first that writes it». Why it matters: the one recorded precedent of a closed diag-line word standing in the schema ahead of its emitter, set against `decision/unemittable-schema-words-removed` when P3 closes whether a word may enter before `viola emit` exists.

@history_item n=12 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (socket-dir-refused; a refused socket directory at a hook and at a start) — a new closed word `socket-dir-refused` entered the hook-decision and process-exit details together with its emitter (`NotSent::SocketDir`, `Asked::SocketDir`, one WARN line), a founder-ratified widening. Why it matters: precedent for adding a diag-line detail word with its emitter in the same chunk, and for the picked `contract/socket-dir-refusal/hook` and `contract/hook-decision-detail/socket-dir-refused` rows.

@history_item n=13 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (channel-response's closed detail word) — the schema closed `channel-response`'s `detail` in `schemas/diag-line.v1.json` from any string to three words written by `ProtocolError::cause`, `v` staying 1. Why it matters: the precedent for closing a diag-line enum in the schema and the code together without a version bump; the picked `contract/channel-response-log/detail` row stems from it.

@history_item n=14 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (viola mcp's stdin capped) — added `parse-rejected{parser:"mcp-stdin", detail:"oversize", count:1}` holding no byte of the line. Why it matters: the latest new `parse-rejected` parser word, admitted with its emitter and a no-content rule; the picked `contract/mcp-stdin/*` rows and `decision/max-frame-shared-cap` stand on it.

@history_item n=15 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — introduced `parse-rejected{parser:"claude-agents-json"}` and the `agents-probe` pair that holds no row text, id, cwd or path. Why it matters: an adapter-child parser word and a child-spawn line kept free of upstream text — the shape a new adapter child subject and its parser words must keep.

@history_item n=16 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** — added `parse-rejected{parser:"vt100-feed", detail:"panicked"}` with no screen text. Why it matters: another member of the `parse-rejected` parser enum the chunk extends; its detail words are closed and contentless.

@history_item n=17 marker=2026-09-24-diagnostics-plane
**2026-09-24-diagnostics-plane** — `config.json`'s closed `diagnostics_level` (info | debug; else info and `parse-rejected`), the `MAX_FRAME` cap on the read, the read in root-bin `viola::obs`. Why it matters: origin of the diagnostics plane and of the config `parse-rejected` reporting the picked `decision/config-bad-value-handling` and `decision/config-tolerant-parse` rows hold.

@history_item n=18 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (the mcp process spawns claude agents --json) — the `mcp` process logs its `agents-probe` pair in `diagnostics/mcp.ndjson` under the no-row-text, no-id, no-cwd, no-path rule. Why it matters: precedent for a new process role writing its own role file in diagnostics while keeping the child's output off the log; the role this chunk adds for `viola emit` takes the same bound.

@history_item n=19 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — `+ decision/console-diagnostics-closed-words` (the console-action line and the console-key count hold closed words and counts), `+ decision/console-runs-verbs-as-children`. Why it matters: the most recent new diag-line kinds admitted for a new process role (`console`), held to closed words — the precedent for the role and kinds this chunk adds.

@history_item n=20 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — `~ decision/child-output-tolerant` and `~ decision/child-output-tolerant-unknown` (a failure becomes unknown or a closed failure word), `+ decision/hyprctl-read-deadline`, `+ decision/hyprland-reply-text-dropped`. Why it matters: the picked threat-model rows on child output came from here; a new adapter child's output read is held to the same tolerant parse into closed failure words with no reply text kept.

@history_item n=21 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — `− decision/no-statusline-command-in-logs` («the status-line command and its log subject were removed»), `~ decision/hook-unknown-event-silent-exit`, `~ decision/max-frame-shared-cap`, capture arms two → one. Why it matters: precedent for a log subject leaving the closed subject vocabulary with its emitter, the question P3 closes for `claude-child` beside or replaced by a new child subject.

@history_item n=22 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — `+ decision/transcript-path-shape-check`, `+ decision/transcript-read-bounded`, `+ decision/transcript-path-redacted`, `~ contract/wrapper-channel-methods/hook-event` (the optional transcript param). Why it matters: the SessionStart hook.event carries the transcript param on the path the CI red's missing session-start record travels; the path stays redacted from every log line and the shape check on both sides stands.

@history_item n=23 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — identity floor eleven → thirteen names (`− decision/identity-floor-eleven-names` → `+ decision/non-identity-hook-names`), `~ contract/artifact-canary-scan-classes/claude-stripped` (any stripped CLAUDE* needle). Why it matters: the NEVER-log floor this chunk must leave standing; the canary scan fails on any stripped CLAUDE* value reaching a diagnostics file.

@history_item n=24 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — R8 described as names only (the prefix rule and the identity floor), `claude_env_keep` validated. Why it matters: origin of the names-only rule behind the picked `contract/claude-child-process-start/env-kept` and `env-stripped-known` rows that a new child subject's process-start line inherits.

@history_item n=25 marker=2026-09-24-observability-gates
**2026-09-24-observability-gates** — CI runs obs-plan §9's artifact canary scan (`viola-harness secret-scan`) before every test-home upload against this plan's NEVER-log floor, never printing matched bytes. Why it matters: any new diag-line kind, field or role is scanned by it in CI; the floor stands per the chunk's boundary.

@history_item n=26 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the diagnostics opens refuse a symlink or a widened path; the snapshot readers move onto `read_snapshot_or_replay`) — `open_role_file` and `write_detail` run `check_diagnostics` before anything is narrowed, a refusal a failed open; over a replayed snapshot hook connect fails open as `channel-unreachable`. Why it matters: a new process role's role file opens through the same checked path (picked `decision/diagnostics-strict-modes-fail-open`); the replayed-snapshot fail-open is one reading research must rule in or out for the missing session-start record.

@history_item n=27 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** — `~ decision/logs-owner-only`: the event log, heartbeat and diagnostics files are 0600 in 0700 dirs, their append open never follows a symbolic link and narrows through the handle. Why it matters: any new role file or diagnostics line kind writes through this open.

@history_item n=28 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — the events reader counts `Skipped{unknown_kinds, unknown_fields, torn_lines}` without logging, an unknown kind not returned; the next append heals a torn last line with one `state-recovered` line. Why it matters: the reader's unknown-kind handling is the code side of the event-kind enum the equality test pins; the picked `decision/readers-tolerate-torn-lines` and `decision/torn-last-line-healed-on-append` rows come from it.
