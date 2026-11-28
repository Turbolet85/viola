# Founder forks — phase `2026-11-28-fleet-a11y-verification` (P3 block)

Written 2026-11-28T22:53:31Z by the builder of «Fleet a11y verification», under the overseer's directive
(`chunks/2026-11-28-fleet-a11y-verification/inputs/I1-phase-a11y-directive.md.txt`, `inputs#I1`). The operator is away:
no dialog was raised. The forks marked **his** wait for his own word; the forks marked **technical** are the overseer's.

## The window

- Branch `build/viola-0.2.0` at `2f4a28d3` (= its upstream; ci#46193439642 green 7/7). Chunk promoted `pending`
  (route tx 5569), scope rev 3, research rev 1 (`doc:2026-11-28-fleet-a11y-verification/{scope,research}`).
- Row read: 7 masters, 159 picker draws, all passing on the first try, 0 dead; picked 1511 of 5057 rows; 7 history
  agents.
- Read-only compositor queries run: none. No live start, window, key to a real terminal, real `claude`, live arm or
  mutation run. Nothing of the operator's `~/.claude*` or `~/.viola` was read.
- The console was driven under its own PTY twice by a scratch probe: a test-owned home under `target/e2e-home`, `PATH`
  an empty bin dir and `HOME` a scratch user. Reads were its own `console.ndjson` and its exit only. Also run:
  `scripts/agent-run.sh run --e2e --filter 'binary(tui_console)'`, 34 passed, 0 failed.

## Measurements

### The mode-by-key table (the code at `2f4a28d3`, the 34 `tui_console` cases, the PTY probe)

| mode | key | where it lands | witness |
|---|---|---|---|
| list | Ctrl-C (0x03 anywhere in a read) | ends, exit 0, terminal restored | `src/console/mod.rs:367`, `keys.rs:45`; `console_on_interrupt_exits_zero`; probe |
| list | `q` | ends, exit 0 | `mod.rs:368`; `console_at_the_floor_logs_a_whole_frame_and_quits_on_q`; probe |
| list | `k` · Up (CSI or SS3) / `j` · Down | selection up / down over wrapped rows, clamped | `mod.rs:369-370`; probe |
| list | Escape | stays; clears a shown result | `mod.rs:371-376` |
| list | `l` · `p` · `f` | the verb's child starts; the static running line stands | `mod.rs:406` |
| list | `r` · `v` | the confirm | `mod.rs:398` |
| list | `s` · `m` · `o` | the editing line | `mod.rs:399-405` |
| list | `a` | a permission's or plan's answer prompt; on a question its one line (stays); none pending: unbound | `mod.rs:391-393, 414-437` |
| list | a verb key, no wrapped row selected | unbound, stays | `mod.rs:388-390`; probe (all eleven letters on an empty board) |
| list | a verb key while a child runs | `busy`, stays, nothing starts, nothing drawn | `mod.rs:394-396, 430` |
| list | any other key (Enter, LF, Tab, Backspace, Ctrl-Up, `y`, `n`, `x`) | unbound, stays | `mod.rs:386`; probe |
| confirm | `y` | the verb runs, back to the list | `mod.rs:451-454` |
| confirm | `n` · Escape | back to the list, nothing runs | `mod.rs:455-456`; `console_release_confirm_left_by_escape_runs_nothing` |
| confirm | Ctrl-C | ends, exit 0 | `mod.rs:449`; `console_ctrl_c_ends_from_every_mode` |
| confirm | `q`, any other key | **unbound, stays in the confirm** | `mod.rs:457-460` — no test |
| editing | a printable scalar (`q` · `j` · `k` · `y` · `n` included) | appended, stays | `mod.rs:271-276` — `q` as text: no test |
| editing | Backspace | one scalar removed, stays | `mod.rs:277` |
| editing | Enter (CR) | text handed to the verb, back to the list | `mod.rs:319-326` |
| editing | Escape | back to the list, nothing runs | `mod.rs:328`; `console_editing_line_left_by_escape_runs_nothing` |
| editing | Ctrl-C | ends, exit 0 | `mod.rs:318`; `console_ctrl_c_ends_from_every_mode` |
| editing | arrows, LF, any unbound byte | unbound, stays | `mod.rs:282` |
| answer | `y` / `n` | allow · approve / deny · revise, back to the list | `mod.rs:346-359`; `console_answer_permission_by_y`, `console_answer_plan_by_n` |
| answer | Escape | back to the list, nothing answered | `mod.rs:345`; `console_answer_left_by_escape_answers_nothing` |
| answer | Ctrl-C | ends, exit 0 | `mod.rs:344`; `console_ctrl_c_ends_from_every_mode` |
| answer | `q`, any other key | **unbound, stays in the prompt** | `mod.rs:350-352` — no test |
| result shown | no mode of its own: the list's keys | Escape clears it; any action replaces it | `mod.rs:371-376, 478` |
| refusal shown | the same: the verb's own `unable` lines are result rows | as a result | design-system `decision/console-result-rows-are-verb-output` |
| below the floor | **every key of the current mode acts as above**, while only the floor line is drawn | `mod.rs:558` runs before the draw's `fits` test (101) | probe: `j` → `down` at 60x20, `q` exit 0, Ctrl-C exit 0; no test |
| any | end of input (a read of 0) | ends, exit 0 | `mod.rs:547`; unit `console_run_goes_on_past_an_unbound_key_until_the_input_ends` |
| any | terminal hangup | **killed by SIGHUP: no `process-exit` line, no restore** | hangup probe: exit by signal 1; `console.ndjson` holds `process-start` and one `console-frame` |

- **No trap:** every mode a key reaches is left by a key. Ctrl-C ends the console from each mode, at the floor and
  below it, and each prompt is left by Escape (a confirm by `n` too). No key sequence enters a mode that has no exit.
- **`q` quits only from the list:** in a confirm or the answer prompt it is unbound, and the editing line types it.
- **Focus visible (2.4.7):** the selected row alone carries `> ` at its head (`src/human/fleet.rs:39-48`). The cut
  keeps a line's first `columns − 3` characters, so the mark survives the 80-column cut (`fleet.rs:155-160`). The
  selection is kept by name across a redraw (`src/console/view.rs:49-62`). Below the floor no selection is shown.
- **States by word (1.4.1):** the console writes no SGR (`src/human/console.rs:11-14, 102-115`). Every drawn state is
  a word: the board's words and `LAST`; `> `; `<verb>  <name>  running`; the verb's own result and `unable` lines;
  `<verb> <name>? y/n`; the editing and answer prompts; the question line; the floor line. Only a key read `busy` or
  `unbound` draws nothing.
- **Consistent identification (3.2.4):** each short key-line label is a prefix of the word its prompt and running line
  use: `rel`/`release`, `rev`/`revive`, `sw`/`switch`, `ans`/`answer`. The console has no help screen. The console's
  `revive` runs `viola up <name>` (`src/console/action.rs:57-62`); the CLI's `viola revive` is a different verb.
- **No spinner:** while a child runs the console shows one static running line (`src/human/console.rs:85-87`). It
  redraws only on a view change (`mod.rs:572-576`); the `LAST` ages move once a second as values. The 53.5 s
  is no single constant (`grep -rn '53\.5\|53_500\|53500' src/`: 0 hits). It is the sum of the verbs' own bounds a
  child can spend (a11y-plan `decision/open-live-wait-bound` 30 s, `decision/window-wait-bound` 5 s,
  `decision/hyprctl-read-deadline` 5 s). The console waits on the child's own end.
- **Fleet starts keep the TUI boundary:** `viola open` and `viola up` write only to their own stdout and stderr
  (`src/cmd/open.rs:145-185`, `src/cmd/up.rs:208-390`). The terminal they spawn runs only the pinned
  `viola run … -- claude` or `viola revive <name> --origin`. This is witnessed for `viola run`
  (`tests/tui_passthrough.rs`, four zero-viola-bytes cases) but not for a revive start.
- **R4b (the carry):**
  - Session-start reading: `read_after` reads no `session-start` line (`scripts/r4-up.sh:169-208`).
  - Parent edge: green already needs one live parent edge; with none the order reads `unread` and the verdict is red
    (`r4-up.sh:213-214`).
  - `gone`: it is the board's items not live (177), and the board omits a gone instance
    (`crates/viola-state/src/board.rs:113, 492`).
  - `up`'s own rule: it takes a gone instance whose heartbeat is older than this boot and whose log ends in no
    `session-end` after its newest `session-start` (`src/cmd/up.rs:116-129`).

## Every reached row

Search terms, each run as `rec.py find --root . --doc all`: `every mode` · `key trap` · `quit` · `spinner` · `gutter` ·
`running line` · `focus visible` (0 hits) · `TUI boundary` · `keyboard` · colour beside console/state/word · `focus`
beside console/select/visible · `label`. The pickers' rows files were also searched for the criteria's numbers and words.
«never» and «only» were read inside each reached row, not as a whole-store search (one row per hit, hundreds of hits).

**Reached (the rule bears on the console as built):**
- a11y-plan `decision/console-no-key-trap` (**provisional**, guard `console_ctrl_c_ends_from_every_mode`) — holds as
  built. It names no `q`, and says nothing of the floor line or a hangup.
- a11y-plan `decision/console-selection-by-gutter-mark` (provisional) — holds.
- a11y-plan `decision/console-editing-line-exception` — holds.
- a11y-plan `decision/cli-no-interactive-input` and `decision/cli-not-keyboard-interactive` — each has its console
  exception; holds.
- a11y-plan `decision/static-linear-output` (except: the console's redraw on size, fleet, selection and prompt) — holds.
- a11y-plan `decision/no-spinners` — «CLI output is static and linear, with no spinner or redraw», with **no console
  except**. The console's redraw reaches it unless the console is read as no «CLI output»; design-system
  `decision/fleet-console-not-verb-output` reads it that way.
- a11y-plan `decision/no-information-by-colour-alone` (SC 1.4.1) — holds: the console draws no colour at all.
- a11y-plan `decision/tui-terminal-belongs-to-child`, `decision/tui-boundary-assertions-only`,
  `decision/tui-boundary-driver-pin`, `decision/portable-pty-outer-pty-driver`, `decision/a11y-cases-inside-coverage-suite`
  — the fleet starts hold them by construction; a revive start has no boundary case.
- a11y-plan `decision/manual-keyboard-pass` — a manual pass supplements the automated one, never replaces it.
- design-system `contract/fleet-console-keys/q` («`q` quits the fleet console with exit 0», unqualified),
  `…/ctrl-c` («from every mode: the list, a confirm, the editing line and the answer prompt»), `…/confirm`,
  `…/editing-line`, `…/answer`, `…/question`, `…/unbound` («the end of the console's input also ends it with exit 0»)
  — hold, read together: `q` from the list. `…/unbound` covers a read of 0, not a hangup.
- design-system `decision/console-actions-run-cli-verbs` (provisional, «v revive (`viola up`)»),
  `decision/console-one-action-at-a-time`, `decision/console-result-rows-are-verb-output` (provisional),
  `decision/one-progress-pattern` and `decision/step-counter-only-progress-pattern` (each except: the console's
  static running line, provisional), `decision/busy-not-animated` — hold.
- design-system `contract/fleet-console-view/{selection, line-cut, above-line, more-line, captions, last,
  editing-line-width}` — hold.
- layout-templates `decision/console-frame-floor` (provisional), `decision/console-key-line-fits-floor` (guard
  `console_keys_fit_the_80_column_floor`), `decision/console-own-surface` (provisional),
  `decision/console-redraw-on-change`, `decision/console-fleet-body-lines`, `decision/console-agents-read-off-loop`
  — hold. The floor row names what is drawn below the floor, not what the keys do there.
- layout-templates `contract/cli-verbs/console` («exits 0 on quit, interrupt or end of input») — a hangup is none
  of the three, and its exit is by signal.
- security-plan `decision/console-action-child-outlives-quit`, `decision/console-agents-child-outlives-quit`
  (provisional) — a hangup leaves a running child as a quit does.
- test-plan `decision/console-restore-read-on-own-terminal`, `decision/console-actions-proven-live` — hold.

**Read and not reached:**
- The CLI colour rows (`contract/cli-colour-tokens/*`, `decision/cli-colour-amber-and-dim-only`,
  `decision/colour-only-as-second-cue`, `decision/word-beside-every-sgr`) — the `viola list` SGR, not the console.
- The help rows (`contract/help-output/verb-groups`, `contract/cli-help/group-labels`) — the console is no verb row's
  subject beyond `board: list, focus, console`.
- The `focus` exit-code and strict-modes rows — `viola focus` the verb, not focus visible.
- The `label` rows of the readiness gate, the live rig and the obs `conn` labels — another subject.

The harness leaf `.claude/rules/frontend.md` (no master row) says «`q`, Ctrl-C or the end of its input end it with
exit 0 from every mode». That is wider than the code and the design rows for `q`: a leaf re-derive for the wrap,
whatever F1's answer.

## His forks (each a product choice or a rule row; none is built on a delegate's word)

**F1 — `q` inside a prompt.** In a confirm and the answer prompt `q` is unbound; the editing line types it.
1. **Keep as built (Recommended).** `q` quits from the list. Narrow design-system `contract/fleet-console-keys/q` to
   «from the list», and pin it with tests: `q` in a confirm and the answer prompt stays, `q` is text in the editing
   line. Cost: three test cases, one row narrowed, the leaf re-derived. No product change. Why it wins: Escape already
   leaves every prompt, and a `q` typed in a send line must stay text.
2. `q` leaves a confirm and the answer prompt to the list, running nothing (the editing line still types it). Cost: a
   mode's exit changed (2 lines in `confirm_key` and `answer_key`), 2 tests, the row amended. Trade-off: one more
   exit, the same as Escape.
3. `q` quits the console from a confirm and the answer prompt. Cost: as 2. Trade-off: a mistyped `q` in a prompt
   ends the console.

**F2 — keys below the floor.** Below 80x24 only the floor line is drawn, but every key of the current mode still acts:
`r` then `y` releases a selection the human cannot see.
1. **Below the floor only `q`, Ctrl-C and a resize act; every other key is ignored, and an open prompt is kept until
   the frame fits again (Recommended).** Cost: a product change (a key gate in `press_read` or `press`, about 6
   lines), 3 tests (unit + PTY), and a layout-templates `decision/console-frame-floor` row amended. Why it wins: no key
   acts on what is not shown, and the floor stays as the operator named it.
2. Keep as built, and state it in the floor row («keys act below the floor as above it»). Cost: one row amended, two
   tests. Trade-off: a human at a quarter of a small screen can act unseen.
3. Below the floor every open prompt is cancelled and the list's keys alone act. Cost: as 1. Trade-off: a typed line
   is lost on a resize.
- Built in THIS chunk only on his word before `/andromeda-implement`; otherwise owed by «Version done-check» or a new
  entry he names.

**F3 — a terminal hangup.** Closing the console's terminal kills it by SIGHUP, with no `process-exit` line. A running
child goes on, as after a quit.
1. **Keep as built, and state it (Recommended).** Amend layout-templates `contract/cli-verbs/console` to «a hangup
   ends it by the signal, writing no line». Cost: one row amended, one PTY test. Why it wins: the terminal is gone,
   so there is nothing to restore; only a log line is missing.
2. Read SIGHUP as the end of input: exit 0, one `process-exit` line. Cost: a product change (a SIGHUP handler on the console's path, which installs no signal
   handler today — `viola verify`'s SIGINT / SIGTERM handlers are its own — plus a test), an obs row. Trade-off: a new signal path.

**F4 — the label `revive` for `viola up`.** The console's `v rev` / `revive <name>? y/n` runs `viola up <name>`,
while the CLI's `viola revive` is another verb.
1. **Keep (Recommended).** These are his own key-line words (F-K, «v revive»; design-system
   `decision/console-actions-run-cli-verbs`, provisional), consistent inside the console. Pin the prefix agreement of
   every key-line label with its prompt in a unit case. Cost: one test, no row.
2. Relabel it `up` (`v up`, `up <name>? y/n`, `up  <name>  running`). Cost: a reworded label (3 literals, 3 tests,
   2 rows). Trade-off: the human's word «revive» leaves the console.

**F5 — the provisional `decision/console-no-key-trap` row.** It stands provisional (a delegate's word at an earlier
wrap). The directive's premise that no row states it is false at HEAD.
1. **Keep its words, and confirm them on his word (Recommended).** It says only what the console does. Cost: none
   built; his confirm lifts «provisional».
2. Widen its words to the measured table: «… and Ctrl-C ends the console from every mode, below the floor too; `q`
   quits from the list». This states only what is built, but it is a row amended. Cost: one row; the floor half
   waits on F2.
3. Leave it provisional and add nothing.

**F6 — two new rule rows this entry would add** (each states only what is built; none if he says no):
1. **(Recommended)** a11y-plan: «Each fleet console key-line label is a prefix of the word its prompt and running
   line use.» Guard: the F4 unit case.
2. **(Recommended)** a11y-plan `decision/no-spinners`: add the except «the terminal fleet console, its own surface,
   which redraws its frame as `decision/static-linear-output` says». A row excepted.
3. Neither.

## Technical forks (the overseer's)

**T1 — R4b-2's form: which gone names count, and how R4b reads them.** The lean in scope rev 3, per
`src/cmd/up.rs:116-129`: the names that count are those `up`'s rule takes and that are still not live after the
operator's one `up`.
1. **The script mirrors the rule (Recommended).** It reads the names under `<home>/instances/`, each name's
   `events.ndjson` (the file R4b already reads for window and session-start lines: no `session-end` after the newest
   `session-start`, that start before this boot) and this host's `/proc/stat` `btime`. Reads: only what U-B, U-B2 and
   the carry name. Cost: about 25 script lines and a rehearsal fail side (an instance `up` takes whose revive fails,
   e.g. its recorded cwd removed). Trade-off: the newest `session-start` stands in for the heartbeat `up` reads.
2. `viola up --dry-run --json` after his `up`, its `would-open` set. One source of truth, and it spawns nothing
   (`src/cmd/up.rs:228-233`; `up_dry_run_prints_the_plan_and_spawns_nothing`). Trade-off: it runs a viola verb over
   his real home that U-B did not name, so it needs his word, not a delegate's.
3. Every name under `instances/` not live counts. Trade-off: `~/.viola/instances/adopt-probe` and any released
   instance read red.

**T2 — the tests' shape.** **(Recommended)** each prompt's ways out and the busy key as unit cases over
`State` (`src/console/mod.rs`'s `acting` / `answering`); Ctrl-C and `q` below the floor, and every mode's Ctrl-C, as
`tui_console` PTY cases; the gutter under the cut and the no-SGR frame as unit cases in `src/console/view.rs` and
`src/human/console.rs`; the revive start's zero viola bytes as a `tests/tui_passthrough.rs` case.

**T3 — one implement window.** Yes. The doable part is about 9 steps: tests over rows already stated (Ctrl-C below the
floor, the Escape and `n` exits, the gutter under the cut, the no-SGR frame, the static running line across board
reads, the revive passthrough) and the two R4b rehearsal items. The F1/F2/F3 tests join it on his word.

## After the P5 review of card 1 (2026-11-28T23:07:25Z, inputs#I2)

- **F1-F6 go to him now and stay held** — the overseer's word. Nothing of them is planned in rev 3.
- **T1 answered: arm 1, with D2's gone-rows reader the SAME reader (one, not two).** Plan rev 3 builds one reader in
  the board read model. The console and `viola up` read it, and R4b-2 reaches it through `viola up --dry-run --json`,
  since the script cannot call the reader any other way. That is arm 2's form. Card 2's Q1 puts the meeting of the
  two words to the overseer, and the live arm's use of it over his home to him.
- **D1, D2 (his own answers) and D3 (technical) are folded** (inputs#I3, inputs#I4); the plan is in two parts.

## What the plan does now

Every fork above is a product choice, a row narrowed or excepted, or a new row. None of them is a boundary widening
(the escalate rows read: `rul-r74hshif`, `rul-p2zl2kgl`, `rul-o2tr55aj`, `rul-bznresq5`), and **the doable part
stands on none of them**: tests over what the masters already state, and the two R4b items, which stand on his own
U-B2 answers and T1. So the phase goes on to P4. It plans the doable part on T1's recommended arm, marked pending the
overseer's technical answer. It holds every F-fork's tests, product lines and rows out of the plan, as owed to his word.
