@leaf_group group=architecture+design-system+layout-templates
@leaf_read leaf=.claude/rules/frontend.md lines=29
last: _This section is owned by `/wrap-session`. setup-project pre
@leaf_edit n=1 leaf=.claude/rules/frontend.md line=8 class=stale
leaf-text: and `q`, Ctrl-C or the end of its input end it with exit 0 from every mode;
source: ctr-twdprhag «contract/fleet-console-keys/q · Fleet console keys · q — `q` quits the fleet console with exit 0 from the list.»
replace-with: and `q` from the list, and Ctrl-C or the end of its input from every mode, end it with exit 0;
@leaf_edit n=2 leaf=.claude/rules/frontend.md line=8 class=stale
leaf-text: move the selection over wrapped rows,
source: ctr-uys5w7jv «contract/fleet-console-view/selection · Fleet console view · selection — The selected row is marked by its gutter alone; the selection moves over wrapped and gone rows only, and none stands on a board with neither.»
replace-with: move the selection over wrapped and gone rows,
@leaf_edit n=3 leaf=.claude/rules/frontend.md line=8 class=omission
leaf-text: the board's rows in the board's forest order and indent.
source: dec-oy45f7bh «decision/console-fleet-body-lines · Console fleet drawn as body lines — The terminal fleet console draws the fleet as body lines between its title line and its key line, the board's rows in the board's»
replace-with: the board's rows in the board's forest order and indent, then its gone rows by name before the unwrapped separator (LIVE `gone`, `n/a` in STATUS, WHEEL and DIALOG); no other surface draws a gone row.
@leaf_edit n=4 leaf=.claude/rules/frontend.md line=8 class=omission
leaf-text: every key bound to nothing in its mode ignored;
source: ctr-gnsgdfpt «contract/fleet-console-keys/unbound · Fleet console keys · any other key — Every key the fleet console binds to nothing in its mode is unbound and ignored, `a` with nothing pending and every action key but `v`»
replace-with: every key bound to nothing in its mode ignored, `a` with nothing pending and every action key but `v` on a gone row included;
@leaf_edit n=5 leaf=.claude/rules/frontend.md line=8 class=omission
leaf-text: re-reading the board once a second and redrawing only when its view changes;
source: dec-lda2y5rr «decision/console-redraw-on-change · Console re-read and redraw on a change — The terminal fleet console re-reads the board once a second off its drawing and key loop and redraws only when its view changes,»
replace-with: re-reading the board once a second off its drawing and key loop and redrawing only when its view changes;
