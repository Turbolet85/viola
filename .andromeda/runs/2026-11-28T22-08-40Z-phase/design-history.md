@history_item n=1 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: console, 5 rows, 1 of 3) — reworded `contract/fleet-console-keys/unbound` (every key unbound *in its mode* is ignored, `a` with nothing pending included; end of input exits 0), `contract/fleet-console-keys/ctrl-c` (Ctrl-C exits 0 from every mode: list, confirm, editing line, answer prompt), `contract/fleet-console-view/more-line` (scroll window), and added `decision/console-actions-run-cli-verbs` (j/k/arrows select; l p r f v s m a o run the CLI verb as a child) and `contract/fleet-console-view/selection` (the gutter alone marks the selected row; selection over wrapped rows only). These rows are the exact base for SC 2.1.1 (keyboard reach), SC 2.1.2 (no trap: Ctrl-C and end of input from every mode) and SC 2.4.7 (gutter-only focus mark); all landed PROVISIONAL on the delegate overseer, owed the operator's word at the epoch batch.

@history_item n=2 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: console, 6 rows, 2 of 3) — added `contract/fleet-console-keys/confirm` (release and revive confirm; `y` runs, `n`/Escape leaves), `contract/fleet-console-keys/editing-line` (`send <name>: `, `switch <name>: `, `open child of <name>: `; Escape cancels), `contract/fleet-console-view/editing-line-width`, `contract/fleet-console-keys/answer` (`answer <name> permission? y allow  n deny` / `plan? y approve  n revise`; Escape answers nothing), `contract/fleet-console-keys/question` (one line, runs nothing) and `decision/console-result-rows-are-verb-output` (refusals are the verb's own unable lines, never console-made). These define the modes and their exits the no-trap audit enumerates, and the prompt labels SC 3.2.4 compares against the key line, board and help; PROVISIONAL (delegate overseer). Note: `q` is named only for the list mode and Escape is the leave key for the sub-modes — what `q` does inside a confirm, prompt or editing line is not stated by any row.

@history_item n=3 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: console, 3 rows, 3 of 3) — added `decision/console-one-action-at-a-time` (a static running line stands while a child runs; any other action key reads busy; no second child), `absence/console-adopt` and `contract/fleet-console-view/above-line`. The running line and the busy reading are what the «no spinner» clause and SC 2.1.2 (a key sequence during a ≤53.5 s child) measure; adopt's absence bounds SC 2.1.1's «every action» list. PROVISIONAL (delegate overseer).

@history_item n=4 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: cli, 4 rows) — set exceptions on `decision/no-interactive-prompt-or-pager` (`viola console` takes a selection, a confirm, an answer prompt and one editing line), `decision/step-counter-only-progress-pattern` (the console's static running line while an action child runs), `decision/ascii-only-human-output` (the editing line echoes UTF-8 as typed, controls escaped), and reworded `decision/list-is-the-board` (console acts on its selected strip only through the CLI verbs it runs as children). The running-line exception is the masters' current answer to «no spinner» in the console; the prompt exception is the scoped licence the no-trap audit checks against. PROVISIONAL.

@history_item n=5 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Surface: cli, `decision/one-progress-pattern` except + the two `state: provisional` entries) — gave `decision/one-progress-pattern` the same running-line exception and marked both `decision/one-progress-pattern` and `decision/step-counter-only-progress-pattern` `provisional` on the delegate overseer's technical word while the operator is away. The «no spinner» clause rests on two provisional rows; any amendment this chunk proposes to them stays the operator's fork.

@history_item n=6 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Typography, 1 row) — `decision/cli-ascii-only` gained the editing-line UTF-8 echo exception (his answer Q9 «Показывать как набрано»). Bears on the editing-line mode's rendering under SC 1.4.1 / 2.4.7 tests and on the 80-column cut; PROVISIONAL.

@history_item n=7 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: console, 5 rows) — added `contract/fleet-console-view/captions` (the board's six captions then `LAST`), `contract/fleet-console-view/last`, `contract/fleet-console-view/line-cut` (a line wider than the terminal cut whole ending `...`, never inside an escape), `contract/fleet-console-view/more-line` and `contract/viola-console-refusals/mid-run-home-widened` (exit 1 and the home-state pair after the terminal is restored). The line cut is what SC 2.4.7 asks the gutter to survive at 80 columns; the captions tie the console's labels to the board's for SC 3.2.4; the mid-run refusal is a mode-exit the no-trap list includes. PROVISIONAL (delegate viola-overseer).

@history_item n=8 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Surface: cli, `decision/fleet-console-not-verb-output` rule and name) — reworded to «The terminal fleet console (`viola console`), its own surface, is governed by no verb-output rule» (his answer (a)). The trap: verb-output bans (spinner, redraw, prompt, colour-mode rules) do not bind the console by themselves; the console's own Surface: console rows and the named exceptions do. PROVISIONAL.

