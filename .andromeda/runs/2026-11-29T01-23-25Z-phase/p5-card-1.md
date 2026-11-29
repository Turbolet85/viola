# P5 review card 1 — 2026-11-29-console-floor-keys-and-a-named-up («Console floor keys and a named up»)

**Plan:** `doc:2026-11-29-console-floor-keys-and-a-named-up/plan` rev 3, its render at
`.andromeda/cache/docs/2026-11-29-console-floor-keys-and-a-named-up/plan.md` to open in an editor. No plan stands in a
chunk's folder; writing in that file changes no record until a `put`;
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-11-29-console-floor-keys-and-a-named-up`
diffs the chunk's records. Research rev 1, scope rev 3.

## Goal
F2: below the 80x24 floor only `q` (from the list), Ctrl-C and a resize act; every other key is read, logged
`unbound` and dropped; a confirm, the answer prompt and the editing line with its text are kept and drawn again once
the frame fits. F8: a named `viola up` takes every gone instance whatever its heartbeat; the unnamed rule and
`not-taken` for an unscanned name unchanged; `console_revive_reaches_an_ended_instance` drops its back-dated
heartbeat. F7: stands built (`scripts/r4-up.sh:69-71`, `:195`, `:264`); no script line changes, its rehearsal and
grant-refusal probe re-run green, the live arm not fired. One implement window. No capability claimed (v2-15 stays
gated; v2-30 and v2-31 stay pooled — not this entry's).

## Top acceptance criteria
- `pick`'s named arm takes all four kinds of gone instance; the unnamed arm leaves out one ended or killed this boot.
- Over the fakes the unnamed `up` spawns nothing and `up e-ended n-ended-now t-this-boot` prints three
  `live  placed` lines, exit 0; an unscanned name still reads `not-taken`, exit 1.
- Below the floor: six unit cases (list, confirm, answer, editing line, interrupt from every mode, the run loop);
  three PTY cases (selection keys dropped, a confirm kept and run once the frame fits, `v` on a gone row ended this
  boot) plus the unchanged Ctrl-C-below-the-floor case.
- R4b rehearsal green with its one dry run; the live arm refuses `r4b-not-granted` first.

## Touchpoints
`src/cmd/up.rs` · `src/console/mod.rs` · `tests/cli_up.rs` · `tests/tui_console.rs`. No new file. Read only:
`src/console/frame.rs`, `keys.rs`, `action.rs`, `src/cmd/revive.rs`, `crates/viola-state/src/board.rs`,
`scripts/r4-up.sh`.

## Test commands (19 entries; baselines on the untouched tree)
1 fmt · 2 clippy · 3 the new unit cases — red, vacuous (0 of 1572 selected) · 4 `cargo nextest run -p viola
--features fake-agent --bins` — green 1572/1572 · 5 build — green · 6 the renamed `cli_up` case — red, vacuous (0 of
704) · 7 `binary(cli_up) | binary(cli_machine_contract)` — green 17/17 · 8 the three PTY cases — red, 1 of 3 (the
back-dated case) · 9 `binary(tui_console)` — green 37/37 · 10 R4b rehearsal — green `resumed=3/3` · 11 grant refusal
— green · 12 hostwatch — recorded, QUIET · 13-15 the three layers, seen green at the last wrap · 16-19 operator:
pre-push (the WATCH cry-32qk5vp2 read there, 2/3), hygiene, push, `ci.py conclusion`. No smoke: no touched file is a
declared boot-path member (test-plan · decision/boot-paths-declared-once). No `gate.py control` is planned: every new
case's control is implement's red-before-green run.

## The phase's record, in one block (directive item 6)

**The union's per-master lines and the `rows-union` line** — the second read, on scope rev 3 (verbatim):
```
architecture: rows 1051 · packs 11 · picked 91 (31 by every draw) · standing 18 · 28804 B
security-plan: rows 677 · packs 7 · picked 144 (92 by every draw) · standing 11 · 43028 B
design-system: rows 382 · packs 4 · picked 35 (19 by every draw) · standing 5 · 11292 B
layout-templates: rows 246 · packs 3 · picked 27 (15 by every draw) · standing 0 · 6789 B
test-plan: rows 1393 · packs 14 · picked 150 (74 by every draw) · standing 46 · 43569 B
obs-plan: rows 1065 · packs 11 · picked 154 (86 by every draw) · standing 34 · 40343 B
a11y-plan: rows 248 · packs 3 · picked 33 (6 by every draw) · standing 8 · 12008 B
rows-union: 7 master(s) · picked 634 of 5062 · rule any
```
The first read, on scope rev 1, before P3's correction (verbatim):
```
architecture: rows 1051 · packs 11 · picked 104 (41 by every draw) · standing 35 · 32478 B
security-plan: rows 677 · packs 7 · picked 175 (107 by every draw) · standing 9 · 51223 B
design-system: rows 382 · packs 4 · picked 81 (56 by every draw) · standing 0 · 21376 B
layout-templates: rows 246 · packs 3 · picked 46 (33 by every draw) · standing 0 · 11003 B
test-plan: rows 1393 · packs 14 · picked 171 (72 by every draw) · standing 59 · 48134 B
obs-plan: rows 1065 · packs 11 · picked 225 (136 by every draw) · standing 9 · 57129 B
a11y-plan: rows 248 · packs 3 · picked 52 (18 by every draw) · standing 22 · 15465 B
rows-union: 7 master(s) · picked 854 of 5062 · rule any
```

**Every cited row in the union or its standing list?** Yes but one: every row the plan cites stands in the second
union's rows files, save (test-plan · decision/boot-paths-declared-once), read by `rec.py find --root . --doc
test-plan --text "boot-paths-declared-once"` and `rec.py get dec-52azrfin`, cited by its handle for the smoke absence.

**planlint's own lines, whole** (P5 step 1, plan rev 3):
```
planlint v1.25 · a61c2794
fence: 19 entries · plan: doc:2026-11-29-console-floor-keys-and-a-named-up/plan · research: doc:2026-11-29-console-floo…
check 9 · CI-outcome reads: 1 · leg operator exempt: 1 · Platform issues consulted: none · `none — no runner-only bull…`
check 9 · runner-only scope bullet: not read — the letter's
check 4 (5) · leg = 'live' entries: 0 · Harness rules consulted: none · `none — no live leg in this chunk: R4b's live …`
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
check 12 (c) · step references the plan's steps lack: 0 of 8
check 12 (d) · «unchanged» claims on a name another part of the plan names: 5 of 6 — listed, P5's read
  line 43 · «not touched» · plan (Test Commands) · act (Test Commands)
  line 60 · «unchanged» · State::press_read (step 5) · press_read (step 5)
  line 274 · «unchanged» · not-taken (Test Commands)
      up_plan_takes_a_named_gone_instance_whatever_its_heartbeat (step 2)
  line 282 · «unchanged» · not-taken (Test Commands) · cli_machine_contract (Test Commands)
  line 293 · «unchanged» · binary(tui_console) (Test Commands)
  a claim on a name no other step, Files to modify or Test Commands names is not listed — P5's read
