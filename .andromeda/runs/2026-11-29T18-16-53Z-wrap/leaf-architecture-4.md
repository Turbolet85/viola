@leaf_group group=architecture-4
@leaf_read leaf=.claude/rules/events.md lines=40
last: - 2026-10-16: A snapshot field that a reader expects once an
@leaf_edit n=1 leaf=.claude/rules/events.md line=16 class=stale
leaf-text: appended once after `launch` only when started under --origin, and again after a switch's `launch` line when the snapshot holds a window
source: ctr-t3m4inxx «The wrapper appends one `window` line with `source: wrapper` after the `launch` line, only when started under --origin or when a start's read found its window, and again after a switch's `launch` line»
replace-with: appended once after `launch` only when started under --origin or when a start's read found its window, and again after a switch's `launch` line when the snapshot holds a window