@history_item n=9 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Anti-Patterns, 1 row) — `decision/escape-controls-in-human-output` now names the fleet console (every frame cell row-escaped, control `fleet-escape`). Any PTY witness of the frame reads escaped cells; result rows are escaped too.

@history_item n=10 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Surface: console, 3 rows; Surface: cli, 5 + 1 rows) — created the Surface: console area with `contract/fleet-console-keys/q`, `.../ctrl-c`, `.../unbound` (area choice PROVISIONAL, delegate viola-overseer), moved the help board row to `board: list, focus, console` in both `contract/help-output/verb-groups` and its twin `contract/viola-help/verb-groups`, and added `contract/viola-console-refusals/no-terminal` and `.../home-refused`. The help wording is one of the label sources SC 3.2.4 compares; any new console rule row (e.g. a no-key-trap row) belongs in this Surface: console area.

@history_item n=11 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** (version census 0.2.0 — brand, surface and bans scoped to the CLI) — scoped «no interactive prompt, no TUI mode and no pager» to a verb's output and the spinner / progress-bar / live-redrawing ban to «a verb's output», leaving the console's redraw rule to «Console scaffold»; the brand direction the console inherits. Origin of why the console is outside the verb bans: the «no spinner» clause must be read against the console's own rows, not the verb ban.

@history_item n=12 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Brand Identity, 1 row; Surface: cli, 4+4+4 rows) — `decision/run-prints-nothing-while-wrapped` now covers `viola revive` and `viola adopt` that passed preflight; `contract/viola-run-output/child-started`, `decision/silent-catch-sites`, `contract/cli-catch-site/silent-verbs`, `decision/no-json-after-child-held-terminal` extended likewise. These rows define the TUI boundary the «fleet starts keep the TUI boundary» clause reads `open`, `up` and `revive` against.

@history_item n=13 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** (Surface: cli, 2 + 1 rows) — `contract/viola-run-output/child-started` gained adopt's not-resumed end as the one write after the child released the terminal, and `decision/no-json-after-child-held-terminal` its except clause; `run` and `revive` still write nothing past the child. The precedent for how a boundary exception is stated; ratified 2026-11-27T19-07-11Z-wrap.

@history_item n=14 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Surface: cli, 6+9+4+1+1 rows) — added `contract/cli-verb-output/up`, the nine `contract/viola-up-outcome/*` words, `contract/viola-up-output/line-order`, `.../dry-run`, `.../not-live-hint`, `contract/fixed-refusal-pairs/boot-time-unread`, and reworded `decision/list-is-the-board` and the help `setup:` rows. `up`'s stdout lines and placement words are what the TUI-boundary clause reads (what `up` writes to the operator's terminal vs the spawned one) and the console's `v` (revive via `viola up`) shows as result rows; ratified at 2026-11-27T19-07-11Z-wrap.

@history_item n=15 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (ratified — the `viola up` and adopt resume-folder entries) — the operator's own word ratified every PROVISIONAL mark standing at a80df0e5, so the `up` and adopt boundary rows stand; the console-era rows (2026-11-28) landed after and stay PROVISIONAL, a distinction this chunk's claim must keep.

@history_item n=16 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Surface: cli, 6 + 8 + 2 rows) — added `name/command/open`, the eight `contract/placement-word/*` words, the origin words, and put `open` in the help `setup:` row and the fixed-unable-form lists. `open`'s printed placement word is the output the TUI-boundary clause reads, and the console's `o` editing line (`open child of <name>: `) is a label SC 3.2.4 compares against `open`.

@history_item n=17 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (Surface: cli, 6+5+3+1+1+1 rows) — added `contract/cli-verb-output/focus`, the six `contract/viola-focus-exit-1-codes/*`, `contract/viola-focus-refusals/exit-21`, and the help board row `board: list, focus`; ratified by the operator's answers to F-A/F-B/F-C/F-E («2026-11-24-viola-focus — the operator's answers to F-A, F-B, F-C and F-E ratified»). `f` in the console runs this verb and the question line points to `(f)`; its wording is a label source for SC 3.2.4.

@history_item n=18 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (Surface: cli, 4 + 3 + 3 rows) — put `switch` in the help `setup:` row, the strict-modes refusal lists and exit 13's details (`dialog-pending`, `no-session`, `child-not-ended`, `resume-failed`). The console's `m` (`switch <name>: `) result rows are these verb lines; the help label is compared under SC 3.2.4.

