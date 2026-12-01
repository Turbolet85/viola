@history_item n=1 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** — added `+ decision/viola-agent-emits-no-telemetry`: the viola-agent contract crate emits no line or span and has no log target, its place resting on the delegate's word alone (OF-3), PROVISIONAL. This chunk decides whether the kind type lives in viola-agent or viola-core while OF-3 is still open. Either home must stay telemetry-free, and placing the kind in viola-agent builds on a provisional row.

@history_item n=2 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — `~ contract/run-start-events/order` put one launch line after lineage and before session-start. `+ decision/launch-line-untraced` made that line log-only audit data: no span, no process-log line, no terminal byte. `~ decision/product-order-from-events-log` added launch to the order read from the events log. `~ decision/config-observed-at-load` and `~ contract/config-json/known-keys` (now seven keys) followed the default_model / default_effort keys. If the kind goes on the launch line, it inherits the untraced rule, the start order stays unchanged, and it never gets copied into a process log. If the kind becomes a config default, the known-keys row has to grow.

@history_item n=3 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — `~ decision/launch-line-untraced` added switch as a launch-line writer. `~ contract/claude-child-process-log/handle-wait-exit` and `~ contract/run-process-log/process-exit-self` cover a respawned child. `~ decision/window-line-untraced` covers the window line rewritten at a switch. `+ contract/cli-log-file/switch` was added. A kind recorded on the launch line has to be carried, or deliberately left off, on the switch's launch line too, and the replay has to read the last one correctly.

@history_item n=4 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — `~ contract/run-start-events/order` put one lineage line before session-start. `+ decision/lineage-line-untraced` made it untraced. `+ decision/lineage-names-confined` lets parent and role reach list, list --json and the MCP list but never a log line. This is the closest precedent for a new per-start attribute recorded in the events log and the snapshot and shown on the board readers. The kind should follow the same untraced, product-surface-only shape.

@history_item n=5 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — `~ decision/events-stream-never-rotated`: events.ndjson is never rotated or rewritten, so a reused name keeps earlier starts' lines at its head. `~ decision/product-order-from-events-log` reads the order from that start's own lines. "Older log without a kind replays as claude" has to work on a mixed log where earlier starts have no kind field. The log can never be migrated in place.

@history_item n=6 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — The snapshot-readers entry put the four readers on `read_snapshot_or_replay` and set what a replayed snapshot carries: no endpoint, pid, started_at, now `contract/replayed-snapshot/live-fields`. The E5 entry made six product readers each write one state-recovered line per call. The hook entry runs the instance check before read_diagnostics_level and obs init on every arm but --capture, so a refused or absent instance stays silent: no line, no stderr, exit 0. Two consequences here. A kind replayed as `claude` is a value the replay derives, not a live field. And `viola hook --agent <unknown>` has to stay inside the hook's exit-0, empty-stderr, no-line envelope.

@history_item n=7 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — set the state-recovered lines `snapshot-replayed` and `snapshot-unsupported-v` (`v_seen`), one per read call, at WARN. The trap: a snapshot shape change that bumps `v` makes older or newer snapshots read as unsupported and replay. The scope says an older snapshot without a kind reads `claude` "with nothing else changed", so the kind has to be added without a `v` bump that would trigger these lines.

@history_item n=8 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `state-recovered` gained `scanned` on the board read (`contract/state-recovered/scanned`). `revive --list` became role cli. These are `list` and `revive`, two of the readers whose `claude` output has to stay byte-identical. Any replay this chunk triggers on the board writes its line with the caller's instance and `scanned`.

@history_item n=9 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — `~ contract/state-recovered/scanned`: the console writes state-recovered into console.ndjson with no instance. `~ decision/symlink-skip-logged-as-count` changed the console to write only on changed counts. `~ contract/diag-subject/agents-probe` added the console's agents thread. The console board is a snapshot reader that must keep its output for a `claude` instance. Showing kind per row is owned by «Mixed-fleet board and console», not this chunk.

@history_item n=10 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — `viola mcp`'s list tool writes the agents-probe pair, the board's state-entry, state-recovered and config-json lines into mcp.ndjson, and its refused home check writes no line. The MCP list item is a reader whose `claude` output has to stay unchanged. A kind field on it would be a contract change to the MCP list result.

@history_item n=11 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — up writes the terminal's process-start alone (`~ contract/diag-subject/terminal`). Its home-tree refusal after the board scan writes process-exit strict-modes-failed (`~ decision/strict-modes-before-diagnostics` except). `~ decision/symlink-skip-logged-as-count` except: up never takes the strict board read. up is a snapshot reader named in scope that must keep its output. Adapter-specific up is «Revive and up per adapter».

