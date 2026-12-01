@history_item n=1 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — revive's usage row gained `--model` / `--effort` (conflicting with `--list`), and `+ contract/run-revive-usage/pair-after-dashes` added a usage refusal: a launch pair after the dashes is exit 2, with one fixed stderr line that echoes none of the caller's words. This is the closest precedent for adding a launch flag (`--agent`) to run, open and hook. The unknown-agent refusal needs a place among these exit-2 usage refusals, and it must not echo the refused word.

@history_item n=2 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added `+ contract/cli-verbs/open`: open's flags are a closed allowlist (--parent, --role, --cwd, --workspace, --model, --effort, --json), and `claude` alone is allowed after `--`. Adding `--agent` to open grows that closed list, and the `viola run` argv that open spawns must carry the kind. The same entry added `contract/viola-revive/no-window`.

@history_item n=3 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — `~ contract/cli-verbs/run` now reads "nor at a switch's respawn of the child", and switch was added as a frame verb. A switch respawns the child, so the recorded kind must survive a respawn. Both of run's passthrough promises have to stay unchanged for a `claude` start.

@history_item n=4 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — `~ contract/cli-verbs/run`, `~ contract/cli-verbs/revive` and `~ contract/viola-run/start-output` gained the claude CLI's trust-record write at start, which adds no refusal, exit code, hint, `--json` code or terminal byte. These rows describe claude-specific start behaviour. Any kind other than `claude` must say whether it is reached, and a `claude` start must keep it byte for byte.

@history_item n=5 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — `~ contract/viola-run/start-output`: before the child, only a key-on start's automatic verify line and verify's own output reach the terminal. This is another claude-specific start step on a picked row. The chunk must leave it unchanged for the default `claude` kind.

@history_item n=6 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — ratified the delegate's confirm of `contract/viola-run/start-output` (from the 2026-11-20 entry) on the founder's own word. The run start-output row the chunk rests on now stands ratified, so changing it is a design change and not a provisional one.

@history_item n=7 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — added `+ contract/cli-verbs/up` (CLI-only, revives each instance in its own terminal) and changed `contract/viola-revive/no-window` and revive's usage (hidden `--origin`). up and revive read the snapshot. The scope requires their output to stay unchanged for a `claude` instance, and per-adapter revive and up belong to «Revive and up per adapter», not to this chunk.

@history_item n=8 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — `~ contract/cli-verbs/up` (recorded workspace), `~ contract/viola-revive/no-window` and `~ contract/cli-verbs/adopt`: the snapshot gained a recorded window/workspace that up and revive replay. This is the nearest precedent for adding a field to the snapshot that the readers then replay. Older state must still replay: here a missing kind reads `claude`.

@history_item n=9 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — added `+ contract/cli-verbs/adopt` (starts an instance and logs as process run) and removed `contract/cli-catch-site/internal-error`. adopt is another start that writes a snapshot and log without going through `viola run`. The scope does not name it, so the kind it records (`claude`) must be decided or noted.

@history_item n=10 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — built revive's output structure: a silent passed start, the `--list` row `<ts>  <cause>  <id>`, and the five refusal pairs, each with its hint last. Many of the picked revive rows (list-row, list-cause, list-refusals, refusals/*) come from this entry. They must stay byte-identical when revive replays a kind-bearing or kind-less snapshot.

@history_item n=11 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — gave revive its `--json` form (one exit-1 document per refusal code, the `--list` document). Without `--json`, the output is byte-identical. The picked `contract/viola-revive-json/*` rows are the machine view that must stay unchanged for `claude`.

@history_item n=12 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — closed revive's post-preflight `--json` gap: the `pinned-hash-mismatch` · `squatted-name` · `internal-error` codes; `stale-heartbeat` beside `already-live`; exit-21 `detail` causes; the `internal-error` document from the catch site; and the rule that every cause has its own hint. The codes are a closed catalogue. If the chunk adds an agent refusal word or code, it must extend the catalogue and give that cause its own hint (decision/hint-for-every-cause).

@history_item n=13 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — the hint rule's no-hint exceptions are limited to `unknown` (whose detail is a code word or nothing), `wrapper fault` and `internal error`. A new unknown-agent refusal is not among them, so it needs its own hint.

@history_item n=14 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — the home-tree refusal of the run and revive starts comes before the wrapper log opens (`contract/run-revive-start/home-tree-refused`). The scope puts the unknown-agent refusal before any home read, log, pin, spawn or frame, which means ahead of this check. The order matters.

@history_item n=15 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — added the socket-directory refusal of the run and revive starts (exit 1, before any snapshot, child or bind) and the `socket-dir-refused` code (`contract/run-revive-start/socket-dir-refused`, `contract/run-revive-start-json/socket-dir-refused`). The start's refusal order is fixed, and the kind entering the snapshot must not move ahead of it.

@history_item n=16 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — removed `batch-script-child` from revive's closed start codes: "a closed word no build can emit leaves with its emitter". It also reworded per-verb `--help` as naming the program by its executable (`contract/viola-verb-help/usage`) and dropped the VT enable from the list colour conditions. This is a precedent for the P3 choice between a closed refusal word for `generic` / `agy` and a flag set that grows entry by entry.

