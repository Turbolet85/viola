@leaf_group group=security-plan-1
@leaf_read leaf=.claude/docs/security-summary.md lines=77
last: **Full plan:** `.andromeda/security-plan.md`.
@leaf_edit n=1 leaf=.claude/docs/security-summary.md line=34 class=omission
leaf-text: refusals go only to automation, hooks fail open.
source: dec-qqb3py4s «except: The fleet console shows a refused action's refusal to the human who typed it: the refusals shown are the verb's own lines, with no origin change.»
replace-with: refusals go only to automation, hooks fail open; the one exception: the fleet console shows a refused action's refusal to the human who typed it, as the verb's own lines, with no origin change.
