@leaf_group group=obs-plan
@leaf_read leaf=.claude/docs/obs-summary.md lines=76
last: **Full plan:** `.andromeda/obs-plan.md`. Path-scoped rules:
@leaf_edit n=1 leaf=.claude/docs/obs-summary.md line=18 class=omission
leaf-text: `instance` (absent on `console` lines)
source: ctr-4v2awugm «The instance's name, or absent when none resolved.»
replace-with: `instance` (absent whenever no instance resolved, as on `console` lines and an unnamed `mcp` server's)
