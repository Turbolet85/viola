@history_item n=1 marker=2026-09-28-cli-output-tokens
**2026-09-28-cli-output-tokens** — clap (derive) built without its `color` feature, so help and usage output is plain in every mode (decision/clap-without-colour-feature). The new `--agent claude|generic|agy` flag on `run`, `open` and `hook` is a clap argument: an unknown agent word refused by clap's value parser prints plain usage text at exit 2. Exit 2 never comes from `viola hook`, and `hook` writes nothing to stderr and always exits 0, so a bad `--agent` on `hook` cannot take the clap path.

@history_item n=2 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — fixed `revive` start refusals read in a fixed order that stops at the first, none showing a path, pid, recorded directory or logged id. Also put `revive` in the `setup:` help group and made a passed revive as silent as `run` (contract/cli-start-refusal/fixed-message, decision/start-refusals-show-no-path-or-pid, decision/run-prints-nothing-while-wrapped). A revive replaying an older snapshot that has no kind must keep these pairs and that order byte for byte as `claude`.

@history_item n=3 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — gave `revive --json` its exit-1 `{"v":1,"error":"<code>","detail":null}` documents and `--list --json` (contract/viola-revive-output/json-refusal, /list). If an agent refusal is added to the start `run` and `revive` share, it reaches a machine only through this closed code list, which grows only by an amendment.

@history_item n=4 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — built the colour layer (amber `DIALOG`, dim `stale` rows, bold NAME), the NAME width cut and `--help` listing served verbs only. It precedes decision/cli-colour-amber-and-dim-only, decision/stale-strip-dimmed-not-deleted and contract/viola-list-board/name-cut. The board's claude rows must keep this rendering unchanged once the kind is in the snapshot. A kind cell or colour would break the six-field strip and the amber/dim-only rule.

@history_item n=5 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — made `mcp` a hidden verb, run by the plugin and absent from `viola --help` (decision/mcp-hidden-verb, which also says `hook` has no human design surface). `--agent` on `hook` is therefore no human-facing flag. Any wording it adds stays off `--help` and off stderr.

@history_item n=6 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — STATUS `idle`/`busy` comes from joining a wrapped row to `claude agents --json` by child pid or session id, else `unknown`. It also added the `-- UNWRAPPED - READ-ONLY --` rack, and a failed agents read prints the board as with no `claude` (contract/viola-list-board/status, /unwrapped-row, /failed-agents-read). The join is claude-specific. A replayed older snapshot reads `claude` and must still join exactly as now. How a non-claude kind reads STATUS belongs to «Mixed-fleet board and console», not to this chunk.

