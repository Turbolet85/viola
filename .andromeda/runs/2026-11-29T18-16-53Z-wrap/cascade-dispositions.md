# Cascade dispositions — 2026-11-29-session-workspace-restored-by-up (wrap 2026-11-29T18-16-53Z)

## Sweep (step 2)
Skipped: every `rows-land` dry run printed `patterns: none: {n} set(s) and retire(s) changed prose alone — no file`
(architecture 3 · design-system 3 · layout-templates 3 · test-plan 3 · obs-plan 2) or `patterns: none — the call sets
and retires no row` (security-plan · ops-main-test-plan); no file of the pass holds a pattern, and main wrote no
`cascade-patterns.toml`. Step 3's leaves read each changed row's delta. The claim's old wording («only when started
under --origin», «for a start under --origin», «under --origin, run.window») was swept at P1 (`window-line`, standing
8): its five STALE master rows are each amended in tx 5809 · 5813 · 5814; `contract/run-start-spans/span-chain` holds
(its «under --origin» clause stays true) beside the new `contract/run-start-spans/start-read-window`.
Binds: test-plan §3 ↔ obs-plan §3 and the log-schema binds — no harness command, required field or a11y violation
field changed: no change.

## Leaves
Set: `cascade.py leaves` pass mode, 16 groups · 25 leaves · unmapped 2 (`.claude/rules/host-linux.md` (host) — no
source states it; `.claude/rules/testing-src.md` — no changed source holds its scope: no change).
Batch `leaf` 16 of 16 pass. Apply: `total · blocks 27 · applied 25 · held 2`.
- architecture-1 · pass · 2 findings · applied 2 (conventions.md:40, services/viola-core.md:20)
- architecture-2 · pass · 0 findings
- architecture-3 · pass · 3 findings · applied 3 (services/viola.md:20, :21 ×2)
- architecture-4 · pass · 1 finding · applied 1 (rules/events.md:16)
- architecture+design-system+layout-templates · pass · 0 findings
- architecture+security-plan+design-system+layout-templates+test-plan+obs-plan (gotchas.md, CLAUDE.md) · pass · 0 findings
- architecture+security-plan · pass · 0 findings
- architecture+test-plan+obs-plan · pass · 1 finding · applied 1 (commands.md:22)
- design-system+layout-templates · pass · 2 findings · applied 2 (design-summary.md:50 ×2)
- obs-plan · pass · 2 findings · applied 2 (obs-summary.md:59, :72)
- security-plan-1 · pass · 2 findings · applied 2 (security-summary.md:29, :65)
- security-plan-2 · pass · 2 findings · applied 2 (rules/security.md:16 ×2)
- security-plan+obs-plan · pass · 0 findings
- test-plan-1 · pass · 7 findings · applied 6 · declined 1 — `rules/testing.md:35#1` (omission): its replace-with
  reads «The one shared directory: the stand-in compositor is …», a garbled sentence on the chaos-feed line; the
  shared stand-in dir is a test-support detail a reader of that line does not act against — the master row holds it.
- test-plan-2 · pass · 3 findings · applied 2 · declined 1 — `rules/verification-harness.md:38#1` (stale): the line
  names the harness session's own test-scoped bin dir; the replace-with puts the root tests' shared stand-in dir in
  its place, a different directory — the line stays true as it stands.
- test-plan+obs-plan · pass · 2 findings · applied 2 (rules/observability.md:41 ×2)
By hand: none.
