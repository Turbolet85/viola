@history_item n=1 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Input Validation) — `+ decision/agent-contract-shared-validators`: the dialog response parsing, the closed DialogKind/Permit/Verdict enums and typed_text moved into the contract crate viola-agent, re-exported by the Claude adapter, an exception to shared validators living in viola-core, landed PROVISIONAL on the delegate's OF-3 word. It also set `decision/switch-refusal-order` standing. This is the direct precedent for where the agent-kind type and its word check live (viola-agent or viola-core, OF-3 still standing). Whichever home is chosen, this row and decision/shared-validators-in-core must say so.

@history_item n=2 marker=2026-12-01-hook-and-readiness-seam
**2026-12-01-hook-and-readiness-seam** (Input Validation) — `~ decision/claude-agents-read-fail-open`: the live listing now crosses the agent contract as a closed list whose read failure is the plain enum oversize/malformed, with no upstream text crossing. This is the seam Part 2 this chunk builds on. A kind-aware listing or board must keep closed failure words and no upstream text.

@history_item n=3 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** (Input Validation) — `~ decision/shared-validators-in-core` gained its first except (the Hyprland window Address validator in the seam crate), and `decision/parser-fuzz-scope` was widened to the hyprctl parsers. Precedent: a validator outside viola-core is recorded as a named except on that row, and a new parser surface joins fuzz scope.

@history_item n=4 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** (Input Validation; Threat Model Summary) — the `decision/shared-validators-in-core` except grew to name the Claude transcript path shape check in the adapter crate, and `contract/wrapper-channel-methods/hook-event` gained the optional SessionStart transcript param, which the wrapper re-checks. Both rows are in the picked set. A kind check living outside core extends that except again. Any kind carried on hook.event must be re-checked wrapper-side as the transcript param is. Ratified 2026-11-17.

@history_item n=5 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — this is the closest precedent for a new launch flag that is recorded per instance. It added `decision/launch-flags-checked` (a closed-word check, a bad value is exit 2 before anything is read), `decision/launch-flags-refused-after-dashes`, `decision/launch-pair-argv-crossing`, `decision/launch-pair-kept-to-snapshot-and-event-log` (a new snapshot field and a log-only event kind), `decision/board-launch-pair-re-parsed` and `decision/launch-pair-authenticates-nothing`. It also widened `decision/cli-input-trust-boundary` to name the closed model/effort word checks, and placed the effort check in the adapter crate (`decision/effort-word-check-in-agent-crate`). `--agent` needs the same set: the closed-word check before any read, the trust-boundary row naming it, storage limited to the snapshot and event log, the board showing the kind only when it re-parses, and a statement that the kind authenticates nothing. Ratified 2026-11-27.

