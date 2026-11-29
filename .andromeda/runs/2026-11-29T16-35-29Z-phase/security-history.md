@history_item n=1 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — (Threat Model, Input Validation, Data Protection) set `~ decision/child-output-tolerant` and `~ decision/child-output-tolerant-unknown` so a failure reads as a closed failure word, with the hyprctl reply read in mind; gave `decision/shared-validators-in-core` its except for the seam crate's window Address validator; added the hyprctl reply parsers to `decision/parser-fuzz-scope`; added `+ decision/hyprctl-read-deadline` and `+ decision/hyprland-reply-text-dropped` (titles and classes dropped at the parse), plus the recorder allowlist row. This is the seam's founding precedent. If `viola run` gets its own window read, or the seam gets a new request, the chunk has to keep each hyprctl reply under the deadline, the closed failure words, fuzz and property coverage and the no-text parse.

@history_item n=2 marker=2026-11-23-seam-requests-for-viola-open
**2026-11-23-seam-requests-for-viola-open** — set `~ decision/hyprctl-read-deadline` standing at 5 s; widened `decision/hyprland-recorder-string-allowlist` to the monitors query (it keeps no string) and to the move dispatch (kept only as ok), with a guard swap; added `+ decision/hyprland-recorder-moves-own-window`. This is the precedent for adding a request to the closed seam set and its recorded fixtures (`fixtures/hyprland/<version>/`). A new request for run's own-window read must carry its own allowlist entry and recorder test.

@history_item n=3 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — (Input Validation) put the wrapper's window step on `decision/hyprctl-read-deadline` as a product caller: PATH-resolved, with the R8 strip names removed on each read. Added `+ decision/open-terminal-direct-spawn`, `+ decision/run-window-flags-checked` (the hidden `--origin` / `--place`) and `+ decision/board-window-and-origin-re-parsed`. This entry built the window step that only open-started runs take today, and the window flags this chunk extends to every start path. A plain `viola run` reading its own window widens these rows.

@history_item n=4 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — (Auth, Data Protection, Threat Model) added `+ decision/window-origin-authenticates-nothing`, `+ decision/window-step-moves-own-terminal-window`, `+ decision/window-record-kept-to-snapshot-and-event-log` (address, workspace, placement and origin, out only through list --json and MCP list) and `+ decision/open-ancestor-walk-in-memory` (at most 8 pids, never recorded). It also added open to `decision/state-tree-strict-modes-before-use`. Every new `window` line this chunk writes, for run, revive, adopt, up and console starts, falls under the NEVER-log floor of the window-record row. A run-side ancestor or parent-pid walk needs the same in-memory bound.

@history_item n=5 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (Input Validation) extended `decision/open-terminal-direct-spawn` to up, which spawns only the pinned `viola revive <name> --origin` in the recorded cwd. Extended `decision/run-window-flags-checked` to revive's hidden `--origin`, which asks a window only at the workspace a real snapshot recorded, and added `--origin` to the `--list` conflicts of `contract/revive-arguments/id`. This is the rule that up restores only from a real snapshot's workspace. Bringing a root back, a hand-started one included, rests on it, and a replayed snapshot gives no workspace.

@history_item n=6 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (Threat Model, Auth) widened `contract/cli-exit-codes/21` to up's board-scan refusal and added `+ contract/strict-modes-refusal/up` and `+ decision/up-checks-before-log-and-spawn`: the strict board scan runs before the log, and the home tree check plus the pinned re-hash run before the first spawn. Put up's terminal argv working directory into `decision/cwd-only-in-snapshot` and `decision/spawn-cwd-snapshot-only`. That crossing was first held provisional as a widening of its own. Any change to how up reads the window record has to keep this check order and the cwd rows.

@history_item n=7 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — (a later Threat Model entry, at the 2026-11-24 wrap) set `decision/cwd-only-in-snapshot` and `decision/spawn-cwd-snapshot-only` standing on the operator's W1 answer: the recorded cwd on up's terminal argv, as built. It ratifies the one sanctioned place the cwd leaves the snapshot. No workspace or placement work may put the cwd on a log line or in stdout.

@history_item n=8 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** — added `+ decision/focus-raises-only-ancestry-windows` and `+ decision/focus-ancestor-walk-in-memory`, set exit 21 for focus in `contract/cli-exit-codes/21`, and added focus to `decision/cli-frame-verbs-strict-modes-first`. Trap: the same wrap then corrected `decision/state-tree-strict-modes-before-use` to drop focus, because focus runs the instance check, not the home tree check. Each verb has to be put in the strict-modes row that matches the check it really runs.

@history_item n=9 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — added adopt's start to `decision/state-tree-strict-modes-before-use`, `decision/home-tree-strict-modes-before-log`, `decision/start-checks-home-tree-before-log-opens`, `decision/start-checks-socket-dir-before-bind`, `decision/run-refuses-socket-dir-before-start`, `decision/launch-flags-checked` and `contract/cli-json-error/internal-error`. Added `+ contract/strict-modes-refusal/adopt` and `+ decision/adopt-signals-no-foreign-process`. Adopt goes through run's own start, so a window step added to run's start reaches adopt as well. These rows name the starts one by one and have to stay exact.

