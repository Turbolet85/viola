CLAUDE.md ecosystem curated:
  Tier 1 (CLAUDE.md USER:session-learnings):  none
  Tier 2 (.claude/rules/*):                   none
  Tier 3 (.claude/docs/session-learnings.md): + "In a pure move a plan signature that would change behaviour is widened, never narrowed" (confidence 0.8)
  Proof: report deviations 1–2 (`local_command` → `Option<Option<PostCondition>>`, `dialog_tool` → `DialogTool {name, kind}`) and Spec claims disproved (the plan's step-2 signatures); scores: verified by measurement +0.4 (a plan claim falsified, the shipped design changed), specific technical detail +0.2, no other home +0.2 (not amended into a master, not on the route, no rule minted).
  Filters: 1 dup · 2 task-specific · 0 conflict · 0 deferred
  No-other-home: "In a pure move a plan signature that would change behaviour is widened, never narrowed"
  CLAUDE.md size: 136/200 · T1 5.0 KB, 0 over 600 B

Dispositions of the report's Decisions & corrections:
- implement · the operator's directive for the run (operator away, no live arm, no timer, OF-4-only red recorded, push without --run-dir): not a learning — a run's directive, task-specific (Filter 2).
- implement · plan signatures widened, never narrowed (deviations 1–3): applied, Tier 3 (above).
- implement · a remove-the-guard control over a fixed-size array moves its length with the line (deviation 6): rejected — Filter 1, its home is now test-plan `decision/control-edit-still-compiles`, landed this wrap (tx 6149).
- implement · guard refusals (cd twice, a cat/tee heredoc once), each re-issued once: not a learning — guard-refused, the guard put each call back on its path; host-linux.md already carries both forms.
- After implement · the pass: «Corrections or rulings during the pass: none» — nothing to weigh.
- After implement · the wrap directive inputs#I5: not a learning — a wrap's directive, task-specific (Filter 2).
- this window · bash-guard refused a pipeline tool piped into tail and a cd into the run dir, each re-issued once: not a learning — guard-refused.
