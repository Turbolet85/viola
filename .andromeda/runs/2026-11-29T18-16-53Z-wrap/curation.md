# Curation — 2026-11-29-session-workspace-restored-by-up (wrap 2026-11-29T18-16-53Z)

CLAUDE.md ecosystem: no new learnings this session.
  Filters: 3 dup (a master row landed this wrap holds it) · 0 task-specific · 0 conflict · 0 deferred

## Decisions & corrections — every entry weighed
Implement's (report `## Decisions & corrections`):
- The bash guard refused a `cat` heredoc appended to a test source, re-issued once through the Edit tool — not a
  learning: the guard put the call on its path (host-linux.md 2026-09-28 already states the arm).
- Sweep hazard: a sweep keyed on `var_os("PATH")` misses every spawn that sets no `PATH` and inherits the runner's —
  rejected, Filter 1 dup: test-plan `decision/inherited-path-reads-census` (tx 5815) states it as its `why`, and the
  cascade carried the census into `.claude/rules/testing.md:20` and `verification-harness.md:42`.
- Sweep hazard: an in-process product start in a unit test inherits the runner's `PATH` — rejected, Filter 1 dup:
  test-plan `decision/unit-start-read-seam-in-code` (tx 5813), carried into `.claude/rules/testing.md:19`.
- A stand-in reply set carries one move fixture per workspace a case can be asked to move to — rejected, Filter 1 dup:
  test-plan `decision/stand-in-move-fixture-per-workspace` (tx 5813), carried into `.claude/rules/testing.md:37`.
- A test of a start's origin word reads the runner's inherited `VIOLA_NAME` — not a new learning: test-plan
  `decision/test-viola-drops-session-vars`'s `except` (tx 5813), carried into `.claude/rules/testing.md:41`.
The close's (`## After implement` *Decisions & corrections after implement*): none.
This window: the overseer's card confirm and the wrap directive's rulings are this chunk's own (their homes the
sidecar entries and the route card) — not a learning. An evolve record's wrong epoch label is the tool's telemetry —
never curated (curation-guide, Analysis scope).
