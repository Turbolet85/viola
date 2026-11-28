# P5 review card 1 — `2026-11-28-fleet-a11y-verification` «Fleet a11y verification»

Written 2026-11-28T23:02:25Z. **The plan to open:** `.andromeda/cache/docs/2026-11-28-fleet-a11y-verification/plan.md`
(rev 2). No plan stands in a chunk's folder. Writing in that file changes no record until a `put`. A diff of the
chunk's records: `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-11-28-fleet-a11y-verification`.
The operator's forks: `.andromeda/runs/2026-11-28T22-08-40Z-phase/founder-forks.md` (F1-F6 his; T1-T3 the overseer's).

## The plan in short

- **Goal:** witness by tests what the built console already does and its rows already state. Build the two R4b items
  in `scripts/r4-up.sh`'s rehearsal form. No product line changes, no master row is edited, no capability is claimed.
- **Part 1 (steps 1-6), tests only:**
  - the `> ` gutter under the 80-column cut (unit);
  - no SGR in a drawn frame across the list and three prompts (unit);
  - the running line drawn once across board re-reads (unit);
  - Ctrl-C from a confirm left open below the floor (PTY);
  - Ctrl-C from the list with a result shown (PTY);
  - a `viola revive` start writing no viola byte to its outer terminal (PTY, `tui_passthrough`).
- **Part 2 (steps 7-9), R4b rehearsal form:**
  - R4b-1: each live instance's two newest `session-start` lines read, by counts only. The verdict line gains
    ` resumed=<r>/<n>`; green needs `r == n`. The parent edge was already required: `order=unread` reads red,
    `r4-up.sh:213-214`.
  - R4b-2: `gone` adds the names under `instances/` that `viola up`'s rule owes back (heartbeat before this boot, no
    `session-end` after the newest `session-start`) and that are not live. Green needs `gone=0`. This follows T1 arm
    1, **pending the overseer's technical answer**.
- **Touchpoints:** `src/console/view.rs`, `src/console/mod.rs`, `tests/tui_console.rs`, `tests/tui_passthrough.rs`,
  `scripts/r4-up.sh`.
- **Test Commands:** 19 entries: 15 a reader fires, 4 `operator` (`pre-push`, hygiene, the push, `ci.py`).
  - The remove-the-guard controls `gutter` · `sgr` · `still` · `confirm-int` · `revive-byte` are implement's one-shot
    `gate.py control` runs.
  - R4b's fail sides (a) a foreign session id and (b) a removed cwd are hand controls in scratch copies.
- **Held out, owed to his word:** the tests of `q` in a prompt (F1), the keys below the floor (F2), a hangup (F3)
  and the labels' prefix rule (F4/F6). Also the product mends and every row narrowed, excepted or added (F1-F6):
  design-system standing S2 binds a console witness to the rows.

## The claim

None. **Concretization preview:** none. v2-14 and v2-15 are claimed by the gated `2026-11-28-fleet-console-view` and
`2026-11-28-console-actions`, and the real tile and terminal readings are theirs. v2-30 and v2-31 wait on real-CLI
readings carried to «Version done-check» (`matrix#v2-30`, `matrix#v2-31` notes). No clause of this chunk needs a live
reading of its own: SC 2.4.7 at a real quarter-screen tile is v2-14's gated reading. No gated criterion: the scope
carries no `BLOCKED-ON`.

## The row read, verbatim

```
architecture: rows 1050 · packs 11 · picked 299 (148 by every draw) · standing 33 · 78378 B
security-plan: rows 677 · packs 7 · picked 193 (109 by every draw) · standing 33 · 58485 B
design-system: rows 381 · packs 4 · picked 249 (184 by every draw) · standing 2 · 57568 B
layout-templates: rows 245 · packs 3 · picked 81 (40 by every draw) · standing 4 · 19332 B
test-plan: rows 1392 · packs 14 · picked 247 (117 by every draw) · standing 68 · 65056 B
obs-plan: rows 1065 · packs 11 · picked 307 (164 by every draw) · standing 50 · 76262 B
a11y-plan: rows 247 · packs 3 · picked 135 (106 by every draw) · standing 22 · 37399 B
rows-union: 7 master(s) · picked 1511 of 5057 · rule any
```

