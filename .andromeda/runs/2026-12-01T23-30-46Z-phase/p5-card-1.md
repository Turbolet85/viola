# P5 review — 2026-12-01-claude-default-proved-unchanged · revision 1 (written 2026-12-01T23:36:03Z)

**Plan:** `.andromeda/cache/docs/2026-12-01-claude-default-proved-unchanged/plan.md` (rev 7), to open in an editor.
No plan stands in the chunk's folder; writing in that file changes no record until a `put`.
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-claude-default-proved-unchanged`
is a diff of the chunk's records.

## Why the revision
Implement run `2026-12-01T23-15-55Z-implement` stopped STUCK at entry 13. mise moved `latest` to 2.1.334 at
2026-12-01T22:58:35Z, so `contains 2.1.333` on PATH's `claude` read red (`evidence/round-232910Z.txt`). `--void 13`
was refused because the entry carries no `defer`. Entries 1–11 were green and no live start was spent (0 of 2 + 1).
Direction: inputs#I8 (this invocation). The operator's own word, relayed verbatim by the overseer, is inputs#I9
(byte-equal to implement's I7): keep 2.1.333 by its install path, with PATH's reading no stop.

## What changed (plan rev 6 → 7)
1. **Entry 13**: `expect = ['exit 0', 'contains 2.1.333']` → `expect = []`, a recorded reading. Its `run` is
   unchanged. Its note now cites inputs#I9 and inputs#I8 and names entry 12 as the stop. Under the round's stop rule,
   `recorded` with exit 0 continues, while an exit ≠ 0 still stops.
2. **One appended implementation note (Revision 1)**: steps 1–5 are done (entries 1–11 green, evidence named, no
   tracked file changed, no start spent), and implement re-enters at step 6, the round from entry 12. This is the one
   line beyond entry 13, and it is there because SKILL.md §Revision item 4 requires the plan to name what is done and
   where implement re-enters. Strike it at review if your «no other line moves» excludes it.
- Unchanged: entry 12 (the install path reads 2.1.333) stays the stop. So do every other entry, step, criterion and
  the cap (2 base + 1 spare).
- Scope rev 5: the PATH bullet was corrected `[premise-corrected]`. `readlink -f` of `latest` read `2.1.334` at
  23:31Z with the 2.1.333 install dir standing, and no binary was started.
- Research rev 3: `## Revision 1` appended. Research: lists synced to the revision's delta (+0 −0), rev 3; not
  re-derived since the take-up's rev 2.

## Goal · criteria · touchpoints (as approved)
- Goal: the default `claude` adapter behind the seam reads as before the seam (anchor `9cebcc926`). The four clauses
  are tests, ledger rows, the WS stamp on 2.1.333 (28 pass + 1 absent, counted 29/29) and one R3W drive.
- Touchpoints: none (no file is added or modified).
- Test Commands: 32 entries, 1–11 non-live (green at the stopped run), the round 12–26 (WS 21, R3W 24, spare 26),
  and the operator entries 27–32.

## Mechanical checks (all re-run on rev 7)
(0) fence parses, 32 entries, no env refusal · baseline listing: seen green 5 · new (key) 6 kept · leg 21 (13
exempt) · (20) `round: DRY-RUN · legs 3` · research lists parsed · (10) inputs 9 entries, unparsed 0 (I5–I7 uncited,
information) · planlint hits 0 · (13) `scope sync: PASS · delta +0 −0`. Validation-1: aligned.

## Capability
- matrix#v3-03: its claim stands unchanged. Its acceptance names 2.1.333 through the live starts, never PATH's
  reading, so no concretization changes and there is nothing to un-claim.

## Beyond the plan
- The operator hears, before the start, that WS's green is 28 pass and 1 absent (the browser-tools prompt the rig's
  seed suppresses), counted 29 of 29 — card point 1, the overseer's to put. (standing —
  .andromeda/runs/2026-12-01T22-12-27Z-phase/p5-card-2.md)
- v3-03's requirement line is re-worded at the next route's Phase A (inputs#I3 Q2); until then the admission stands in
  v3-03's claim note. (standing — .andromeda/runs/2026-12-01T22-12-27Z-phase/p5-card-2.md)
- `rig_rehearsal_ws_keeps_the_wake_stamp_at_26_rows` asserts `29/29` under a name that still says 26
  (`crates/viola-e2e/tests/rig_rehearsal.rs:1367`): carried by the report to the wrap's route adaptation. (standing —
  .andromeda/runs/2026-12-01T22-12-27Z-phase/p5-card-2.md)
- This revision adds none.

Apply? (yes / review / cancel)
