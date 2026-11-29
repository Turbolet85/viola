@history_item n=1 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Surface: cli: 5 row(s)) — added `+ contract/cli-verbs/open`, `+ contract/viola-open/parent-default` and `+ contract/viola-revive/no-window` (then «viola revive never places a window»), because the window step reached only a start that asked for it. This is where the open start's window step and placement came in. This chunk extends that window record to `run`, `revive`, `adopt` and `up`, so it rests on these rows and amends `contract/viola-revive/no-window` again.

@history_item n=2 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli: 3 row(s), 1 of 2) — `~ contract/viola-revive/no-window`: was «never places a window»; now revive places a window only under its hidden `--origin <cli|agent>`, moving to the workspace a real snapshot recorded, or reading unplaced when none was recorded. `~ contract/viola-revive/usage`: `--list` conflicts with `--origin`. This is the exact path that makes a hand-started root come back unplaced today (it has no recorded window). Any change to what `up` / `revive --origin` does with none / `unplaced` / `placed` re-words this row.

@history_item n=3 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli: 3 row(s), 2 of 2) — added `+ contract/cli-verbs/up` (CLI-only, no MCP tool, no channel method). `~ decision/board-vs-strip` gained `viola up` re-opening the whole fleet or the named instances. `~ contract/cli-exit-codes/21` gained up's board refusal. Restoring each instance to its recorded workspace extends the `up` verb's promise, and it must stay CLI-only and keep its exit-21 board refusal.

@history_item n=4 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (ratified, the two 2026-11-24-viola-up entries) — the delegate's PROVISIONAL marks on `contract/viola-revive/no-window`, `contract/viola-revive/usage`, `decision/board-vs-strip` and `contract/cli-verbs/up` now stand on the operator's own word. The same wrap ratified 2026-11-23-model-and-effort-at-launch and 2026-11-24-switching-a-session-s-model-and-effort. Re-wording these rows now re-opens ratified text, so a change needs the operator's word, not a delegate's.

@history_item n=5 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Surface: cli: 3 row(s)) — added `+ contract/cli-verbs/adopt` (resumes a plain claude session in the current folder, with no window), and removed `− contract/cli-catch-site/internal-error` because adopt's start is silent at the catch site. Adopt is one of the start paths this chunk must give a workspace record. Its row says «with no window», which is a trap: a window record for adopt must not contradict that promise.

@history_item n=6 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (Surface: cli: 3 row(s)) — `~ contract/cli-verbs/run`, `~ contract/viola-run/start-output` and `~ contract/cli-verbs/revive` gained the start's trust step: it adds no refusal, exit code, hint, `--json` code or terminal byte, and revive keys it by the recorded directory. This is the precedent for adding a silent step to the run/revive start. A window read at `run`'s start must likewise add no byte and no refusal.

@history_item n=7 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (Surface: cli: 1 row(s)) — `~ contract/viola-run/start-output`: before the child, only a key-on start's automatic verify line and verify's own output reach the terminal (discarded under `revive --json`). This row binds what a new start step may print. A compositor read in `run` has to fit inside it.

@history_item n=8 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (the delegate's confirm ratified, `contract/viola-run/start-output`) — the 2026-11-20 start-output wording now stands on the founder's own word. Any re-wording of the passed start output for a window step re-opens a founder-ratified row.

@history_item n=9 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (Surface: cli: 4 row(s), 1 of 2) — `~ contract/cli-verbs/run` gained «nor at a switch's respawn of the child». A switch respawns the child in the same terminal, so the `run` start's window record must survive a respawn without writing a byte. The window line must not be re-recorded wrongly at a respawn.

@history_item n=10 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (Surface: cli: 2 row(s)) — `~ contract/viola-revive/usage` gained `--model` / `--effort` (conflicting with `--list`), and `+ contract/run-revive-usage/pair-after-dashes` was added. This is the earlier extension of the revive usage that `--origin` later joined. A new revive or up flag carrying a workspace would extend the same usage row and its `--list` conflict list.

@history_item n=11 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — gave `viola revive` its Output structure: a start that passes its preflight prints nothing of its own while the child holds the terminal (now `contract/viola-revive/start-output`), plus its refusal pairs and its `--list`. This is the origin of the passed-start silence that the revived, placed window must keep.

@history_item n=12 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `viola revive` takes `--json` (refusal documents, `--list --json`), and `--json` became the machine view of every data verb with revive included (`decision/json-on-every-data-verb`). Any new revive/up outcome for a missing workspace or a failed read must have its `--json` document, following this rule.

@history_item n=13 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (the `viola revive --json` post-preflight gap closed) — a start refusal that revive shares with run prints one exit-1 document. `internal-error` covers a program not found and an error of the start itself, and a `pump_child` error prints no document (`contract/run-revive-start-json/internal-error`). If a window step fails at a run/revive start, it has to fall either before or after this line. Failing after the child has held the terminal prints no document.

@history_item n=14 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the socket-directory refusal of the `run` and `revive` starts) — added the exit-1 socket-dir pair before any snapshot, child or bind, and the `socket-dir-refused` code (`contract/run-revive-start/socket-dir-refused`). This sets the start preflight's order before the snapshot. A window line written at start must land after the preflight and must not add a refusal ahead of it.