check 4 (4) · criterion evidence paths the plan names nowhere else: 0 of 0
hits: 0 — resolved by its check (validation.md 2 · 5 · 9 · 4 (4), (5), (13)–(16), (18)–(19) · 12 (c)); 0 is not a pass
```
The five 12 (d) claims, read: each holds after the chunk (step 1 leaves `plan`, `act` and `upped`'s refusal as they
are; step 4 leaves the board take as it is; no step edits `cli_machine_contract` or the Ctrl-C-below-the-floor case).

**Every wrap amendment the plan expects, with whose word it lands on:**

| master · row | change | whose word |
|---|---|---|
| layout-templates · decision/console-frame-floor | below the floor only `q` from the list, Ctrl-C and a resize act; the rest dropped; an open prompt kept and drawn again once the frame fits | the operator's own, F2 (`inputs#I2`) |
| design-system · contract/fleet-console-keys/unbound | names the keys dropped below the floor | his own, F2 |
| design-system · contract/fleet-console-keys/confirm, /answer, /editing-line | `n`, Escape, Enter act at or above the floor; below it the prompt is kept | his own, F2 |
| a11y-plan · decision/console-no-key-trap | below the floor `n` and Escape are dropped; Ctrl-C ends from every mode | his own, F2 (the row stands on his F5, answered in the same batch) |
| security-plan · decision/console-editing-line-bounded | below the floor only Interrupt ends the read | his own, F2 |
| architecture · decision/up-selection-rule | a named instance is taken when gone, whatever its heartbeat and its log's end; the unnamed rule word for word | his own, F8 |
| architecture · contract/cli-verbs/up | a name given takes that instance when gone; an unscanned name reads `not-taken` | his own, F8 |
| design-system · contract/viola-up-outcome/not-taken | the heartbeat clause leaves | his own, F8 |
| test-plan · decision/window-reopen-proven-live | R4b's live arm runs one `viola up --dry-run --json` over the home it reads, its grant refusal first | his own, F7 |

No escalate pattern is met: no row this plan reaches widens a boundary (the four playbook rows read; see the leans).