- The bytes sum to 392 480 B, past 250 000 B, so P4 read the rows files **by search**, never whole.
- **Every cited row stands in the union:** 28 of 28 handles, each found once in its master's rows file (a
  `grep -c -F '{key} ·'` over `{x}-rows.md` and `{x}-standing.md`, 2026-11-28T23:02Z).
- **`[RETYPED]` lines** (the tools read each handle as the pack's row):
  - `arch-pick-p11.d3 · [RETYPED] line 57: decision/weekly-advisory is no row of the pack — read as decision/weekly-advisories, the pack's row 57`
  - `tests-pick-p6 · [RETYPED] line 53: decision/hook-fails-open-silently is no row of the pack — read as decision/hook-fails-open, the pack's row 53`
  - `obs-pick-p4.d3 · [RETYPED] line 86: decision/spans-not-serialized is no row of the pack — read as decision/spans-not-serialized-v1, the pack's row 86`
- **Re-spawns:** none (task 7/7, pick 159/159, history 7/7 on their first try; 0 dead draws).

## planlint, whole (rev 2)

```
planlint v1.25 · a61c2794
fence: 19 entries · plan: doc:2026-11-28-fleet-a11y-verification/plan · research: doc:2026-11-28-fleet-a11y-verificatio…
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
check 4 (17) · entries reading a path the wrap writes: 0 of 14 asserting — listed, P5's read
check 4 (17) · a path the wrap writes, read from inside a program an entry runs (a suite, the ledger's tool): not read
check 2 · ledger-note entries (matrix#): 0
check 2 · entries naming no master and no matrix#: 0
check 5 · placeholders outside code: 0
check 12 (c) · step references the plan's steps lack: 0 of 12
check 12 (d) · «unchanged» claims on a name another part of the plan names: 3 of 5 — listed, P5's read
  line 123 · «untouched» · tui_console (step 4) · tui_passthrough (step 6)
  line 329 · «unchanged» · console_run_running_line_stands_across_board_reads (step 3)
  line 395 · «unchanged» · 2026-11-28-the-fleet-on-the-founder-s-host (Test Commands)
  a claim on a name no other step, Files to modify or Test Commands names is not listed — P5's read
check 4 (4) · criterion evidence paths the plan names nowhere else: 0 of 0
hits: 0 — resolved by its check (validation.md 2 · 5 · 9 · 4 (4), (5), (13)–(16), (18)–(19) · 12 (c)); 0 is not a pass
```

P5's read of 12 (d) — none of the three moves a plan line:
- line 123: «the untouched tree» names the baseline tree;
- line 329: «an unchanged board» is the `still` case's input;
- line 395: the gated chunk's R4b entry prefix stays unchanged by step 7's appended field.

**The other checks:**
- `gate.py run --dry-run`: 19 entries parse.
- `gate.py scope --lists-only`: `scope lists: parsed 5 items (new 0 · modify 5 · derived 0)`.
- `inputs.py verify`: `I1 unchanged`, `uncited 0`.
- `gate.py baseline`: `seen green 5 · not seen 0 · new (key) 10 · leg 4`.
- Validation-1: the plan is aligned with scope rev 4 and the working entry. Every head clause is measured, and each is
  witnessed where a row states it or held as a named fork where none does.

## The baselines (untouched tree, `gate.py run --entry n`)

| # | reading |
|---|---|
| 3 | green — the script parses |
| 4 | red — exit 4, 0 of 1562 selected: the red the plan predicts |
| 5 | green — 1562 run, all passed |
| 6 | red — exit 1, 0 of 397 selected, `nextest-exit-4`: the red the plan predicts |
| 7 | green — `tui_console` and `tui_passthrough` whole, ok:true (7.02 s) |
| 8 | green — build up to date |
| 9 | red — `r4: green phase=after live=3 placed=2/2 order=parents-first gone=0`, no `resumed`: the red the plan predicts; its literal takes its must-pass reading at implement after step 9 |
| 10 | green — the R4a rehearsal |
| 11 | green — `r4: red precondition=r4b-not-granted` |
| 12 | recorded — QUIET, 0 s stalled; `/tmp` 26336 MB free |

## Wrap amendments the plan expects, and whose word each lands on

| amendment | whose word |
|---|---|
| a11y-plan · decision/console-selection-by-gutter-mark — guard `view_selected_row_past_the_columns_keeps_its_gutter` | the wrap's routine (a guard cell; the row stays provisional, his confirm owed) |
| layout-templates · decision/console-own-surface — guard `console_run_frame_holds_no_sgr` | the wrap's routine (as above) |
| design-system · decision/console-one-action-at-a-time — guard `console_run_running_line_stands_across_board_reads` | the wrap's routine |
| a11y-plan · decision/tui-terminal-belongs-to-child — guard `tui_revive_start_adds_no_viola_bytes` | the wrap's routine |
| design-system · contract/fleet-console-keys/q (F1) · layout-templates · decision/console-frame-floor (F2) · layout-templates · contract/cli-verbs/console (F3) · a11y-plan · decision/console-no-key-trap (F5) · the two F6 rows · the leaf `.claude/rules/frontend.md` | **his own word** — none planned; each waits on its fork |

## Every non-zero exit, refusal, `UNPARSED` / `INDETERMINATE` / `NOT DERIVED` line

- The bash guard refused two `cd` calls into the run dir («Blocked: cd … moves the session cwd»). Each was re-issued
  with absolute paths.
- The Grep tool is not available in this session; searches ran through the bash `grep`.
- `scripts/agent-run.sh run --integration --filter 'binary(tui_console)'` read `nextest-exit-4` with exit 1: the
  `tui_` stem is the E2E layer's. Re-run as `--e2e`: 34 passed.
- The first PTY probe's end-of-input case read «NOT EXITED within 8.0s, killed». It was a probe artifact (its drain
  thread held the master open); the hangup probe read exit by SIGHUP.
