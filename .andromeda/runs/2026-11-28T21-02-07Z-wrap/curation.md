# Curation — wrap 2026-11-28T21-02-07Z-wrap · chunk 2026-11-28-the-fleet-on-the-founder-s-host

```
CLAUDE.md ecosystem curated:
  Tier 1 (CLAUDE.md USER:session-learnings):  none
  Tier 2 (.claude/rules/*):                   none
  Tier 3 (.claude/docs/session-learnings.md): + "A fail side on a heartbeat-liveness board must remove a restored instance, never count not-live items"
  Filters: 0 dup · 1 task-specific · 0 conflict (→ handoff) · 0 deferred (→ handoff)
  No-other-home: "a fail side on a heartbeat-liveness board removes a restored instance and reads the home's names against the board's live names, never a count of not-live items"
  CLAUDE.md size: 136/200 · T1 4.8 KB, 0 over 600 B
```

## Applied
- **Tier 3** — the fail side on a heartbeat-liveness board (docs/session-learnings.md, tx 5555). Score: verified by
  measurement +0.4 (it falsified the plan's fail-side prose and plan step 6's `gone`) · specific technical detail +0.2
  = 0.6, plus no-other-home +0.2 (the route's CARRY carries R4b's own `gone` defect, not the general fail-side rule; no
  master row took it — test-plan decision/fail-side-control-removes-restored-instance was rejected at check 6 and
  routed here) = 0.8. Tier: no rule file's `paths:` covers `scripts/` (testing.md scopes `tests/**`,
  verification-harness.md `scripts/agent-run.*`), so the Tier 2 fallback demotes it to Tier 3.
  Proof: `.andromeda/cache/chunks/2026-11-28-the-fleet-on-the-founder-s-host/evidence/must-pass.md`, the rehearsal's
  fail side items 1-3 (`live=3 … gone=0` green; `live=2 … gone=0` green; `live=2 placed=1/1 order=unread` red).

## Decisions & corrections, each entry's disposition
- implement · «A plan control that conflicts with the run's directive was fired in the directive's bounds» — rejected,
  Filter 2/4: task-specific to this run's directive (one-off, 0.2 − 0.3); the scratch-clone form already stands in
  testing.md 2026-09-25 «Extended 2026-10-20».
- implement · «Sweep hazard (fail-side design)» — applied, Tier 3 (above).
- implement · «Guard refusal» (one `cd` refused, re-issued with absolute paths) — not a new learning: host-linux.md
  §Paths & the working directory already states it (duplicate); each refusal in this wrap too (two `cd` refusals) cost
  its one re-issue, so the guard held the rule — no recurrence.
- after implement · «The operator's own U-B2 answers release held step 8 …» — not a learning: a route fact, carried by
  P5's CARRY on the next entry.
- after implement · «The overseer's wrap directive …» — not a learning: the run's own direction.
- after implement · «None given during the operator pass» — nothing to weigh.