@history_item n=7 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (exit 2's fixed stderr lines) — exit 2 became clap usage or a fixed stderr line, whatever `--json` says, with no document, and `--json` gained a named exception (contract/cli-exit-codes/2, decision/json-one-document-on-stdout). An unknown `--agent` word refused before anything starts lands in this register. If it is not clap's usage text, it needs its own fixed line named in this row, its exceptions list and `NOT_ERROR_BODIES` (`tests/contract_error_bodies.rs`). The scope leaves its place to P3.

@history_item n=8 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (the `--json` failures the witness drives) — every CLI `--json` failure prints one document, exits its literal code, leaves stderr empty and holds no ESC, path or upstream text (decision/json-failure-documents-clean, guard `tests/cli_error_bodies.rs`). Any new refusal for an agent word must pass this guard unchanged.

@history_item n=9 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (the catch site's `internal-error` document) — `run`, `revive`'s start, `mcp` and `hook` stay silent at the catch site, under `--json` too. The catch site counts `--json` only among the arguments before a `--` (decision/silent-catch-sites, contract/cli-catch-site/silent-verbs). A new `--agent` before `--` must not change that argv reading, and `hook` stays silent whatever agent it is given.

@history_item n=10 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (`revive --json`'s documents and its codes) — closed `revive --json` exit-1 codes cover every refusal of the start it shares with `run`, and `run` prints none of these documents. A `pump_child` error prints none either (contract/viola-revive-output/json-refusal). If a per-kind start refusal is added to the shared start, this closed code list must grow by amendment.

@history_item n=11 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (a stale holder's own code) — a stale holder prints and logs `stale-heartbeat`, a live holder and a freshly replayed beat `already-live` (contract/viola-run-start-refusals/already-live, /stale-heartbeat). These refusals come from snapshot/heartbeat replay, the same replay the kind enters. An older snapshot with no kind must still reach these exact pairs and codes.

@history_item n=12 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (run's and revive's start refusals at the home-tree check) — the start checks the home tree before any log and with no child, printing the home-state or instance-state pair (contract/viola-run-start-refusals/home-tree-check). Scope says an unknown agent word is refused before any home read, log, pin, spawn or frame, so it comes before this check. This is the ordering precedent the refusal must sit ahead of.

@history_item n=13 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the socket-directory pair at the start of run and revive) — added `unable: the socket directory for <name> cannot be trusted`, refused before any snapshot, child or bind (contract/viola-run-start-refusals/socket-dir). The kind is written to the snapshot, so it must enter after this refusal point and leave its order alone.

@history_item n=14 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the .cmd/.bat refusal and batch-script-child retired) — retired a refusal tied to the child program (`AgentError::BatchScriptChild`) and its closed word from revive's codes, D-20 and exit-code row 1. It is a precedent for how a start refusal tied to the agent and its code enter or leave the closed lists. Revive's ten codes are pinned in `tests/cross_exit_causes.rs`.

@history_item n=15 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (Brand Identity; Surface: cli) — narrowed decision/fixed-phraseology-vocabulary to its present word list, reduced contract/viola-list-table/bay-line to skip counts, and retired exit 11 for good. It is the precedent for growing or shrinking the closed vocabulary: the new agent words `claude`, `generic`, `agy`, and any closed refusal word for a not-yet-built adapter, enter that vocabulary by a row amendment.

@history_item n=16 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — added the five automatic-verify start lines of `run` and `revive`, each naming the parsed claude version (contract/auto-verify-line/*). They are claude-specific start output. A `claude` start must keep them byte for byte. Whether a non-claude kind prints them is outside this chunk, but no default may change them.

@history_item n=17 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — narrowed contract/auto-verify-line/did-not-verify to a stamp that is not green and contract/auto-verify-line/no-stamp to cover an untrusted-folder refusal, with the version left unattempted. These are the current wordings of the picked auto-verify rows, which the start must keep for `claude`.

@history_item n=18 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (Iconography; Surface: cli) — fixed the six columns, their captions and their slot order, with the tree indent inside NAME and links in a `-- LINKS --` block. It also set rows in board name order with each child under its parent, and NAME width counts the indent (decision/list-six-fixed-columns, contract/viola-list/columns, contract/viola-list-table/row-order, contract/viola-list-board/name-column-width). Showing the kind on the board would need a column, which these rows forbid. Any reader of the kind leaves the six columns intact.

@history_item n=19 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — added the fixed `PAIR_AFTER_DASHES` exit-2 line for a pair after `--` of `run` or `revive` (contract/cli-exit-codes/2). It is the nearest precedent: a launch flag on `run` whose refusal before start became a fixed exit-2 stderr line with no document and was named in this row. An unknown `--agent` word placed at exit 2 extends the same row.

@history_item n=20 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added `viola open` (name/command/open, `setup:` help row, its exit-1 fixed pairs and `--json` documents, the placement and origin words). `open` spawns a closed argv to `viola run` in its terminal, and the chunk passes `--agent` through it. The picked rows contract/cli-refusal-line/fixed-unable-form and contract/help-output/verb-groups were last widened in this family of amendments.

@history_item n=21 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — added `viola up` (contract/cli-verb-output/up, the closed outcome words, line order, dry run) and its place in the help groups, ratified 2026-11-27. `up` reads snapshots to restart instances, so for a replayed older snapshot it must keep its output unchanged as `claude`. Revive and up per adapter is its own entry.

@history_item n=22 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Surface: cli) — widened contract/viola-run-output/child-started, decision/start-refusals-show-no-path-or-pid, contract/cli-start-refusal/fixed-message, decision/silent-catch-sites, contract/cli-catch-site/silent-verbs and decision/no-json-after-child-held-terminal to name `adopt`'s start. `adopt` starts through `run`'s start, so the kind written there reaches adopted instances too. These picked rows show every role that shares the start.

@history_item n=23 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Brand Identity) — widened decision/run-prints-nothing-while-wrapped to a `viola adopt` that passed its preflight. Recording the kind at start must print nothing while the child runs, for every role of that start.

@history_item n=24 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** — added the named exception in contract/viola-run-output/child-started and decision/no-json-after-child-held-terminal: only `adopt`'s not-resumed end writes after the child released the terminal, while `run` and `revive` write nothing past the child. Any kind-related output must stay inside the start, never after the child.

@history_item n=25 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — added `switch` to the `setup:` help row, the fixed-form exit-21 list and the strict-modes refusals. That is the current text of contract/help-output/verb-groups, contract/viola-help/verb-groups and contract/cli-refusal-line/fixed-unable-form. A flag adds no verb, so these rows stay unchanged unless the chunk adds a refusal form.

@history_item n=26 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Surface: cli) — added `console` to the `board:` help row and to the exit-1 fixed-form list, the last widening of the picked help and refusal-line rows. The console reads the same board model the kind enters.

@history_item n=27 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: console) — added the console's caption row (the board's six plus `LAST`) and the LAST age cell (contract/fleet-console-view/captions, /last), ratified 2026-11-30. The console is one of the readers scope says must keep its output unchanged for a `claude` instance. A per-kind board belongs to «Mixed-fleet board and console».

@history_item n=28 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (Surface: console, 2 of 2) — added the console's gone row, drawn from the board scan's instances with no row (contract/fleet-console-view/gone-row). It reads instance state and snapshots. An older snapshot without a kind must still produce the same gone row.

@history_item n=29 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Typography; Surface: cli) — added the one exception to decision/cli-ascii-only and decision/ascii-only-human-output: the console's editing line echoes UTF-8 as typed. Every other CLI output, a new agent-word refusal or line included, stays ASCII only.

@history_item n=30 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — made a start's own window read record a placement and origin word, `agent` under a parsed own `VIOLA_NAME`, else `cli` (contract/placement-word/unplaced, contract/origin-word/*). Trap: the origin word `agent` means an open from inside a wrapped session, not the agent kind. The new kind field and its words must not collide with this closed word in the start's records.

@history_item n=31 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** — widened contract/log-detail-codes/socket-dir-refused to `run`'s, `revive`'s and `adopt`'s start and to nine frame verbs. It is the latest change to which start roles write which codes to the events log, the log the kind now enters. Existing log lines and codes stay as they are for `claude`.
