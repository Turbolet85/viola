# P5 review card 2 — `2026-11-28-fleet-a11y-verification` «Fleet a11y verification» (after the review of card 1)

Written 2026-11-28T23:18:14Z. The review word on card 1 (the overseer, delegate viola-overseer, `inputs#I2`) is
folded. **The plan to open:** `.andromeda/cache/docs/2026-11-28-fleet-a11y-verification/plan.md` (rev 5, 577 lines,
the fence about 170 of them). No plan stands in a chunk's folder. Writing in that file changes no record until a
`put`. A diff of the chunk's records: `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root .
2026-11-28-fleet-a11y-verification`.

## What the review changed
- **Snapped:** the review word `inputs#I2` (`relay-1.md`), the operator's D1-D3 relay `inputs#I3`, and his live reading
  of the console's actions `inputs#I4`. `inputs.py verify`: 4 entries, 3 unchanged, 1 n/a (a message), 0 uncited.
- **Scope rev 5** adds D1, D2 (his own answers, read 2026-11-28T22:50:49Z) and D3 (technical), each `[inferred]`
  with its acceptance, control and witness. It also records T1 answered and F1-F6 held, and widens the surfaces to
  the console's loop, actions, source and text, the board read model, and `viola up`'s selection.
- **Research rev 4** gains §Review fold (the reads above), 13 files to modify (was 5), and three companion sweeps.
- **The plan is in two ordered parts, each one implement window**, as the last entry was:
  - **Part A, window 1, steps 1-10, entries 1-11 — the three mends:**
    - D3: a log grown in place read from its kept offset, and the board read on its own thread;
    - D2: one gone reader in `crates/viola-state/src/board.rs`, `viola up`'s selection moved onto it, and the
      console's `gone` rows, where only `v` acts;
    - D1: `a` on a question runs `pause` then `focus`, the second only on the first's exit 0, then the wheel line.
  - **Part B, window 2, steps 11-19, entries 12-26:** card 1's witnesses (the gutter, no SGR, the still running
    line, Ctrl-C below the floor and with a result, the revive passthrough), R4b-1 and R4b-2, the whole layers, and
    the operator pass.
- **F1-F6:** held, none planned. The forks file (`.andromeda/runs/2026-11-28T22-08-40Z-phase/founder-forks.md`)
  gains the review's section; they go to him now.

## Two questions the fold leaves to the overseer (technical) — the plan stands on the marked lean until answered

**Q1 — T1 «arm 1» and «one gone reader» do not both hold as written.**
- Arm 1 is the bash script reading `instances/`, the events logs and the heartbeat mtime itself. That is a second
  reader beside the console's, which the same word and `inputs#I3` («one reader, not two — say where it lives»)
  rule out.
- A test-only bash script cannot call the Rust reader. The one product surface that prints the reader's owed set
  without touching `list` is `viola up --dry-run --json` (it spawns nothing: `src/cmd/up.rs:228-233`), which is arm
  2's form.
- **The plan's lean:**
  - the one reader is `viola_state::board::gone_instances`;
  - the console draws it, and `up`'s `select` reads its gone instances from it (step 5, replacing
    `up.rs:249-254, 403-412`);
  - R4b-2 counts the `would-open` instances of `viola up --dry-run --json` (step 18), built and fired over the
    rehearsal's scratch home only.
- **The live arm's run of it over his home** is a viola verb his U-B answer did not name. It is his word, owed beside
  F1-F6, and R4b's live arm stays un-fired in any case.
- Options:
  1. **(the lean)** one reader, R4b-2 through `up --dry-run`;
  2. arm 1 as worded, the console's reader a second one (two readers);
  3. one reader in Rust plus a test-only binary that prints its owed names for the script (a new test-only bin, and
     still a process over his home).

**Q2 — D1's wheel line copy.** His answer: «it must tell him the wheel is now his and that `r` returns it». The plan's
literal is `<name>  wheel is yours - r returns it`: plain ASCII, the two-space gutter, ` - ` as the field
separator. A different wording is a one-literal change.

## The claim
None. v2-15 stays GATED on his re-reading of D1 and D2 (`inputs#I3`). v2-14 stays gated on its own reading. v2-30 and
v2-31 wait on real-CLI readings. **Concretization preview:** none.

