@leaf_group group=a11y-plan
@leaf_read leaf=.claude/docs/a11y-summary.md lines=58
last: **Full plan:** `.andromeda/a11y-plan.md`. Path-scoped rules:
@leaf_read leaf=.claude/rules/a11y.md lines=30
last: _This section is owned by `/wrap-session`. setup-project pre
@leaf_edit n=1 leaf=.claude/rules/a11y.md line=22 class=omission
leaf-text: `unverified-cli`, the STATUS words
source: dec-2ivfnsdr «Each board state is carried by its printed word (stale, DIALOG <kind>, expired, unverified-cli, idle, busy, gone, n/a), never by colour alone.»
replace-with: `unverified-cli`, `gone`, the STATUS words
