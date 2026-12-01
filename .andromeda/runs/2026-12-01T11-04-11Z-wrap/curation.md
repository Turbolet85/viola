CLAUDE.md ecosystem: no new learnings this session.
  Tier 1 (CLAUDE.md USER:session-learnings):  none
  Tier 2 (.claude/rules/*):                   none
  Tier 3 (.claude/docs/session-learnings.md): none
  Filters: 4 dup (1 of them a recurrence → handoff) · 0 task-specific · 0 conflict · 0 deferred
  CLAUDE.md size: 136/200 · T1 5.0 KB, 0 over 600 B (health check 1: `check 1 · ✓ · CLAUDE.md 136/200 lines · T1 5.0 KB · 0 of 17 bullets over 600 B (+0.0 KB)`)

Decisions & corrections, each weighed:
- implement · the operator's word let the overseer run the plan's `git restore` after the classifier's verdict refusal (inputs#I12) — rejected Filter 1 (dup): CLAUDE.md Tier 1 2026-11-29 («a refusal WITH a verdict is not routed around …») states it, and it held: the builder routed around nothing.
- implement · the stamp-ahead hook refused an estimated journal stamp (10:36Z written at 10:33:56Z) — rejected Filter 1 (dup): CLAUDE.md Tier 1 «A timestamp written into any record … is read from `date -u`»; the stamp-ahead guard refused it at the cost of one re-issue, so the rule held (no recurrence).
- implement · revision 2's tier split (inputs#I9 arm B) — not a learning: a design decision, landed in architecture `decision/sync-hooks-wait-for-the-append` (tx 6312).
- implement · the `cli_open` window-line race folded as step 13 through the revision door — rejected Filter 1 (dup): CLAUDE.md Tier 1 2026-11-16 («a red met during a chunk before its operator pass folds into that chunk …») states it, and it held.
- implement (outcome files) · `tests/hook_agent_kind.rs` took its role-file baseline right after `boot`, which waits on the event line, while the boot hook's `channel-response` / `hook-decision` lines now land after the append — rejected Filter 1 (dup, Jaccard over the bar): testing.md Session Additions 2026-09-24 «Wait on the exact line a test asserts …, never on an earlier sibling — a line written just after the awaited one races the assertion»; the matched entry records a defect and the test reproduced it → handoff `recurrence-despite-learning`.
- after implement · no correction or ruling during the operator pass — nothing to weigh.
- after implement · the wrap directive (inputs#I13) and its closing of the departures — not a learning: this wrap's directions, executed here.
- wrap conversation · the operator's answer card confirm (inputs#I14) — not a learning: his ratification, recorded in the four masters' sidecar entries.
- wrap conversation · 4 check-2 duplicates and 2 fit `not_master` — not a learning: tool telemetry (evolve reconcile record).
- wrap conversation · guard refusals (a `cd` into the inputs folder and the run dir; a section read piped into `head`; a references `cd`) — not a learning: each cost one re-issue (evolve `guard-refused`).
