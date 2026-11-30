@leaf_group group=security-plan-1
@leaf_read leaf=.claude/docs/security-summary.md lines=77
last: **Full plan:** `.andromeda/security-plan.md`.
@leaf_edit n=1 leaf=.claude/docs/security-summary.md line=16 class=omission
leaf-text: no key byte reaching any log line;
source: dec-56wrzn6k «The console-action diagnostics line holds the verb word and exit code only, and a console-key line a closed key word and a key count only; no name, argument, typed text or child output reaches any line.»
replace-with: no key byte reaching any log line, its console-action diagnostics line holding only the verb word and exit code and a console-key line only a closed key word and a key count, no name, argument, typed text or child output reaching any line;
@leaf_edit n=2 leaf=.claude/docs/security-summary.md line=16 class=omission
leaf-text: answer's body a closed behaviour word on stdin)
source: dec-cnpxuzrh «The console's answer prompt reads only the board's pending dialog kind and id, never dialog, question or option text; on a pending question the answer key runs viola pause, then viola focus on its exit 0»
replace-with: answer's body a closed behaviour word on stdin), its answer prompt reading only the board's pending dialog kind and id, never dialog, question or option text
