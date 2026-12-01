@history_item n=1 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (the .cmd/.bat refusal leaves revive and verify) removed `batch-script-child` from revive's closed `--json` codes and verify's `.cmd`/`.bat` pair because «a closed word no build can emit leaves with its emitter» (overseer's technical answer, inputs#I2). This is the layout-side precedent of obs-plan `decision/unemittable-schema-words-removed`, which the scope sets against adding a process role, child subject, emitted-kind or parser word ahead of its emitter: P3 should read it when it decides whether a word may enter before `viola emit` emits it. The same entry's VT-enable cut is also why `decision/plain-output-modes` lists `--json`, a non-TTY, `NO_COLOR` and `TERM=dumb` and nothing else.

@history_item n=2 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — added the `dialog-expired` wait line and changed the `session-end` annotation to «every kind without a dialog_id takes the turn-ended form» (was «every non-dialog kind»). That wording became `contract/viola-wait-output/turn-ended` and `contract/viola-wait-output/dialog-expired`. Any event kind this chunk adds to the code enum or the schema enum, if it ever reaches `viola wait`, falls under the turn-ended form unless it carries a dialog_id. Adding a kind that changes wait's printed line is a layout change under `decision/human-output-is-contract`.

@history_item n=3 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — set the shipped `viola wait` / `viola last` lines: the `session-end` line in the turn-ended form, `dialog unknown`, `waiting:` only on a terminal stderr without `--json`, one `--json` document, and `error: internal error` once. These are the picked rows `contract/viola-wait-output/*`, `decision/stdout-results-stderr-rest` and `decision/no-spinner`. They matter because the folded CI red (`viola::cli_wait_last wait_human_lines_are_linear`) asserts exactly these lines. A mend must not move them; changing a line is a design change, not a test fix.

@history_item n=4 marker=2026-10-20-t06-58-31-wrap
**2026-10-20-t06-58-31-wrap** — the founder's Epoch 5 batch removed the planning-form marks: the `dialog-expired` line now stands as his wording. This chunk cannot reword the wait dialog lines while it edits the event and kind enums.

@history_item n=5 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (the `cli` catch site's `internal-error` document under `--json`) a failure or caught panic of `viola wait` / `viola last` prints `{"v":1,"error":"internal-error","detail":null}` on stdout under `--json`, with stderr empty. Before, it printed the human line only. This is the wait output the CI-red mend must keep: results and documents on stdout, the rest on stderr.

@history_item n=6 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — made `viola mcp` a hidden verb: it appears in no `--help` row, the `HELP` literal is unchanged, and it is no screen. This is the precedent for the hidden `viola emit` verb whose process role this chunk names beside `run · hook · mcp · cli · console`: a role for a hidden verb adds no help row and no human output.

@history_item n=7 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — filed `revive --list` under the `cli` role at the one catch site, with a `revive` start staying outside it. This is an earlier case of deciding which process role a verb's work logs under, the same question this chunk closes for the new adapter or emit role.

@history_item n=8 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — removed `contract/cli-catch-site/internal-error` because adopt's start is a silent role at the catch site, like the revive start. This is a precedent for how a start's process role relates to the catch site and to `decision/stdout-results-stderr-rest`. A new role for an emitter must say whether it is silent there.

@history_item n=9 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — set the uncoloured conditions: `--json`, a pipe, `NO_COLOR` (empty included) and `TERM=dumb`. This is the origin of `decision/plain-output-modes`. Any human line that reports a diagnostics word stays plain ASCII under those modes.

@history_item n=10 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — named the `viola run` / `viola revive` passthrough in the expression-0.0 list, the passthrough clause of `decision/plain-output-modes`. An adapter's child that is not Claude, under the new child subject, runs under the same passthrough with no viola byte added.

@history_item n=11 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — `contract/cli-verbs/open` and `contract/cli-verbs/run` gained `--agent`, with `claude` the one word and the default. This bears on the scope's directive point 1: only the `claude` adapter exists, so a non-Claude child subject or emitted kind has no emitter in any build yet.

@history_item n=12 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — `contract/run-revive-start-json/internal-error` gained a cause: an agent adapter that declares no model and effort flags. This is the adapter seam's latest layout change, and the CI red folded into this chunk was read on its flip, `e5f2f66833b4`. It shows how a widening on the adapter side reaches an existing code without a new word.

@history_item n=13 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — turned the layout master into rows, each checked against the code: the picked `surface-cli` rows (`decision/human-output-is-contract`, `contract/viola-wait-output/*`, `absence/cli-deep-links`) date from this pass. Any amendment this chunk owes is written as a `+`/`~`/`−` row operation under that regime.
