# P5 review card 1 — 2026-11-29-session-workspace-restored-by-up (2026-11-29T17:25:08Z)

**Plan to open in an editor:** `.andromeda/cache/docs/2026-11-29-session-workspace-restored-by-up/plan.md` (463 lines,
rev 3, rendered from the store). No plan stands in the chunk's folder, and writing in that file changes no record
until a `put`. `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-11-29-session-workspace-restored-by-up`
is a diff of the chunk's records.

## Goal
Every session records the workspace its window was on when its wrapper started, however it was started. A plain
`viola run` in a host-launcher terminal, a hand `viola revive` and `viola adopt` make ONE read-only `clients` read,
finding their terminal by at most 8 ancestor pids. `viola up` then returns each one there, a hand-started root
included. This follows his answers F1–F3 and the overseer's T1–T5 (inputs#I3).

## Top acceptance criteria
- A plain run, a hand revive and adopt record an `unplaced` window with the workspace read and one `window` line. A
  start that read nothing writes no line and keeps the record of a REAL recovered snapshot (T1, T2).
- The read asks `clients` alone (no move, focus or dispatch) and never takes a window outside the wrapper's own
  ancestry (controls `walk`, `one-read`).
- `viola up` returns a hand-started root to its start workspace: `hand  live  placed`, one move to 2.
- The R4b rehearsal counts every live instance in `placed`. Its fail side is the tree's own entry, fired after the
  script edit and before the product code (predicted `placed=2/3`, red); after the mend it reads `placed=3/3`.
