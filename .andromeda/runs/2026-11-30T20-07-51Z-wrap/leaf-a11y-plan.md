@leaf_group group=a11y-plan
@leaf_read leaf=.claude/docs/a11y-summary.md lines=58
last: **Full plan:** `.andromeda/a11y-plan.md`. Path-scoped rules:
@leaf_read leaf=.claude/rules/a11y.md lines=30
last: _This section is owned by `/wrap-session`. setup-project pre
@leaf_edit n=1 leaf=.claude/docs/a11y-summary.md line=53 class=omission
leaf-text: a failed, oversize, malformed or timed-out read fails open
source: dec-2rugwdjd «in the fleet console it hands an empty list, so STATUS reads unknown.»
replace-with: a failed, oversize, malformed or timed-out read fails open (in the fleet console it hands an empty list, so STATUS reads unknown)
