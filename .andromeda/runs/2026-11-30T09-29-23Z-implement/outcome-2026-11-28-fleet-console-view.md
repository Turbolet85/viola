# Outcome — 2026-11-28-fleet-console-view (GATED MODE, the view half, v2-14)

**Run:** 2026-11-30T09-29-23Z-implement · stamp read 2026-11-30T09:35:49Z (the first write carried an estimated stamp, ahead of the clock; corrected)

**Outcome: green.** Smoke skipped — no boot-path change (gated mode, no code written). Next → the OPERATOR PASS
(entries 18 `bash scripts/agent-run.sh pre-push`, 19 the seeded `gate.py hygiene`, 20 the push, 21 the `ci.py
conclusion` read; the push and the CI read fired WITHOUT `--run-dir`, so no tracked trail is written after the pre-CI
commit), then the gated wrap.

## The gated criterion
- **Cleared by:** inputs#I9 (`relay-console-reading-1129.md`, the operator's live re-reading of `viola console`,
  2026-11-29T08:54:25Z → 09:21:05Z, on the product release build of `0899ca0d`), recorded in
  `evidence/console-reading.md`: tiled and whole (`console-frame cols 137 rows 33 fits true shown 5 hidden 0`), the
  forest with a child indented under its parent, two `gone` rows, `LAST`, the unwrapped block, the key line; kept
  current (313 agents reads, 20 frame lines each on a change); the floor at 66 columns; `q` exit 0; no key lag. His
  word at each point: «все ок».
- **matrix:** v2-14 → `implemented`, its ref the reading and the standing view cases, with `cleared-v2-14.md`
  (`matrix.py implement`: `status planned → implemented` · `cleared: notes +1540 chars`).
- **Not covered by the reading:** more than one child, a wide row's cut, the `... <n> more` line, a stale row, a
  failed agents read live — proven only by the unit cases and the controls over built boards.
- **His remark** that a gone child is drawn after every wrapped row, unindented, not under its parent: owed to a later
  entry on his word (the relay); not a red of the clause, nothing built.

## Files changed
none (gated mode). `gate.py scope`: `scope: clean — changed 0 · listed 0 · recorded 0 (companion 0 · mechanical 0 ·
in-intent 0 · widening 0) · absorbed 0 · excluded 13`.

Symbols / APIs: none. Schema / config: none.

## What the gated re-base found
- No entry holds the take-up sha `be4a06e2`; no entry asserts a count; plan edits none (rev 6 stands).
- The view's code moved since the reading's build `0899ca0d` only by `1559068f5`
  (`2026-11-29-up-after-a-graceful-shutdown`): `board::GoneInstance.ended` → `exited` (now the wrapper's
  `child-exited`, not a `session-end`), read by `viola up`'s unnamed selection alone; the view reads no such field
  (its two hits are test fixtures, `src/console/mod.rs:1343`, `src/human/fleet.rs:418`), and which instances are
  gone is unchanged (`relive(…).is_none()`). Record: `evidence/rebase-gated.md`.

## Deviations, with their justifications
1. **A plan-named case stands renamed:** `view_lines_that_fit_are_drawn_whole` (plan step 10) is
   `view_lines_that_fit_are_drawn_whole_behind_the_gutter` since `2026-11-28-console-actions` (`fa675a8a8`); the
   block's filter `tests::view_` selects it, so no entry moved; the ref names the standing name.
2. **The push and the CI read will fire without `--run-dir`** (the overseer's directive, inputs#I8, and the
   lesson of the last gated pass, where the tool's open-record write dirtied the committed trail).

## Gates
`entries 21 · green 13 · red 0 · recorded 1 · timeout 0 · not-run 7` on the first firing, no deferral: fmt · clippy ·
viola-state 336 (5 new-case runs) · root bins · the view's 41 unit cases · `tui_console` whole · its 3 state-read cases
· `cli_list | cross_list_rows` · the schema arm `cols,rows,fits,shown,hidden` · host read recorded (`QUIET - 0 s
stalled on IO`) · `run --unit`, `--integration`, `--e2e` green; 15–21 operator entries.

## Surfaced / stuck
none.

## Process hygiene
| process | started by | final state |
|---|---|---|
| the gate entries' test processes | the gate entries | terminated — no `survivors` on any line |
| `gate.py census` (comm viola · viola-fake-agent · claude · viola-harness · args `projects/viola/target`) | — | `census: 4 running`, none this run's: the two overseer `claude` sessions, the host plugin's `viola mcp` (pinned copy), the product's `viola wait viola-builder` (the overseer's) |

No claude, no window, no `viola console` and no timer started by this run.

## Decisions & corrections
- The overseer's direction (inputs#I8): the view half only; the push leaving no tracked trail dirty; no claude,
  window, console or timer.
- A plan's named case can be renamed by a later chunk built while the record stood gated: read each named case in the
  tree before writing it into a ref (recurrence of the 2026-11-30 gated run's learning, caught before the write).
- Recurrence of the standing `date -u` learning: this file's first stamp (09:36Z, ahead of the clock) and
  `evidence/console-reading.md`'s (09:31Z) were estimated; both corrected from a `date -u` read at 09:35:49Z.