- No test start reaches the host's compositor. This host holds `/usr/bin/hyprctl`, and `path_with`, `session_path` and
  the rig rehearsal inherit the host PATH, so a stand-in `hyprctl` is planted first on each, with a census and its
  `stand-in` control. This lean rests on the directive (inputs#I1 item 5).

## Touchpoints (11 files to modify, no new file)
`src/run/window.rs` · `src/cmd/run.rs` · `src/cmd/run/test_cases.rs` · `tests/cli_up.rs` · `tests/support/home.rs` ·
`crates/viola-e2e/src/harness/boot.rs` · `crates/viola-e2e/src/rig/isolate.rs` · `crates/viola-e2e/src/rig/mod.rs` ·
`crates/viola-e2e/tests/rig_rehearsal.rs` · `tests/contract_hyprland_seam.rs` · `scripts/r4-up.sh`

## Test commands
18 entries in this order:
- lint: fmt, clippy, `bash -n` of the script
- unit and integration: the window and start unit filter, the root bins whole, then `cli_up` with
  `contract_hyprland_seam`, `cli_open`, `cli_revive` and `cli_adopt`
- the build, then both R4 rehearsals over the fakes
- the credential census and the report-only host read
- the harness layers `run --unit`, `--integration` and `--e2e`
- the operator pass: `pre-push`, hygiene, the clean-tree push, and `ci.py conclusion --sha HEAD --wait 1800`

No round, no live leg, no real `claude`, no real compositor, no mutation run. There are five remove-the-guard controls
(`walk`, `one-read`, `keep`, `no-line`, `stand-in`), each implement's one-shot `gate.py control`.

## Concretization preview
No capability is claimed (inputs#I3 «What to do»). v2-12 and v2-28 stay claimed and gated by
`2026-11-28-the-fleet-on-the-founder-s-host`. Its frozen block keeps its words, and its premise is now cleared only by
R4b green after this chunk, the product re-pinned on his word, and his NEXT reboot. Coverage before and after:
`verified 29/37 · deferred 2 · planned 6 · implemented 0 · unclaimed 2`.

## The block the directive asks for (inputs#I1 item 7), verbatim where a tool printed it

**The union's lines and the `rows-union` line:**
```
architecture: rows 1054 · packs 11 · picked 212 (131 by every draw) · standing 25 · 60679 B
security-plan: rows 678 · packs 7 · picked 120 (79 by every draw) · standing 16 · 38112 B
design-system: rows 382 · packs 4 · picked 85 (58 by every draw) · standing 23 · 23490 B
layout-templates: rows 248 · packs 3 · picked 36 (24 by every draw) · standing 2 · 9099 B
test-plan: rows 1395 · packs 14 · picked 272 (138 by every draw) · standing 73 · 72686 B
obs-plan: rows 1066 · packs 11 · picked 222 (116 by every draw) · standing 46 · 58283 B
a11y-plan: rows 248 · packs 3 · picked 46 (22 by every draw) · standing 19 · 15222 B
rows-union: 7 master(s) · picked 993 of 5071 · rule any
```
The sum is 277 571 B, past 250 000, so the rows files were read by search and never whole. Every handle the plan
cites was checked present by `grep -o -E '^(decision|contract)/…'` over `*-rows.md`.

**planlint's own lines, whole (the last run, rev 3):**
```
planlint v1.25 · a61c2794
fence: 18 entries · plan: doc:2026-11-29-session-workspace-restored-by-up/plan · research: doc:2026-11-29-session-works…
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
check 4 (19) · absence probes against the test names their own plan adds: 0 · probes read 1
check 4 (17) · entries reading a path the wrap writes: 0 of 13 asserting — listed, P5's read
check 4 (17) · a path the wrap writes, read from inside a program an entry runs (a suite, the ledger's tool): not read
check 2 · ledger-note entries (matrix#): 0
check 2 · entries naming no master and no matrix#: 0
check 5 · placeholders outside code: 0
check 12 (c) · step references the plan's steps lack: 0 of 11
check 12 (d) · «unchanged» claims on a name another part of the plan names: 3 of 7 — listed, P5's read
  line 64 · «unchanged» · src/cmd/run.rs (step 4) · start (Implementation Steps) · None (step 1) · --origin (step 5)
      start_window (step 1)
  line 68 · «unchanged» · Some (step 1) · start_state (step 4) · window (step 1)
  line 434 · «unchanged» · start (Implementation Steps) · src/cmd/run.rs (step 2) · --origin (step 2) · open (step 1)
      up (step 2)
  a claim on a name no other step, Files to modify or Test Commands names is not listed — P5's read
check 4 (4) · criterion evidence paths the plan names nowhere else: 0 of 0
hits: 0 — resolved by its check (validation.md 2 · 5 · 9 · 4 (4), (5), (13)–(16), (18)–(19) · 12 (c)); 0 is not a pass
```
The three «unchanged» claims were read and each holds. The `--origin` step and `start_state` are not edited, and
`start_record` is the new site. The first planlint run (rev 1) printed `check 2 · entries naming no master and no
matrix#: 1 → HIT` on `- security — a third ancestor-walk row …`; it was fixed to `security-plan` (rev 2) and reads 0.

**Expected wrap amendments and whose word each lands on.** The words cited are: his own answer to F2 (inputs#I3,
`rul-bznresq5`, so the wrap halts once, as the answer card naming that dialog), his own answers to F1 and F3, and the
overseer's technical answers T1–T5 (a delegate's, `delegate viola-overseer`).

| Master · row | Direction | Whose word |
|---|---|---|
| security-plan · decision/window-step-moves-own-terminal-window | add the read-only start read (one `clients` read, nearest of ≤ 8 ancestors, nothing moved) | his own (F2) |
| security-plan · a new start ancestor-walk row beside decision/open-ancestor-walk-in-memory | the start's walk, ≤ 8 pids, in memory only | his own (F2) |
| architecture · contract/wrapper-event-appends/window | «only under --origin» → «under --origin, or when a start's read found its window» | his own (F2); the line-only-on-a-read rule `delegate viola-overseer` (T1) |
| architecture · contract/instance-snapshot/window | a nothing-read start keeps a real recovered record | `delegate viola-overseer` (T2) |
| obs-plan · contract/run-start-events/window-line, contract/run-start-spans/span-chain, decision/window-line-untraced, contract/run-span-attributes/run-window | `run.window` on every start, outcome also `nothing-read` | his own (F2); the span word `delegate viola-overseer` (T1/T3) |
| test-plan · contract/run-start-events/order | a window line for a start under --origin, or one that read its window | his own (F2), `delegate viola-overseer` (T1) |
| design-system · contract/placement-word/unplaced | «no workspace was asked, or the start read its window and moved none» | his own (F1, F2) |
| test-plan · a new row for the test-PATH stand-in and its census | no test start reaches the host's compositor | the directive (inputs#I1 item 5), a delegate's direction: the wrap's full escalation if a detector reads it as a widening |

Read and holding (no amendment): a11y · decision/window-wait-bound; security-plan · decision/run-window-flags-checked,
decision/hyprctl-read-deadline, decision/hyprland-reply-text-dropped; layout-templates · contract/viola-revive/no-window;
test-plan · decision/window-placement-proven-live.

**Every re-spawn:**
- `tests-pick-p13.d3`: `[ABSENT]`, re-spawned once as `pick-p2-r1`, which passed.
- `tests-history`: `[CITES]` (`UNRESOLVED: 2026-11-26-home-and-code-bearing-file-integrity` at history:91, :94 and
  :142), re-spawned once as `history-r1`, which passed. The twin is `.raw-tests-history.md`.

**Every non-zero exit, refusal, `UNPARSED` / `INDETERMINATE` / `NOT DERIVED`:**
- Four Bash-guard refusals, each re-issued once in the form the guard passes:
  - three of a `cd` into the run dir or the skill references (`Blocked: cd (…) moves the session cwd`)
  - one of a pipe into a filter (`Blocked: a pipeline tool's output piped into a filter`)
- Baseline entry 8: `red · contains 'r4: green phase=after live=3 placed=3/3 order=parents-first' ✗ · exit 0`. This
  is the red the plan predicts: the count of the hand-started root this chunk builds.
- Entry 10: `exit 1`, its green, `last line 0`.
- No `UNPARSED`, `INDETERMINATE` or `NOT DERIVED` was printed in this run. `scope lists: parsed 11 items`, and
  `inputs: 3 entries — unchanged 3 …`.

**Every place a letter was wrong or silent:**
- Research at P3 missed the test-PATH hazard. Test starts inherit the host PATH with `/usr/bin/hyprctl`, which P4 found,
  and the plan's Part C was added at synthesis (evolve `input.research-thin`).
- The harness rule file was not read in full at P3, as the letter asks; it was read at P4 before any entry was written,
  and the slot is filled.
- The directive (item 5) asks the rehearsal's FAIL side to be measured before it is written into the plan. A phase
  writes no code, so the red with the edited script cannot be fired here. The plan writes the PREDICTED red (from the
  measured lines of P3, research M4) and orders the real firing as implement's step 11, before Part A. The P3 reading
  of the untouched tree (`placed=2/2` with `live=3`) is the measured half.
- The rehearsal's printed build hash moved between P3 (`360a6839394d3d8a`) and the P5 baseline (`713cf267839ec61b`).
  This is the harness rule 2026-10-20 shape (the `target/debug/viola` hard link re-pointed by the entries' nextest
  builds), read and not a defect. Both readings are on the same source tree.
- The letter is silent on how to bound a test-side stand-in for a product read that every start now makes. The plan
  leans on the directive and the fake's existing `absent` mode, with no new seam.

**Snapshots cited:** inputs#I1 (directive), inputs#I2 (route relay), inputs#I3 (his answers and T1–T5). All three read
`unchanged` by `inputs.py verify`.

## Beyond the plan
- none

Apply? (yes / review / cancel)