@history_item n=12 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — `+ decision/adopt-start-logs-as-run`. Adopt joined the start lists of the lineage and launch untraced rows, the home-tree and instance checks before the log, trust-record, r8-strip, socket-dir and session-live. adopt is a third start that goes through run::start. Whatever kind a start records, adopt's start records it too, defaulting to claude since adopt takes no --agent. Every start-list row adopt joined is a site the kind field passes through.

@history_item n=13 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — `+ contract/cli-log-file/open`: open logs into the opened instance's cli file inside cli.open. `+ contract/run-start-events/window-line` and `+ decision/window-line-untraced` were added. `~ contract/strict-modes-refusal-exit/1` added open. `~ contract/process-exit-detail/exit-1` added terminal-not-found and not-live. `+ contract/diag-subject/terminal` was added. open is one of the three verbs gaining --agent, and its closed argv to the spawned `viola run` must carry the agent. An unknown word on open has to be refused before the cli log opens, so it is no new process-exit detail.

@history_item n=14 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — `hook statusline` became an unknown hook event that prints nothing and writes no line. `− contract/hook-stdout/statusline`. The capture arms dropped to one, and `~ decision/hook-instance-check-before-obs-init` except says the --capture arm runs ahead of the check. This is the precedent for how viola hook treats a word it does not know: silently, exit 0. Adding `--agent` to hook has to fix where the agent-word refusal sits relative to the --capture arm and the hook's stdout, stderr and exit-0 rows (`decision/hook-stderr-forbidden`, `contract/hook-fail-open/exit`).

@history_item n=15 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — Founder Direction 4: a distinct detail code for each exit-21 and exit-1 cause, except a strict-modes check refused before any log opens, which is carried by stderr or --json alone. The exit-21 document's causes are closed in `viola_core::UnreachableCause` with no serde path and no log line. The `process-exit` detail enum was counted by its members. An unknown agent word refused before any home read is a pre-log refusal with no line. The planner has to decide whether it is an exit-2 usage refusal or a new closed word. If it is a new closed word, it follows the viola-core closed-type precedent and needs a schema enum member and a row.

@history_item n=16 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — `~ decision/distinct-detail-code-per-exit-cause` except added «viola console's terminal check» as a refusal that writes no line and has no detail code. This is the precedent for naming a new pre-log refusal as an exception to the distinct-code row. If the unknown `--agent` refusal is an exit-1 or exit-21 cause rather than exit 2, the row needs the same kind of named exception.

@history_item n=17 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — the exit-2 paths of `answer` and `send` write a fixed stderr line whatever --json says, with no document (`NOT_ERROR_BODIES`). Serde chains become `internal error`. The nine thiserror derives were counted. The scope leaves "the refusal's place relative to the existing exit-2 usage refusals" to P3. This is the standing shape for exit-2 usage refusals and the fixed-message rules (`decision/stderr-fixed-strings`, `decision/serde-errors-fixed-message`) that an unknown agent word must meet.

@history_item n=18 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — The closed-words entry added a §6 rule: a closed word of `schemas/diag-line.v1.json` that no build can emit leaves the schema with its emitter. Words like `batch-script-child` and `sideload_fallback` were dropped under it. Only the claude adapter exists in this entry, so `generic` / `agy` must not enter a closed log enum before an emitter exists. That matters for the P3 choice between a closed refusal word and a flag set grown entry by entry.

@history_item n=19 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — narrowed the additive-only rows `~ decision/diag-schema-additive-only`, `~ decision/log-fields-additive-only`, `~ decision/log-schema-additive-only` and `~ decision/obs-aligns-to-tests-log-format` to "must not rename or remove a field the product still emits". The operator chose this (Q2). A kind field added to any process-log or diag-line event is additive only. It needs a catalog entry under default-deny and can never be renamed while it is still emitted.

@history_item n=20 marker=2026-09-24-diagnostics-plane
**2026-09-24-diagnostics-plane** — default-deny is enforced by a top-level `unevaluatedProperties: false` in the diag-line schema (`decision/schema-top-level-unevaluated-properties`). `obs_event!` attaches only `event`, `process` and `instance` plus explicit typed fields. This is the trap if the kind is logged on any line: a field outside the catalog is a build failure (`decision/default-deny-log-fields`) and has to be added to the schema's per-event list.

@history_item n=21 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — `~ decision/claude-boundary-only-instrumentation` added the start's one trust-record line. `+ contract/start-trust-log/trust-record` (one INFO line a start on a verified CLI). `~ decision/r8-strip-logged-as-names-only` and `~ decision/env-vars-not-configuration` cover the CLAUDE_CONFIG_DIR read. These start telemetry rows are claude-specific. With `--agent claude` as the default nothing changes, but each row stays scoped to the claude adapter's start.