@history_item n=15 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the home-tree refusals of verify and the run and revive starts) — the run/revive start checks the home tree before the wrapper log opens. A refused check writes no line (the founder's answer). This is a constraint on any new start-time window write: nothing may be logged ahead of a refused preflight.

@history_item n=16 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the .cmd/.bat refusal leaves revive and verify) — revive's closed start-refusal codes are now `pinned-hash-mismatch`, `squatted-name`, `socket-dir-refused`, `internal-error` (a closed word leaves with its emitter). The code set is closed: a new placement failure code would widen it and needs a ruling.

@history_item n=17 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** (version census 0.2.0) — no web surface (`absence/web-surface`). The terminal fleet console tiled on Hyprland takes its own surface, and no verb has an interactive prompt (the console is not a verb's output). The «on Unix» qualifiers on the run/revive socket-dir refusal were dropped. Hyprland is the one compositor target, and placement stays a non-interactive start concern.

@history_item n=18 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — `viola mcp`'s tools are a driver's machine view of the CLI verbs' `--json` documents (`contract/mcp-tools/list`, `contract/mcp-tool-results/success`). Under the never-log floor, the window record leaves only through `list --json` and the MCP list item, so a new workspace field reaches the MCP list result through this view.

@history_item n=19 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (Surface: cli: 4 row(s), 1 of 2) — `~ decision/mcp-hides-wheel-and-handoff-verbs`: the list tool's result carries the board's held links as data. This is the precedent for the list/MCP item carrying new record data, as a window/workspace field would. The board's tree order (parents first) also matches `up`'s parents-before-children order.

@history_item n=20 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (Surface: cli: 6 row(s), 1 of 2) — `~ contract/viola-list-json/document`: its item and skipped shapes are the list payload contract (the budget member removed). The list item's shape is owned by the payload contract, not the layout, so a workspace field added to `list --json` is a payload-contract change under this row.

@history_item n=21 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (Surface: cli: 3 row(s)) — `+ contract/cli-verbs/focus`, and `~ contract/cli-exit-codes/21` named focus's strict-modes refusal. These are the compositor-reaching verb's rows beside open/up. The exit-21 row this chunk's up refusal sits in was last widened here and in 2026-11-24-viola-up.

@history_item n=22 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Surface: cli: 4 row(s)) — `~ decision/board-vs-strip` added `console` among the verbs that name no strip, and `+ contract/cli-verbs/console` was added. This is the step of `decision/board-vs-strip`'s history just before the console's `o` / `v`, both start paths this chunk must cover.

@history_item n=23 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: cli: 1 row(s)) — `~ decision/board-vs-strip` gained «the console running those verbs on its selected row»: the console acts by running the strip verbs as CLI children (F1 «Дочерний, как человек»). The console's `o` / `v` therefore reach the window record through the same CLI start paths (`open` / `revive`), not through a path of their own.

@history_item n=24 marker=2026-11-29-console-floor-keys-and-a-named-up
**2026-11-29-console-floor-keys-and-a-named-up** (Surface: console: 2 row(s)) — added `+ decision/console-keys-below-the-floor` (below 80x24 only q, Ctrl-C and a resize act, and a prompt is kept) and `+ decision/console-q-below-the-floor-in-a-prompt` (PROVISIONAL). This is the picked console row. The prior chunk named `up`, and the console's `o` / `v` paths below the floor change nothing.

@history_item n=25 marker=2026-11-28-the-fleet-on-the-founder-s-host
**2026-11-28-the-fleet-on-the-founder-s-host** (Surface: console: 1 row(s)) — added `+ decision/console-key-line-fits-floor`: the key line was cut to 79 columns so every binding shows at the floor. This chunk owns the R4b rehearsal that this chunk extends with the hand-started root's placement. Its rows and frozen record keep their old words.

@history_item n=26 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** (the masters as rows) — the master became rows: a master holds what a planner must respect and the code holds the rest, each row verified against the code. Every amendment this chunk writes takes the `+` / `~` / `−` row form on the picked handles.