@history_item n=19 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — revive prints nothing once the child starts, its `--list` lines, its fixed refusal pairs (no path, pid, directory or id), and put `revive` in the help `setup:` group; the 0.0 expression row names a passed revive as the same passthrough as `run`. Origin of revive's TUI boundary that this chunk reads against the code.

@history_item n=20 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (Surface: cli, 6 rows) — added the five `contract/auto-verify-line/*` lines and `.../line-form`: a start (run / revive) prints exactly one stderr line before the child, no SGR, none under `--json`. The one sanctioned write by a start to the operator's terminal before the TUI boundary; ratified at 2026-11-22T17-29-41Z-wrap.

@history_item n=21 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** (Surface: cli, 2 rows) — reworded `contract/auto-verify-line/did-not-verify` and `.../no-stamp` (an untrusted-folder verify refusal reads the no-stamp `unstamped` line, the version left unattempted). Current form of the pre-child start lines the TUI-boundary read meets.

@history_item n=22 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — built the colour layer (only the `DIALOG` word amber, `stale` rows dim, every colour beside its word), the width source (stdout's own size, `COLUMNS` not read) and `--help` listing served verbs only. Precedent for SC 1.4.1 (colour only as a second cue) and the width rule the console's 80-column cut relies on; the console itself draws no colour.

@history_item n=23 marker=2026-10-20-epoch-5-cleanup
**2026-10-20-epoch-5-cleanup** — the cocked strip keeps its slot and shows `DIALOG` plus the kind, amber on the CLI (`decision/dialog-pending-cocked-strip`); motion and holder band cut. Anchors «states by word»: a pending dialog is carried by the word, not colour or position.

@history_item n=24 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the stale-row colour witness and where it now stands; the cli Platform narrowed to Linux terminals) — the stale row's colour layer is witnessed end to end under an outer PTY on `ubuntu-latest` (`tests/cross_list_rows.rs`), and `decision/linux-terminal-platform` reads Linux terminals only. Precedent for an outer-PTY witness of what a frame draws, the form this chunk's console tests take.

@history_item n=25 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (Iconography 2 + 1 rows; Surface: cli 2 rows) — `decision/list-six-fixed-columns` / `contract/viola-list/columns` fix the six columns, captions and slot order (tree indent inside NAME, links in `-- LINKS --`), `contract/viola-list-table/row-order` keeps name order with children under parents, `contract/cli-transfer-arrow/ascii-arrow` adds the LINKS lines. The console's caption row is these six plus `LAST`, so SC 3.2.4 checks the console's captions against this fixed set.

@history_item n=26 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (Brand Identity 3 rows; Surface: cli) — `decision/fixed-phraseology-vocabulary` lost `budget-paused` (now `open`, `RB`, `unable`, `human-typing`, `not-delivered`); exit 11 retired. The fixed vocabulary is the yardstick for SC 3.2.4's «one label per thing» across key line, prompts, board and help.

@history_item n=27 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — built the unwrapped rack: `-- UNWRAPPED - READ-ONLY --`, NAME the `sessionId`, `n/a` in WHEEL, DIALOG and CLI. The console's selection moves over wrapped rows only; unwrapped rows are states carried by the `n/a` word and the separator, relevant to SC 1.4.1 and 2.4.7.

@history_item n=28 marker=2026-09-28-cli-output-tokens
**2026-09-28-cli-output-tokens** — clap built without its `color` feature: `--help` and usage plain in every mode, every styled byte viola's own (`decision/clap-without-colour-feature`). The help is one of the labels SC 3.2.4 compares and carries no colour for SC 1.4.1.

@history_item n=29 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** (Brand Identity, 4 rows) — reworded `contract/cli-verification/verified` / `.../unverified-cli` (verified only when the stamp reads every relied row `pass`) and `contract/send-readback/unconfirmable`, added `.../context`. The CLI column word and the send readback words are states the console shows by word (SC 1.4.1) and through `s` result rows.

@history_item n=30 marker=2026-11-16T06-05-33-wrap
**2026-11-16T06-05-33-wrap** (Brand Identity, 1 row; the send trailing-only tolerance ratified) — `contract/send-readback/prompt` stands ratified: the box fills only on the matching `prompt-submitted`, trailing whitespace tolerated. With `decision/no-success-before-confirmation`, this is what a console `s` send's result row may announce; nothing confirmed before readback.

@history_item n=31 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the masters became rows (decision / contract / absence / name / overview) verified against the code. Any master row this chunk proposes on the operator's word (the «no key trap» rule, its conservative arm) takes this row form and states only what the code already does.