@history_item n=17 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — `~ contract/viola-list-json/document` (the `budget` member left the list payload), `~ contract/bay-line/cell-order`, `~ contract/cli-exit-codes/11` (retired, never reused), `~ decision/board-planning-forms-wording`, and exit 14 reading an older wrapper's `budget-paused` as `unknown`. This is a precedent for changing the list payload shape and for reading older state compatibly. Any `kind` field in `list --json` or the MCP list item changes the payload contract.

@history_item n=18 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — each MCP tool returns the CLI verb's `--json` document less `v` (`contract/mcp-tools/list`). So the MCP list item follows any change to `list --json`, and both must stay unchanged for a `claude` instance unless the kind is shown deliberately.

@history_item n=19 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — the STATUS join via one `claude agents --json` read, the unwrapped rack, the failed-read fallback, and revive's session-live check (`contract/viola-list-board/status-join`, `unwrapped-rack`, `agents-read-failure`, `contract/viola-revive/session-live-check`, `preflight-order`). These reads are claude-specific. A non-claude kind on the board belongs to «Mixed-fleet board and console», but the `claude` path must stay as it is.

@history_item n=20 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — built the board: column widths, the `unknown` WHEEL / CLI and `DIALOG unknown` cells, the list `--json` refusal, and the planning forms. It is the source of the picked column-width, `*-unknown`, columns and strict-modes rows. decision/human-output-is-contract means a kind column is a design change, so it goes into `--json` first.

@history_item n=21 marker=2026-10-13-t06-38-35-wrap
**2026-10-13-t06-38-35-wrap** — the founder confirmed WHEEL 23, the board's planning forms and list's refusal forms as his own. The board's widths and wording are ratified, so the chunk must not touch them.

@history_item n=22 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — built the styled TTY board (colour depth, uncoloured modes, stale-row dim, the width from `host_size()`, unwrapped NAME truncation) and kept per-verb `--help` as clap's usage. Several picked rows come from it (colour-depth, uncoloured-modes, name-truncation, unknown-width, viola-verb-help/usage). A new `--agent` flag shows up in clap's per-verb usage.

@history_item n=23 marker=2026-10-20-t06-58-31-wrap
**2026-10-20-t06-58-31-wrap** — the founder's Epoch 5 batch ratified the served-verbs-only help, the width from `host_size()`, and list's exit 1 on a failed log start / no row on a per-instance read error. These board read behaviours stand ratified, and they cover a snapshot the board reads with or without a kind.

@history_item n=24 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — `~ decision/board-ordered-by-name`, `~ contract/viola-list-board/single-write`, `~ contract/viola-list-board/column-widths`, `+ contract/viola-list-board/tree`, `+ contract/viola-list-board/links-block`, and `decision/mcp-hides-wheel-and-handoff-verbs` (the list result carries links as data). This is the most recent precedent for growing the board read model and the MCP list result. Any kind carried in the read model must leave the tree, widths and write order unchanged.

@history_item n=25 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — ratified the provisional rows of lineage-registry, model-and-effort-at-launch, viola-up and switching-a-session-s-model-and-effort on the operator's word. The rows the chunk extends (run/revive usage, the up/revive window rows, board tree/order) now stand ratified, so a change to them is a widening the plan must name.

@history_item n=26 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — added `+ decision/console-fleet-body-lines` and `decision/console-redraw-on-change`, and the console reuses the six captions plus `LAST` (`decision/shared-captions-fixed`). The console board is a reader of the snapshot and log that the scope says must stay unchanged for a `claude` instance. A per-kind console belongs to «Mixed-fleet board and console».

@history_item n=27 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — added `+ decision/console-board-read-off-loop` (board read on its own thread, a grown log read from its kept offset, a replaced log read whole) and the gone-row region of `~ decision/console-fleet-body-lines`. A new kind line in the events log must not break the console's incremental log read.

@history_item n=28 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — `~ decision/board-vs-strip`: the console runs the strip verbs, `open` included, as CLI children on its selected row (its open editing line). The console's open path spawns `viola open` with no agent named, so it must keep the `claude` default.

@history_item n=29 marker=2026-11-30T17-16-05Z-wrap
**2026-11-30T17-16-05Z-wrap** — moved `decision/console-board-read-off-loop` and the other console rows from provisional to standing, and ratified `decision/console-fleet-body-lines` (amd-xw4igihc, amd-5nuxl5re). Both picked console rows are standing.

@history_item n=30 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — the 0.2.0 census: no web surface (`absence/web-surface`), the console as its own surface, and the shared vocabulary reused by the console. This is the origin of the plan's absence rows that the chunk must respect. It must add no page.

@history_item n=31 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — turned the master into rows, each verified against the code. Every picked row's handle and form comes from here. A new `--agent` promise lands as `~`/`+` row operations on the cli-verbs, refusal and snapshot-facing rows, not as prose.
