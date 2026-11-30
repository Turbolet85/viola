# Cascade dispositions — 2026-11-28-fleet-console-view, the gated wrap

## Step 1 — operations
One TX: `rec.py rows-land --doc test-plan --file ops-test-plan.md` → `landed tx 5893 · 1 operation(s) · 1 entry`
(decision/console-view-proven-live, provisional). `ops-main-test-plan.md` lands 0 (its one add rejected by fit,
`not_master` type 5); not fired.

## Step 2 — sweep and binds
- Sweep: skipped. The landing's dry run printed `patterns: none — the call sets and retires no row` (one add, no set
  or retire): no pattern file, no main patterns (the add retires no wording and moves no claim), so no file holds a
  pattern; step 3's leaves read the changed row's delta (`leaf-delta-test-plan.diff`).
- Binds: test-plan §3 ↔ obs-plan §3 / §6 and a11y schema ↔ log schema — not touched (a decision row of §6 E2E Test
  Strategy; no harness command, log field or violation field moved).
- Verbatim cross-master citations: none owed — the row is new; no master states its old wording.

## Leaves
Pass mode (`cascade.py leaves`: `total · pass · 4 group(s) · 7 leaves · 191602 B · unmapped 2`; epoch 6 open, gated 2).
- test-plan-1 (`.claude/docs/commands.md`, `.claude/docs/gotchas.md`) · pass · findings 0 · applied 0 · by hand 0 · declined 0.
- test-plan-2 (`.claude/docs/tests-summary.md`) · pass · findings 1 · applied 1 (`tests-summary.md:51#1`, omission:
  the view's live tier v2-14 stated beside the actions' v2-15, from decision/console-view-proven-live) · by hand 0 ·
  declined 0.
- test-plan-3 (`.claude/rules/observability.md`, `.claude/rules/testing.md`) · pass · findings 0.
- test-plan-4 (`.claude/rules/verification-harness.md`, `CLAUDE.md`) · pass · findings 0.
- unmapped `.claude/rules/host-linux.md` (host) — the host leaf: no source states it; no comparer's, no step-3 edit.
- unmapped `.claude/rules/testing-src.md` — its provenance names no amended master; the one changed source
  (test-plan, one provisional decision row of §6) states nothing that leaf derives from (its scope is `src/` test
  placement); not compared, no change.
Totals copied from the apply: `total · blocks 1 · applied 1`.
