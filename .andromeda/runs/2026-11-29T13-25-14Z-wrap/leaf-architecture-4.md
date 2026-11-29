@leaf_group group=architecture-4
@leaf_read leaf=.claude/rules/events.md lines=40
last: - 2026-10-16: A snapshot field that a reader expects once an
@leaf_read leaf=.claude/rules/frontend.md lines=29
last: _This section is owned by `/wrap-session`. setup-project pre
@leaf_edit n=1 leaf=.claude/rules/events.md line=16 class=omission
leaf-text: `lineage` `{parent, role}` (each a string or `null`, `source: wrapper`)
source: ctr-5jy4vtue «The wrapper appends one `child-exited` with `source: wrapper` after the child's process exit, only when the child exited with code 0 on its own process handle; a nonzero exit, a signal, the wrapper's kill»
replace-with: `child-exited` `{}` (`source: wrapper`, appended once after the child's process exit only when it exited with code 0 on its own process handle; a nonzero exit, a signal, the wrapper's kill, a worker panic or a terminated wrapper append none, for run, revive and adopt starts alike), `lineage` `{parent, role}` (each a string or `null`, `source: wrapper`)
@leaf_edit n=2 leaf=.claude/rules/events.md line=17 class=omission
leaf-text: `wheel`, `lineage`, `launch`, `window`, a harness-origin
source: dec-yyuuzpxg «Event kinds the wrapper appends (`wheel`, `lineage`, `launch`, `window`, `send-issued`, `send-confirmed`, `send-refused`, `link`, `unlink`, `child-exited`) are log-only and never wake `wait`.»
replace-with: `wheel`, `lineage`, `launch`, `window`, `child-exited`, a harness-origin
