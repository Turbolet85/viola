@leaf_group group=obs-plan
@leaf_read leaf=.claude/docs/obs-summary.md lines=76
last: **Full plan:** `.andromeda/obs-plan.md`. Path-scoped rules: `.
@leaf_edit n=1 leaf=.claude/docs/obs-summary.md line=59 class=omission
leaf-text: it is log-only audit data, waking no wait and opening no span.
source: dec-j7ydqb2u «The child-exited line the wrapper appends once after the claude child's own clean exit read on its process handle is log-only product audit data: it opens no span, writes no process-log line and prints nothing.»
replace-with: it is log-only audit data, waking no wait and opening no span; NEVER open a span, write a process-log line or print anything for the child-exited line the wrapper appends once after the claude child's own clean exit read on its process handle — it is log-only product audit data.
