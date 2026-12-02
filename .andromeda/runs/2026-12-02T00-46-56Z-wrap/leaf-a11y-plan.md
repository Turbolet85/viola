@leaf_group group=a11y-plan
@leaf_read leaf=.claude/docs/a11y-summary.md lines=58
last: **Full plan:** `.andromeda/a11y-plan.md`. Path-scoped rules: 
@leaf_read leaf=.claude/rules/a11y.md lines=30
last: _This section is owned by `/wrap-session`. setup-project pre
@leaf_edit n=1 leaf=.claude/docs/a11y-summary.md line=28 class=stale
leaf-text: tui boundary + cli (`pause`, `release`, `send` and `switch` refused with `human-typing`)
source: dec-3ijhwhmf «decision/send-refused-while-human-typing · Send refused while the human types — When the human takes the wheel, `send` and `switch` are refused with `human-typing` on stderr and a typed exit code.»
replace-with: tui boundary + cli (`send` and `switch` refused with `human-typing`, `pause` and `release` on the cli, `release` returning the wheel)
@leaf_edit n=2 leaf=.claude/docs/a11y-summary.md line=29 class=omission
leaf-text: cli output discipline; `viola list`'s `CAPTION` literal pins the caption order
source: ctr-2t7hahyo «contract/viola-list-board/order · viola list board · structure — The board is the BAY context line, the uppercase caption row and the wrapped rows drawn as a tree, then the unwrapped read-only rows behind their separator, then the links behind their `-- LINKS --` separator.»
replace-with: cli output discipline; the board opens on its BAY context line, then `viola list`'s `CAPTION` literal pins the caption order