## The row read
Unchanged since card 1 (pin 5549, the seven union lines and `rows-union: 7 master(s) · picked 1511 of 5057 · rule any`
quoted there). The review added surfaces after the pin: the board read model, `viola up`'s selection, the console's
loop and source. The P2 letter re-runs the row read for a P3 correction that adds a surface; for a P5 review's fold
the letter is silent. **It was not re-run.** The rows the new surfaces reach were looked up small by
`rec.py find --doc all` (`gone instances` · `dialog_hold_s` · `off its drawing and key loop`) and each stands:
- architecture · contract/list-payload/liveness and contract/list-item/liveness («gone instances are omitted»);
- architecture · decision/dialog-hold-bound;
- the four `contract/config-json/dialog-hold-s` rows (a11y-plan, architecture, obs-plan, security-plan);
- layout-templates · decision/console-agents-read-off-loop.

Every row the plan cites stands: the 28 of card 1, plus these 4. A re-run of the row read on the corrected scope costs
about 30 minutes of pickers and takes the overseer's word.

## planlint, whole (rev 5)
```
planlint v1.25 · a61c2794
fence: 26 entries · plan: doc:2026-11-28-fleet-a11y-verification/plan · research: doc:2026-11-28-fleet-a11y-verificatio…
check 9 · CI-outcome reads: 1 · leg operator exempt: 1 · Platform issues consulted: none · `none — no runner-only bull…`
check 9 · runner-only scope bullet: not read — the letter's
check 4 (5) · leg = 'live' entries: 0 · Harness rules consulted: filled · ``.claude/rules/verification-harness.md` — r…`
check 4 (5) · leg entries with a content atom: 3 · note without `atom from`: 0
check 4 (13) · operator CI-outcome reads: 1 · not ci.py conclusion: 0
check 4 (13) · job-log reads by pattern: 0
check 4 (14) · base-less git change reads outside the operator and round legs: 0
check 4 (15) · grep → wc -l counts asserting exit 0 and last line 0: 0
check 4 (16) · guards whose exclusions leave a new file in: 0 of 0 with an exclusion
check 4 (18) · entries reading a master's or a base's path the store now holds: 0
check 4 (19) · absence probes against the test names their own plan adds: 0 · probes read 0
check 4 (17) · entries reading a path the wrap writes: 0 of 20 asserting — listed, P5's read
check 4 (17) · a path the wrap writes, read from inside a program an entry runs (a suite, the ledger's tool): not read
check 2 · ledger-note entries (matrix#): 0
check 2 · entries naming no master and no matrix#: 0
check 5 · placeholders outside code: 0
check 12 (c) · step references the plan's steps lack: 0 of 19
check 12 (d) · «unchanged» claims on a name another part of the plan names: 5 of 9 — listed, P5's read
  line 85 · «not touched» · list (step 6)
  line 91 · «unchanged» · ended_after_last_start (step 4) · tests/cli_up.rs (Test Commands)
  line 147 · «unchanged» · src/console/mod.rs (step 3)
      console_run_running_line_stands_across_board_reads (Test Commands)
  line 200 · «untouched» · viola-state (step 1)
  line 527 · «byte-identical» · Board (step 4) · list (step 4)
  a claim on a name no other step, Files to modify or Test Commands names is not listed — P5's read
check 4 (4) · criterion evidence paths the plan names nowhere else: 0 of 0
hits: 0 — resolved by its check (validation.md 2 · 5 · 9 · 4 (4), (5), (13)–(16), (18)–(19) · 12 (c)); 0 is not a pass
```

- Rev 4's one HIT, `check 2 · ledger-note … matrix#v2-15 · status planned`, was resolved at rev 5. The v2-15 note
  left the Expected amendments: a ledger note is for a verified cap, and v2-15 is GATED by another record. Its
  question clause is the Beyond-the-plan row below.
- P5's read of 12 (d): `list`, `Board` and `ended_after_last_start` stay untouched, the claims the steps make. Step
  3's «unchanged» is the case's unchanged board. `viola-state`'s «untouched tree» is the baseline tree. None moves a
  line.
- `gate.py run --dry-run`: exit 0, 26 entries. `gate.py scope --lists-only`: `scope lists: parsed 13 items (new 0 ·
  modify 13 · derived 0)`. `gate.py baseline`: `seen green 6 · not seen 0 · new (key) 16 · leg 4`.
- Validation-1: aligned with scope rev 5 and the working entry; D1-D3 each have a step, a criterion and a control.