@history_item n=6 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — added `decision/run-lineage-flags-checked` (run's --parent/--role, exit 2 before anything is read), `decision/board-lineage-and-links-name-checked`, `decision/lineage-kept-to-snapshot-and-event-log` and `decision/lineage-parent-authenticates-nothing`. This is a second precedent for a run flag recorded in the snapshot and event log and read back on the board only when it re-parses.

@history_item n=7 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added `decision/open-closed-argument-allowlist` (open takes only its named flags plus the word claude after the dashes; any other word is exit 2 before any home read, log, pin or spawn), `decision/open-terminal-direct-spawn` (a closed argv of one element per value, starting only the pinned `viola run` with claude), `decision/run-window-flags-checked`, `decision/board-window-and-origin-re-parsed`, `decision/window-origin-authenticates-nothing` and `decision/window-record-kept-to-snapshot-and-event-log`, and put open in `decision/state-tree-strict-modes-before-use`. Adding `--agent` to open widens both the closed allowlist (including the claude-only word after the dashes) and the closed argv to the spawned `viola run`, a boundary widening on rows ratified 2026-11-27.

@history_item n=8 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — widened `decision/open-terminal-direct-spawn` to up (only the pinned `viola revive <name> --origin` in the recorded cwd), gave revive a hidden --origin under `decision/run-window-flags-checked`, extended `contract/revive-arguments/id`'s --list conflicts, and added `contract/strict-modes-refusal/up` and `decision/up-checks-before-log-and-spawn`. It also put the recorded cwd on up's terminal argv (`decision/cwd-only-in-snapshot`, `decision/spawn-cwd-snapshot-only`, a separate widening that needed its own fork). up and revive read the snapshot and must keep their output unchanged for a claude instance. A kind carried onto up's argv would be another crossing, like the cwd.

@history_item n=9 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — the operator's own word ratified and set standing every provisional row of the launch-pair, lineage, open, up, window and switch entries: `decision/open-closed-argument-allowlist`, `decision/open-terminal-direct-spawn`, `decision/run-window-flags-checked`, `decision/launch-flags-refused-after-dashes`, the board re-parse rows, `decision/up-checks-before-log-and-spawn` and others. Amending them now changes ratified rows, so the change needs the operator's own word rather than a delegate's.

@history_item n=10 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — added adopt to every start-list row: `decision/state-tree-strict-modes-before-use`, `decision/home-tree-strict-modes-before-log`, `decision/run-refuses-socket-dir-before-start`, `decision/start-checks-home-tree-before-log-opens`, `decision/start-checks-socket-dir-before-bind`, `decision/launch-flags-checked`, `decision/claude-agents-resolved-from-path`, `decision/exec-commands-absolute-pinned-path` and the CLAUDE_CONFIG_DIR excepts. Some of these landed PROVISIONAL and were ratified later (W1/W2/W5). It is a precedent for the many rows that list the starts by name. Trap: if --agent reaches only run, open and hook, the lists that name adopt and revive need an explicit position on what those starts record as the kind.

@history_item n=11 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — added switch to `decision/launch-flags-checked`. It changed `decision/launch-pair-kept-to-snapshot-and-event-log` to one launch line at start and one per switch, never in the user's Claude settings. It added `contract/channel-frames/switch-params` and `decision/switch-method-behind-ipc-controls`. Precedent for how a recorded per-instance value gains event-log lines, and for mapping any new channel method or param to the IPC controls.

@history_item n=12 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — defined the own-state readers: per read they count `unknown_kinds`, `unknown_fields` and `torn_lines`; an unknown kind is not returned, a known-kind line with an extra key is returned and counted, readers never write, and the next append heals a torn last line. These rows are picked (`decision/readers-tolerate-torn-lines`, `decision/torn-last-line-healed-on-append`, `decision/state-readers-never-write`). A kind field or line added to events.ndjson meets these counters in older readers. An older log without the kind must read as claude with nothing else changed.

@history_item n=13 marker=2026-10-10-session-links
**2026-10-10-session-links** — made `link`/`unlink` known kinds, so the reader returns them instead of counting them under `unknown_kinds`. It added a second pass of the one events reader at the wrapper's start. This is the precedent for adding a new event kind (as the kind line may be) and its effect on the reader's known-kind set and counts.

@history_item n=14 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — `~ contract/channel-frames/hook-event-revalidation`: the wrapper-written kind child-exited joined the event kind set while the hook kinds stay five, and a hook.event of that kind is refused. If the agent kind is written as a new event kind, the same rule binds: a wrapper-only kind is never accepted from hook.event.

@history_item n=15 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — moved every snapshot reader onto `read_snapshot_or_replay` after its strict-modes check. A replayed snapshot carries no endpoint, pid or start time and yields no frame (`decision/replayed-snapshot-inert`, `decision/replayed-snapshot-fallbacks`). The hook's event and dialog paths run the instance check before obs init (`decision/hook-instance-check-first`). run and revive check the home tree before the wrapper log (`decision/start-checks-home-tree-before-log-opens`). This chunk extends `read_snapshot_or_replay`, so the kind's default (claude) must hold over a replayed snapshot too. The hook's --agent handling must sit within its check-first, fail-open order.

@history_item n=16 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** (the entry on revive reading its own state) — made revive the first caller of the classified read and the replay, behind `check_instance`, and stated that the wrapper alone writes the snapshot. These are the origin of the replay surface the scope names. Revive's reading of a kind-bearing snapshot belongs to «Revive and up per adapter», but its claude output must stay unchanged.

@history_item n=17 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — the last reshape of the snapshot. Removing statusline_command rewrote `decision/replayed-snapshot-yields-nothing`, `decision/replayed-snapshot-inert`, `decision/replayed-snapshot-fallbacks`, `contract/cli-state-root/home-flag` and `contract/cli-state-root/viola-dir`. It set `decision/hook-unknown-event-silent-exit` to "nothing read or written anywhere" and cut the capture arms to one (`decision/hook-silent-exit-zero`, `decision/hook-strict-modes-first` except). These picked rows enumerate snapshot contents and hook exits, so a kind field and a hook --agent flag must be checked against each of them.

@history_item n=18 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — `~ decision/hook-unknown-event-silent-exit` moved to a closed set of ten events, where an unknown event or an invalid VIOLA_NAME exits 0 with nothing read or written. The entry also extended hook-event-revalidation. For hook, the scope's requirement to refuse an unknown agent word before anything starts conflicts with exit 2: the hook never exits non-zero (`decision/hooks-fail-open`, `decision/hook-silent-and-exit-zero`). By this precedent, a bad --agent word on hook is a silent exit 0 that reads and writes nothing.

@history_item n=19 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — the origin of hook stdin's MAX_FRAME+1 read, the closed HookEvent mapping and the fail-open details (oversize-stdin, malformed-json, channel-unreachable). It recorded that `viola hook` shape-checks VIOLA_NAME/VIOLA_DIR. This is the base contract that a new hook flag must not disturb (`contract/hook-stdin/*`, `contract/hook-decision-detail/channel-unreachable`).

@history_item n=20 marker=2026-10-10-budget-governor
**2026-10-10-budget-governor** (the two instance checks ahead of any log) — the trap behind `decision/strict-refusal-leaves-no-trace` and `decision/strict-check-before-narrowing`: a log opened before or after a refused check narrows the home to 0700 and erases the state the check refuses. The --agent refusal must sit before any log and home read. The strict check must still come before anything that narrows.

@history_item n=21 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** (the instance check before any log) — records the trap that opening a role file narrows an existing home to 0700, so a check placed after `client::start` passes a 0770 home. It is the precedent for exit 21 and the instance pair on new verbs, and its served link/unlink entry is the Decisions record a new channel method needs. Ratified 2026-11-15.

@history_item n=22 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — extended `contract/cli-exit-codes/21` to focus and `decision/cli-frame-verbs-strict-modes-first`. A later correction removed focus from `decision/state-tree-strict-modes-before-use`, because focus runs `check_instance`, not `check_home_tree`. Trap: name each verb on the strict-modes row that matches the check it actually runs.

@history_item n=23 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — made list a strict-modes entry point whose first failure refuses the whole board (`decision/whole-board-refusal`, exit 21, no log or line). It also escaped every list row field (`escape_row`). Any kind shown on list --json or the human board sits behind this refusal and escaping.

@history_item n=24 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the board's one rule on the home) — `board::scan` holds the home to the read rule, so a readable home refuses the whole board with or without an instance. It was confirmed standing by the founder (2026-11-06-version-done-check). This is the source of `decision/list-home-read-rule` and `decision/board-home-read-rule`, which board readers of the kind inherit.

@history_item n=25 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — the MCP `list` tool reads the board through CLI list's `board_document` and spawns `claude agents --json`. The tokio ban runs per sync crate (`deny-sync.toml`), with viola-channel's Tokio client behind a feature. `contract/mcp-tools/list` and the sync-crate rows are picked. Wherever the kind's type lives (viola-agent or viola-core), it must keep those crates tokio-free, and the MCP list item must stay byte-identical for claude.

@history_item n=26 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — added viola console to `decision/claude-agents-resolved-from-path`'s callers and to the console board. The scope names the console board among the readers whose claude output must not change.

@history_item n=27 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — `~ decision/child-path-trust` except: viola console's action children are viola's own executable, never a PATH lookup. It was ratified standing at 2026-11-30T17-16-05Z-wrap. This picked row and `decision/run-pins-own-folder-first-on-path` bound how an agent's program is found. A non-claude agent's resolution must be stated against them.

@history_item n=28 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (child program resolution) — run resolves a given path as given and a bare name on PATH, handing the PTY an absolute path; a program not found is `ProgramNotFound`, and `resolve_program` returns `AgentError`. This is the source of `decision/run-resolves-absolute-program`. Selecting an agent kind must not change claude's resolution.

@history_item n=29 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — the start of run and revive writes the claude CLI's trust record keyed by the spawn directory. This widened `decision/cwd-only-in-snapshot`, `decision/spawn-cwd-snapshot-only` and the CLAUDE_CONFIG_DIR excepts (`decision/r8-claude-env-strip`, `decision/credential-strip-by-name-only`, `decision/env-not-config-channel`, `decision/no-stored-secrets`). These claude-specific start steps are picked rows. A start of another kind must state whether they run. For claude they stay unchanged. Ratified 2026-11-22.

@history_item n=30 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — the identity floor grew from eleven to thirteen names (`decision/non-identity-hook-names` heir). The capture arm gained a SessionStart env-names read (`decision/capture-arms-isolated`). These bear on `decision/parent-identity-env-stripped` and `decision/claude-credentials-stripped-from-child`, the CLAUDE strip any child start keeps.

@history_item n=31 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — added the error-body census (`product_error_writers_are_each_named`, `thiserror_messages_interpolate_nothing`) and the product error enum list (nine derives). These are the sources of `decision/every-error-writer-named` and `decision/error-messages-interpolate-nothing`. A new refusal or error type for an unknown agent word must be named in the census with a fixed message that interpolates nothing.

@history_item n=32 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — closed exit-21 causes and revive --json codes, with the exit-cause table (`no_two_codes_share_a_hint`, `every_code_is_a_code_word`). It is the precedent if a closed refusal word is chosen for `--agent generic|agy` before their adapters land: the word must be a code word with its own hint, and it joins the closed tables.

@history_item n=33 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — set the CLI home resolution order (`--home`, then the VIOLA_NAME/VIOLA_DIR instance home, then the default, with canonical_home creating nothing). This is the source of `decision/cli-home-resolution-order`, with hook keeping its own shape check. The VIOLA_DIR step was ratified at 2026-10-18-plugin-precedence-live-readings. The --agent refusal must come before this resolution reads anything.

@history_item n=34 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — added the bounded-reader census (`product_readers_are_each_bounded_or_named`) and the MCP stdin line cap. These are the sources of `decision/bounded-readers-census` and `decision/mcp-frame-cap`. Any new reader of the kind from the snapshot or log goes through the existing bounded readers or is named.