@history_item n=10 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — widened `decision/window-step-moves-own-terminal-window`: monitors are read before and after the move, there is one switch back to the previously active workspace only when the move changed it, and a failed read or restore changes no placement. Added `+ decision/r7-place-script-closes-own-terminal`. This is the latest change to the window step's dispatch bound. Any new placement or restore path, such as up moving a root to its recorded workspace, must stay inside it: its own terminal's window only, at most once.

@history_item n=11 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — the operator's own word set standing `decision/window-step-moves-own-terminal-window`, `decision/window-origin-authenticates-nothing`, `decision/window-record-kept-to-snapshot-and-event-log`, `decision/open-ancestor-walk-in-memory`, `decision/open-terminal-direct-spawn`, `decision/run-window-flags-checked`, `decision/board-window-and-origin-re-parsed`, `decision/up-checks-before-log-and-spawn` and `decision/hyprland-recorder-moves-own-window`. The window rows this chunk extends are ratified as they now read. Widening them, for example a new compositor read in `viola run`, is a boundary widening that needs the operator's word: the chunk's own fork.

@history_item n=12 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — added `+ decision/r4-up-script-ends-own-processes`: the R4 rehearsal ends the wrapper first, then the stand-in agent, and only while that process's executable is the stand-in. Added `child-exited` to the kinds that `contract/channel-frames/hook-event-revalidation` refuses. The R4b placement field this chunk adds sits on this script. The script must still end only its own processes and must not dispatch to the operator's compositor.

@history_item n=13 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — added `+ decision/console-runs-verbs-as-children` (own exe, `--home`, VIOLA_NAME and VIOLA_DIR removed, no shell), gave `decision/child-path-trust` its except for the console's action children and marked it provisional, and added `+ decision/console-action-child-outlives-quit` and `+ decision/console-diagnostics-closed-words`. The console's `o` and `v` starts run as these children. A window line they write must come from the child start path, and the console's own diagnostics stay to closed words.

@history_item n=14 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — added `+ decision/console-terminal-and-home-check` and `+ contract/strict-modes-refusal/console`, later widened to a mid-run refusal at 2026-11-28-fleet-console-view. The console is one of the start paths this chunk names, and its home check comes before any log.

@history_item n=15 marker=2026-11-28-the-fleet-on-the-founder-s-host
**2026-11-28-the-fleet-on-the-founder-s-host** — gave `decision/refusals-never-block-human` its except: the console shows a refused action's own lines to the human who typed it. This is the gated entry whose R4b this chunk's placement field extends. Its frozen block keeps its words.

@history_item n=16 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — the founder ratified the recorded cwd as revive's spawn directory, read only after the strict-modes check. Revive also became an entry point of the instance check. This is the origin of `decision/cwd-only-in-snapshot` and `decision/spawn-cwd-snapshot-only`, and of revive reading snapshot state only after `check_instance`. A workspace read back at revive or up gets the same treatment.

@history_item n=17 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — `~ decision/cwd-only-in-snapshot` and `~ decision/spawn-cwd-snapshot-only` added the Claude config trust record key as a second sanctioned place for the cwd. It also widened the `decision/env-not-config-channel` and `decision/no-stored-secrets` excepts for CLAUDE_CONFIG_DIR at the start. This is the precedent: each new place a recorded value crosses to is written as a named widening.