- Baseline reds 4 (exit 4), 6 (exit 1) and 9 (an atom unmet) are above, each the red the plan predicts.
- At the session-start dashboard, before this skill: `records · INDETERMINATE: rec.py check exited 3 — rec.py check:
  timed out after 120 s` (`health.py`); the same check, run bare in the background, printed `check: clean`.
- No `UNPARSED`, `NOT DERIVED` or other `INDETERMINATE` line in this run.

## Where a letter was wrong or silent

- **The directive's fact** «NO master row states a no key trap rule» is false at HEAD: a11y-plan
  `decision/console-no-key-trap` stands, provisional (landed at the console-actions wrap). Scope rev 3 marks it
  `[premise-corrected]`, and F5 asks him about the row.
- **The directive's 53.5 s:** I first read it as falsified by a grep for one constant. The a11y history names it as the
  sum of the verbs' own bounds (30 s + 5 s + 5 s …). Scope rev 4, research rev 2 and the forks file were re-worded,
  and the evolve record was retracted.
- **The carry** asks «this chunk's P1» to state which `instances/` names count against green. P1 left it open, and P3
  closed it (scope rev 3, R4b-2, `up.rs:116-129`); the read's form is T1.
- **Directive item 6** asks that a rehearsal's FAIL side be measured before it is written into the plan. The new
  verdict field's atom is measured able to fail (baseline 9 red). The two new checks' own red readings (hand
  controls a, b) cannot be measured before the checks exist: they are implement's, before any graded use.
- **SKILL.md P4** reads each master's history file whole. The architecture, security-plan, obs-plan and test-plan
  history files (about 100 KB) were read by search for the chunk's terms and their leading items. The a11y,
  design-system and layout-templates ones were read whole or by their console items. This is recorded in the plan
  step's evolve `problem`.
- **T1 arm 1** reads the heartbeat file's mtime, a stat whose content is never read. U-B and U-B2 named the board,
  the window lines and the session-start lines. The heartbeat read is a new read on his home's files for the live
  arm, under the delegate's PROVISIONAL carry, not his own word; the overseer rules T1.

## Beyond the plan

1. The operator's forks F1-F6 (`founder-forks.md`), owed to his word, each with its recommendation. On his answers a
   **revision** of this plan folds the chosen tests, mends and rows, or the parts he defers are owned by
   «Version done-check». No owner is minted here.
2. The overseer's technical answer to T1 (R4b-2's read form). The plan stands on arm 1 until it arrives; another
   arm is a revision.

Apply? (yes / review / cancel)
