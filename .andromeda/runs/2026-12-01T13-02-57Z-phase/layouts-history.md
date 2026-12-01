@history_item n=1 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — ~ contract/cli-verbs/open (the closed allowlist gains `--agent`) and ~ contract/cli-verbs/run (`--agent <AGENT>` takes claude alone, the default). This is the immediate precedent: the `--agent` seam this chunk's adapter declaration sits behind. With only `claude` accepted, no row may claim a second adapter's behaviour yet. Expect the same two rows to be touched again if the declaration changes what `run` or `open` promise.

@history_item n=2 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — ~ contract/viola-revive/usage (revive gains `--model <MODEL>` / `--effort <EFFORT>`, conflicting with `--list`) and + contract/run-revive-usage/pair-after-dashes (a `--model`/`--effort` after the dashes is a usage refusal, exit 2, one fixed stderr line echoing none of the caller's words). This chunk turns the default pair (opus · medium) and its flags into a declaration and widens the model word, so it rests on these rows. The refusal must stay fixed-text and must not echo a model word that now holds `/` or `:`. Ratified by 2026-11-27T19-07-11Z-wrap (amd-kxo2a4wf).

@history_item n=3 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — Added contract/cli-verbs/switch, contract/viola-switch-output/switched (`<name>  switched  <model> <effort>`) and contract/viola-switch-output/json-ok (the `ok` carries `model` and `effort`). It added switch to contract/frame-verbs/strict-modes-refused and extended contract/cli-verbs/run to cover silence at a switch's respawn. Switch is a reader and printer of the model word. A `/` or `:` in the new grammar reaches its stdout line and `--json` document, and the respawn re-injects the launch pair, so the declaration must keep the respawned child's argv as before. Ratified by 2026-11-27T19-07-11Z-wrap (amd-enexpeem, amd-cfh5u6ry).

@history_item n=4 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — + contract/cli-verbs/open (a new foot terminal window, a closed flag allowlist, only `claude` after `--`, no shell), plus the help rows and contract/viola-revive/no-window. `open` is where the model word lands on a terminal's argv. The no-shell, closed-allowlist promise is the constraint the widened grammar (`/`, `:`) must keep, as one argv element. The scope's premise (c), the user's own program resolution on `open`, also rests on this row.

@history_item n=5 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — + contract/cli-verbs/up (CLI-only, revives each candidate in its own terminal, parents before children). ~ contract/viola-revive/usage adds the hidden `--origin` to what `--list` conflicts with. `up` is the third start path whose program resolution the scope keeps (v3-05 clause 4), and it replays recorded launch values through revive. The revive usage row has now been edited twice; a third edit must keep the whole conflict list. Ratified by 2026-11-27T19-07-11Z-wrap (amd-j5lgq34y, amd-eontpln3).

@history_item n=6 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — ~ contract/cli-verbs/adopt (opens no window and moves none; its window is read once and recorded unplaced) and ~ contract/cli-verbs/up (revived at the recorded working directory and workspace). Both picked rows were last worded here. `adopt` shares the start in `src/run/` that this chunk changes, so the declaration and the env strip reach adopt's child too. Ratified by 2026-11-30T17-16-05Z-wrap (amd-dcf2wvvw, amd-3rkcqrps).

@history_item n=7 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — Added contract/cli-verbs/adopt (resumes a plain claude session under viola, logging as process run). It removed contract/cli-catch-site/internal-error because adopt's start is silent at the catch site, as revive's start is. The trap: a start path's refusals and output are shared by run, revive and adopt. A change to the shared start (default-pair injection, env strip) must keep adopt's silence and catch-site role.

@history_item n=8 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — ~ contract/cli-verbs/run, ~ contract/viola-run/start-output and ~ contract/cli-verbs/revive: the start writes the trust record (keyed by the recorded directory on revive), adding no refusal, exit code, hint, `--json` code or terminal byte. This is the precedent for a start-side step added with no visible output. The declared defaults and the strip should land under the same no-new-byte promise, or else amend these rows explicitly.

@history_item n=9 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — ~ contract/viola-run/start-output: before the child, only a key-on start's automatic verify line and verify's output reach the terminal (discarded under `revive --json`). This is the current wording of the passed-start output row this chunk must not disturb. Note the auto-verify child also runs under the start's environment, so the strip tiers bear on it. Ratified by 2026-11-22T17-29-41Z-wrap (amd-qfze2g56).

@history_item n=10 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — Closed the `viola revive --json` post-preflight gap: a start refusal shared with run is one exit-1 document (`pinned-hash-mismatch`, `squatted-name`, …, `internal-error` for a program not found or an error of the start itself), and a `pump_child` error prints none. It also added `stale-heartbeat` and the exit-21 `detail` causes (`strict-modes-failed`). This is the source of contract/run-revive-start-json/internal-error. A program-resolution failure under the kept resolution (scope premise c) reads `internal-error` here. Do not add a new code without amending this closed list. Ratified by 2026-11-01-t02-46-44-wrap.

@history_item n=11 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `viola revive` took `[--json]`: each refusal is one stdout document `{"v":1,"error":"<code>","detail":null}`, exit 1, empty stderr, and without `--json` the pairs stay byte-identical. `--json` became the machine view of every data verb, revive included. These are the origins of decision/json-on-every-data-verb and contract/viola-revive-json/refusal-document, which bind any revive refusal the model grammar's validation could raise.

@history_item n=12 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — Created revive's output structure: a passed start prints nothing of its own while the child holds the terminal, and each refusal is exit 1 with one `unable:` and one `hint:` line last on stderr and an empty stdout. These are the origins of contract/viola-revive/start-output and contract/viola-revive/refusal-shape, plus the passthrough expression level. A malformed argument is clap's usage error, exit 2, which is the precedent for where a model word that fails the grammar refuses.

@history_item n=13 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — The `.cmd`/`.bat` refusal left with `AgentError::BatchScriptChild`, cutting revive's closed start codes from 11 to 10. `viola <verb> --help` names the program by its executable, and colour is off under `--json`, a pipe, `NO_COLOR` and `TERM=dumb`. This is the precedent that a closed word no build can emit leaves with its emitter, and the history of the child program check that premise (c) asks about. It also feeds contract/viola-verb-help/usage and decision/plain-output-modes.

@history_item n=14 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — Added the home-tree check to the `run`/`revive` starts before the wrapper log opens (the home pair and the instance pair, exit 1, `strict-modes-failed` under `--json`). It also moved the frame verbs' exit-21 strict-modes refusal ahead of any role file or log. This fixes the start's preflight order that the injected defaults and strip must slot into, and it is the origin of contract/frame-verbs/strict-modes-refused, which switch later joined. The recorded trap: opening a role file narrows the home to 0700, so the order matters.

@history_item n=15 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** — Added `socket-dir-refused` to the start refusals shared by `run` and `revive`, made before any snapshot, child or bind (revive's `--json` codes grew to eleven). It is a precedent for how a new start-side refusal widens revive's closed `--json` code list. Any start refusal this chunk might add (an undeclared flag, a bad model word) would follow this path and need its code named.

@history_item n=16 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — Defined `viola mcp`'s tools as a driver's machine view: each result is the CLI verb's `--json` document less `v`, and no tool names release/pause/link/unlink. This is the origin of contract/mcp-tools/list and decision/mcp-hides-wheel-and-handoff-verbs. The MCP list item is one reader of the recorded model word that the scope names, so a `/` or `:` model passes through it as data.

@history_item n=17 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — ~ decision/mcp-hides-wheel-and-handoff-verbs: the list tool's result carries the board's held links as data. It also reworded the board's single write and the column widths. This is the current wording of a picked decision row: the MCP list result carries data, so a recorded model word in it is data, not a named verb. Ratified by 2026-11-27T19-07-11Z-wrap (amd-wep4qzjw).

@history_item n=18 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — ~ contract/viola-list-json/document: the `list` payload is `{items, skipped}`, its `budget` member gone. This is the current wording of the picked list `--json` row. The item shape (the list payload contract) is where a recorded model word appears in `list --json`, one of the readers the grammar widening must keep valid.

@history_item n=19 marker=2026-10-16T14-58-10-wrap
**2026-10-16T14-58-10-wrap** — `list --json`'s item and skipped shapes became the `list` payload contract in architecture §Standard Contracts, no longer tied to a web API, and the web surface was cut to a stub. The picked contract/viola-list-json/document defers its shapes to that contract, so a change to how the model word reads in a list item is an architecture-contract edit, not a layout one.

@history_item n=20 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — Built the grouped `viola --help`. `viola <verb> --help` stays clap's per-verb usage naming the executable, and the uncoloured conditions became `--json`, a pipe, `NO_COLOR` and `TERM=dumb`. This is the origin of contract/viola-verb-help/usage and decision/plain-output-modes. Any `--model`/`--effort` help text the declaration changes must stay clap's per-verb form, and the passthrough prints no colour or glyph.

@history_item n=21 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — The 0.2.0 census: no web surface (viola renders no page), Linux the one target, and the ban on interactive prompts and pagers scoped to verbs. This is the source of absence/web-surface in the plan's absences. Linux-only also bounds the program-resolution and strip premises to one OS.

@history_item n=22 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — The console runs the strip verbs (send, switch, open) on its selected row as CLI children, its editing line echoing typed text through row escaping. A model word typed into the console's switch or open prompt crosses onto a child CLI's argv. The widened grammar (`/`, `:`) and its one-argv-element promise therefore also hold on this path.