@history_item n=18 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — (the home tree at run and revive's start, before the wrapper log) built `check_home_tree` for run and revive's start before the wrapper log opens: the origin of `decision/start-checks-home-tree-before-log-opens` and `decision/strict-modes-at-start`. Its sibling entries set `decision/strict-modes-before-read` and `decision/strict-modes-read-rule`, the read rule on the home, the instance and `diagnostics/`. A window read added to run's start has to come after these checks, never before the first log.

@history_item n=19 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — (snapshot readers onto `read_snapshot_or_replay`) moved every product snapshot reader onto the classified read or the replay, each after its strict-modes check: the origin of `decision/classified-snapshot-read-only`, `decision/strict-modes-before-snapshot-read` and `decision/snapshot-strict-checked-before-trust`. A replayed snapshot carries no endpoint, pid or start time. Up's reading of a window record has to go through the classified read, and whether a replayed snapshot yields a workspace is undecided.

@history_item n=20 marker=2026-10-10-budget-governor
**2026-10-10-budget-governor** — (the two instance checks ahead of any log) measured that opening a log before or after a refused check narrows the home to 0700 and erases the state the check refuses, so revive's check moved ahead of its log. This is the origin of `decision/strict-refusal-leaves-no-trace` and `decision/strict-check-before-narrowing`.

@history_item n=21 marker=2026-10-26-explicit-session-links
**2026-10-26-explicit-session-links** — (the instance check before any log) trap: opening a role file narrows an existing home to 0700, so a check placed after `client::start` passes a 0770 home. The guard test reads the mode after the refusal. Any new read in `viola run` or up must come after the check, never after a log or role-file open.

@history_item n=22 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — made `viola list` a strict-modes entry point where the first failure refuses the whole board with no log and no line: the origin of `decision/whole-board-refusal`. Up's strict board scan rests on it.

@history_item n=23 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — (the board's one rule on the home) put the board on `check_read` for the home, so a 0750 home is refused with or without an instance: `decision/list-home-read-rule` and `decision/board-home-read-rule`. Another entry of the same chunk built `socket_dir_ready` before any snapshot, child or bind at a start: `decision/start-checks-socket-dir-before-bind` and `contract/socket-dir-refusal/run-and-revive-start`. Up's board scan and the start paths depend on both.

@history_item n=24 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — the board's read rule confirmed by the founder (its OPEN mark ended). `decision/list-home-read-rule` stands on his word.

@history_item n=25 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (the home strict-modes check is owner and mode alone) reduced the strict-modes check to owner and mode (`mode & 0o077` read rule), with 0700/0600 and the pinned binary at 0700. This is the current form of `decision/strict-modes-check`, `decision/home-owner-only`, `decision/private-file-modes` and `decision/state-files-os-permissions`.

@history_item n=26 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — readers count torn lines, unknown kinds and unknown fields and never write. The next append heals a torn last line with one LF under the lock and logs `state-recovered`. This is the origin of `decision/readers-tolerate-torn-lines`, `decision/events-reader-bounded-lines`, `decision/state-readers-never-write` and `decision/torn-last-line-healed-on-append`. Up's reading of `window` lines from `events.ndjson` goes through this one reader.

@history_item n=27 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — set `decision/replayed-snapshot-yields-nothing`, `decision/replayed-snapshot-inert` and `contract/cli-state-root/home-flag` / `viola-dir` to their current text (a replayed snapshot has no endpoint, pid or start time; the home selects state tree, snapshot, endpoint and stamps). If a replayed snapshot should carry a window record or workspace, these rows need amending.

@history_item n=28 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** — `~ decision/logs-owner-only`: the event log, heartbeat and diagnostics files are 0600, and the owner-only append open never follows a symlink. A new `window` line appended at run's start goes through this open.

@history_item n=29 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — (the bounded-reader census) added `tests/contract_bounded_readers.rs` with `product_readers_are_each_bounded_or_named`: `decision/bounded-readers-census` and `decision/bounded-external-readers`. A new hyprctl reader in `viola run` must be bounded in its statement or named in the census.

@history_item n=30 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — (the error bodies' census) added `tests/contract_error_bodies.rs` with `product_error_writers_are_each_named` and `thiserror_messages_interpolate_nothing`: `decision/every-error-writer-named` and `decision/error-messages-interpolate-nothing`. A new error or refusal for a failed window read or a missing workspace has to be named there and must interpolate no address or workspace.

@history_item n=31 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — gave exit 21's `detail` a closed cause set. This is where `contract/cli-exit-codes/21` and its causes come from. Any new refusal from up, such as a recorded workspace that is gone, takes a closed word, never a path or pid.

@history_item n=32 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — added `+ decision/launch-flags-checked` and `+ decision/launch-pair-kept-to-snapshot-and-event-log`, and widened `decision/cli-input-trust-boundary` with the closed model-word and effort-word checks. This is the precedent for a per-instance record kept only in the snapshot and event log and re-parsed on the board. A per-start workspace record follows the same pattern, and the launch-flags row is the shape for any new run flag.

@history_item n=33 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — added switch to `decision/launch-flags-checked` and made `decision/launch-pair-kept-to-snapshot-and-event-log` "one launch line at start and one per switch". This is the precedent for a record written again within one session's life: one more line, kept to the same two places. The same shape applies to a moved window's workspace (fork: which workspace counts as "its own").

@history_item n=34 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — admitted NO_COLOR, TERM and COLORTERM as a ratified env-read widening with its own entry. This is the precedent behind `decision/new-env-read-needs-log-entry`, `decision/env-not-config-channel` and `decision/no-stored-secrets`. If run's window read needs a new environment value (for example the compositor's instance signature), it is a widening needing its own entry and the except lists.

@history_item n=35 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — the second fake-agent test seam was ratified, with the ban that another seam needs its own entry: `decision/test-seams-fake-agent-only` and `decision/no-control-switch-off`. Any stand-in compositor or test-scoped PATH hook this chunk needs to drive run's window read must not be a new seam unless it gets its own entry.

@history_item n=36 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** — introduced the shared `replace_private` helper (mode set on the temp file before any byte, sync and persist): the origin of `decision/one-replace-helper` and `decision/explicit-mode-before-write`. The snapshot rewrite that carries the window record goes through it.

@history_item n=37 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** — (Authentication & Authorization) gave `decision/explicit-mode-before-write` its except: the trust record writer keeps Claude's config file's own mode. This is the only sanctioned exception to that row.

@history_item n=38 marker=2026-10-08-first-live-test-and-self-drive
**2026-10-08-first-live-test-and-self-drive** — precedent: an agent typed keys only on a compositor the chunk started itself, nested, with the desktop lock read untouched. This fits the scope's bar on dispatching anything to the operator's compositor: any live compositor reading has to be read-only and named.