## The baselines (untouched tree, `gate.py run --entry n`)
| # | reading |
|---|---|
| 3 | red — 0 of 1880 selected: predicted |
| 4 | green — 1880 run, passed |
| 5 | red — 0 of 397 selected: predicted |
| 6 | green — `tui_console` 34 passed |
| 7 | green — `cli_up` · `cli_list` · `cli_output_plain` 43 passed |
| 8 | green — `mcp_tools` · `cross_list_rows` 15 passed |
| 9 | green — build up to date |
| 10 | recorded — QUIET, 0 s stalled, 23:00:23Z-23:15:23Z |
| 12 | red — 0 selected: predicted |
| 13 | red — 0 of 397 selected: predicted |
| 14 | green — `tui_console` · `tui_passthrough` 40 passed |
| 15 | green — the script parses |
| 16 | red — `… gone=0` with no `resumed`: predicted; the literal's must-pass reading is implement's after step 19 |
| 17 | green — the R4a rehearsal |
| 18 | green — `r4: red precondition=r4b-not-granted` |
| 19 | recorded — as 10 |

## Wrap amendments the plan expects, and whose word each lands on
| amendment | whose word |
|---|---|
| design-system · contract/fleet-console-keys/question — pause then focus, the wheel line | **his own** (D1, `inputs#I3`) |
| design-system · contract/fleet-console-view/selection, layout-templates · decision/console-fleet-body-lines, a new design-system row for the gone row's cells | **his own** (D2, `inputs#I3`) |
| layout-templates · decision/console-redraw-on-change, a new layout-templates decision for the board read on its own thread and the grown log | delegate viola-overseer (D3, technical) — PROVISIONAL |
| architecture — one gone reader of the board read model, read by the console and by `up` | delegate viola-overseer (`inputs#I2`) — PROVISIONAL |
| the four guard cells (gutter, no SGR, running line, revive passthrough) | the wrap's routine |
| design-system · contract/fleet-console-keys/q · layout-templates · decision/console-frame-floor · contract/cli-verbs/console · a11y-plan · decision/console-no-key-trap · the two F6 rows · the leaf `frontend.md` | **his own word**, F1-F6 — none planned |

## Every non-zero exit, refusal, `UNPARSED` / `INDETERMINATE` / `NOT DERIVED` line since card 1
- The bash guard refused one call: «Blocked: a pipeline tool's output piped into a filter» (`rec.py find` into
  `cut`). It was re-issued bare.
- Baseline reds 3, 5, 12, 13 and 16 (above), each the red the plan predicts.
- Rev 4's planlint HIT (check 2), resolved at rev 5 as above.
- No `UNPARSED`, `INDETERMINATE` or `NOT DERIVED` line.

## Where a letter was wrong or silent
- **T1 and «one reader»** (Q1): the two words of `inputs#I2` cannot both hold for a bash script.
- **The row read after a review fold**: the letter is silent (above). It was not re-run.
- **The step order of a two-part plan:** one plan, two windows. The plan names the boundary (step 10). No letter
  names how `/andromeda-implement` stops at a part boundary; the plan's step 10 is the instruction it reads.
- **D2's place in the board's order and its cells** («say where»): the plan's lean is after every wrapped row, sorted
  by name, LIVE `gone`, STATUS / WHEEL / DIALOG `n/a`, CLI recorded or `n/a`, LAST the age or `unknown`. The relay
  asks the plan to say it. It is his to correct at his re-reading.
- Card 1's items stand: the directive's two premises, the four history files read by search, and the new R4b
  checks' fail sides as implement's hand controls.

## Beyond the plan
1. **(standing — `.andromeda/runs/2026-11-28T22-08-40Z-phase/p5-card-1.md`)** The operator's forks F1-F6, owed to his
   word. On his answers a revision folds the chosen tests, mends and rows; parts he defers are owned by «Version
   done-check». No owner is minted here.
2. **(ended)** Card 1's row 2, «the overseer's technical answer to T1»: answered (`inputs#I2`); Q1 above is what it
   leaves.
3. The overseer's answers to Q1 and Q2.
4. The live arm's `viola up --dry-run --json` over his home (Q1's lean). This is his word, beside F1-F6; until it
   arrives R4b's live arm is not fired.
5. v2-15's question clause («on a question one line naming the session and no child») is superseded by his D1
   answer. It is the gated `2026-11-28-console-actions` record's to re-word at its clearing: no acceptance is
   edited here.
6. His live re-reading of D1 and D2 (v2-15), and of D3's feel on a release build, at a moment he names.

Apply? (yes / review / cancel)