**Every `[RETYPED]` line and re-spawn:**
- first read, pick-p2: `obs-pick-p8.d3 · [RETYPED] line 64: decision/run-worker-panic-ends-session is no row of the pack — read as decision/run-worker-panic-ends-run, the pack's row 64`
- second read, pick-p1: `arch-pick-p8.d2 · [RETYPED] line 22: decision/recorded-fixtures-scrubbed-and-hygiene-walked is no row of the pack — read as decision/recorded-fixtures-scrubbed, the pack's row 22`
- second read, pick-p1: `arch-pick-p10.d3 · [RETYPED] line 24: decision/codes-only-process-logs-per-role is no row of the pack — read as decision/codes-only-process-logs, the pack's row 24`
- second read, pick-p1: `security-pick-p3 · [RETYPED] line 17: decision/console-key-reader-bounded-and-closed is no row of the pack — read as decision/console-key-reader-bounded, the pack's row 17`
- second read, pick-p2: `tests-pick-p1.d3 · [RETYPED] line 88: contract/cli-tests-as-subprocess is no row of the pack — read as decision/cli-tests-as-subprocess, the pack's row 88`
- second read, pick-p2: `obs-pick-p9.d2 · [RETYPED] line 82: decision/agent-rows-never-logged-verbatim is no row of the pack — read as decision/agent-rows-never-verbatim, the pack's row 82`
- Re-spawns: none (every batch of both reads passed its check first time: task 7/7 ×2, pick 159/159 ×2, history 7/7 ×2).

**Every non-zero exit, refusal, `UNPARSED` / `INDETERMINATE` / `NOT DERIVED` line:**
- Bash guard refusal: a `cd` into the run dir (it moves the session cwd) — re-issued once as a subshell.
- Bash guard refusal: a pipeline tool's output piped into `head` — re-issued bare, the pipe dropped.
- Entry 4 first baseline: `red · exit 101` — `error: no library targets found in package viola`; the plan's `--lib` was mine,
  dropped (rev 2), re-run green 1572/1572.
- Baseline reds the plan predicts: entry 3 exit 4 (0 selected), entry 6 exit 1 (0 selected), entry 8 exit 0 with
  the `"passed":3` atom unmet (1 of 3). Entry 11 exits 1 by design (its expect).
- No `UNPARSED`, `INDETERMINATE` or `NOT DERIVED` line was printed by any tool in this run.

**Every place a letter was wrong or silent:**
- The directive's measured fact (`inputs#I1`) that `read_after` counts `gone` through the dry run over the
  rehearsal's scratch home only is false: `read_after` serves both after arms (`scripts/r4-up.sh:174`), the live arm
  calling it once at `:264`, after the grant refusal. F7 therefore needs no code.
- The phase letter's P3 rule («a correction that adds a file the pinned scope did not name runs the row read again
  whole») is silent on a test companion of a surface the scope already named: `tests/cli_up.rs` (F8 makes its
  `not-taken` assertion false) cost a second full row read (159 pickers); it was run as the letter says. The second
  union picked 634 rows where the first picked 854; every row the plan turns on stood in both.
- The directive's masters search by «never» and «only» was run as those words beside a console or `up` word (and the
  plain terms by a scratch script listing each term's distinct handles): the bare words hit thousands of rows. Reached
  rows: those in the amendment table; read as not reached: (architecture · decision/human-key-never-held-behind-resize)
  and (test-plan · decision/human-never-blocked) — a wrapped session's pty, not the console's own keys;
  (a11y-plan · decision/non-editing-sequences) — the passthrough's classifier; (security-plan ·
  decision/refusals-never-block-human) — a dropped key is no security refusal; (security-plan ·
  decision/cwd-only-in-snapshot), (security-plan · decision/spawn-cwd-snapshot-only), (security-plan ·
  decision/open-terminal-direct-spawn) — their text names no instance class; (design-system ·
  contract/fixed-refusal-pairs/boot-time-unread), (obs-plan · contract/process-exit-detail/exit-1-up),
  (architecture · contract/viola-up-exit-codes/0), (layout-templates · contract/cli-verbs/up), (design-system ·
  contract/fleet-console-keys/q), (design-system · contract/fleet-console-keys/ctrl-c), (obs-plan ·
  contract/diag-line-fields/console-key), (obs-plan · contract/diag-line-fields/console-frame) — hold as written.
- This run fired the P2 evolve checkpoint late, after P3's first reads had begun; recorded in its step record.

**Decisive leans the plan states (each an artifact's reading; the overseer may make any a «review»):**
- `q` inside a confirm, the answer prompt or the editing line below the floor is dropped as `unbound`, not a quit:
  F1 left `q` in a prompt unchanged ((design-system · contract/fleet-console-keys/q): «from the list»), F2 keeps the
  prompt, and Ctrl-C ends from every mode. The alternative — `q` quitting from any mode below the floor, since the one
  floor line shows no prompt — would amend the `q` row against F1.
- A dropped key logs the closed word `unbound`; no new word, no schema change.
- The boot-time refusal stays for both forms of `up`.
- F8's wider selection does not widen the recorded-cwd crossing onto up's terminal argv: the ratified rows name no
  instance class, and every gone instance is already revived at the same start by `viola revive <name>`. Security's
  history notes a precedent («a further crossing that up's selection widens would need its own word»); the plan reads
  F8 as his word on which instances `up` re-opens in a terminal at their recorded directory, the crossing's form
  unchanged.

**Forks of the operator's:** none beyond F2, F7 and F8 — `founder-forks.md` holds nothing and was not written.

## Concretization preview
No capability is claimed, so nothing is concretized.

## Beyond the plan
none

Apply? (yes / review / cancel)
