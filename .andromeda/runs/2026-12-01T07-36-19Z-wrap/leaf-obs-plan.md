@leaf_group group=obs-plan
@leaf_read leaf=.claude/docs/obs-summary.md lines=76
last: **Full plan:** `.andromeda/obs-plan.md`. Path-scoped rules: 
@leaf_read leaf=.claude/rules/observability.md lines=47
last: - 2026-11-28: A new `ObsEvent` moves three lists, not two: bo
@leaf_edit n=1 leaf=.claude/rules/observability.md line=38 class=omission
leaf-text: does no obs init and writes no line (a bounded panic-line exemption, obs-plan §10).
source: dec-45yhdt4p «Every hook process in a trusted wrapped session writes its hook-invoked and hook-decision lines, bar a PreToolUse for a tool outside the dialog matcher; a hook outside such a session, on a --capture»
replace-with: does no obs init and writes no line (a bounded panic-line exemption, obs-plan §10); a hook given an agent word outside the closed set writes neither `hook-invoked` nor `hook-decision`.
@leaf_edit n=2 leaf=.claude/docs/obs-summary.md line=69 class=omission
leaf-text: initialises no observability and writes no lines;
source: dec-45yhdt4p «Every hook process in a trusted wrapped session writes its hook-invoked and hook-decision lines, bar a PreToolUse for a tool outside the dialog matcher; a hook outside such a session, on a --capture»
replace-with: initialises no observability and writes no lines, and a hook given an agent word outside the closed set writes neither `hook-invoked` nor `hook-decision`;
@leaf_edit n=3 leaf=.claude/rules/observability.md line=41 class=omission
leaf-text: each wakes no wait and opens no span, writes no process-log line and no terminal byte of its own.
source: dec-3umgztdt «The launch line written at every run, revive and adopt start and at every switch is log-only product audit data: it wakes no wait and opens no span, writes no process-log line and no terminal byte of its»
replace-with: each wakes no wait and opens no span, writes no process-log line and no terminal byte of its own; the agent kind the launch line carries reaches no process-log line, span or detail code.
