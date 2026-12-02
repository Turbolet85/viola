---
paths:
  - ".github/**"
---

# CI and Operator-Pass Rules

Path-scoped rules for the workflows directory and for the operator pass that takes a chunk's tree to CI. This file points to its masters and restates none of them: a workflow rule that is not here is read there.

**Authoritative sources (bound):**
- `.andromeda/security-plan.md` §Dependency Security, read whole by `rec.py render --section "Dependency Security"` — every action pinned by full commit SHA with a version comment, the permissions, the audits and what no workflow may do
- `.andromeda/obs-plan.md` §9 CI Integration (`rec.py render --section "CI Integration"`) — fail-closed gates (G2, G4, secret scan run after failure); upload artifacts only on secret-scan pass (except perf scan failure output), kept true in `ci.yml`
- `.andromeda/test-plan.md` §9 CI Integration — the jobs, the gates and the uploads

A workflow edit keeps all three true. A change to a pin, a permission, a step's order or a job's gate is an amendment of its master, made at the wrap, never an edit of the workflow alone.

## The operator pass
The pass runs after implement's report and before the wrap, in this order. The operator fires it, or the implementer does on the operator's word given for that chunk.
1. **The native gate:** `bash scripts/agent-run.sh pre-push` on the uncommitted tree (`.andromeda/harness/rules/verification-harness.md`, Shims). A red stops the pass.
2. **Hygiene:** the plan's seeded `gate.py hygiene` entry reads `hygiene: clean`, and is read again right before the commit.
3. **The pre-CI commit:** the whole tree under the subject `chore(<marker>): operator pre-CI commit`, the prefix the gate tool finds the chunk's base by.
4. **The push:** the plan's guarded entry, `git diff --quiet && git diff --cached --quiet && git push origin HEAD`. Never a force push.
5. **The CI read:** `ci.py conclusion --sha HEAD --wait 1800` reads `verdict: green`; the run's `run_attempt` is read from the run itself, and the report names the run id.
6. **Fix commits on top:** a red is fixed by a new commit on the pre-CI commit, never an amend, and the pass repeats from step 1 for it.

Each entry's command, exit and atoms are recorded in the chunk's `evidence/operator-pass.md`. CI's run on the pushed sha is the verdict of record (`.andromeda/harness/docs/workflow.md`, Before the push).

## Session Additions
- 2026-11-20: A WATCH's green run read from CI counts only on the watched test's own PASS line in that job's log (`gh run view <run> --log`), never on the job's success alone: a job can pass a run that never selected the test.
