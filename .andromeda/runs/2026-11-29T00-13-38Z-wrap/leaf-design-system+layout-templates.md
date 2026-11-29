@leaf_group group=design-system+layout-templates
@leaf_read leaf=.claude/docs/design-summary.md lines=73
last: **Full plans:** `.andromeda/design-system.md` + `.andromeda/l
@leaf_edit n=1 leaf=.claude/docs/design-summary.md line=49 class=stale
leaf-text: over wrapped rows only
source: ctr-uys5w7jv «The selected row is marked by its gutter alone; the selection moves over wrapped and gone rows only, and none stands on a board with neither.»
replace-with: over wrapped and gone rows only
@leaf_edit n=2 leaf=.claude/docs/design-summary.md line=49 class=stale
leaf-text: `q`, Ctrl-C (from every mode)
source: ctr-twdprhag «`q` quits the fleet console with exit 0 from the list.»
replace-with: `q` (from the list), Ctrl-C (from every mode)
@leaf_edit n=3 leaf=.claude/docs/design-summary.md line=49 class=omission
leaf-text: the board's rows in the board's forest order and indent, under
source: dec-oy45f7bh «The terminal fleet console draws the fleet as body lines between its title line and its key line, the board's rows in the board's forest order and indent, then its gone rows by name before the unwrapped separator; no other surface draws a gone row.»
replace-with: the board's rows in the board's forest order and indent, then its gone rows by name (LIVE `gone`) before the unwrapped separator, under
@leaf_edit n=4 leaf=.claude/docs/design-summary.md line=50 class=omission
leaf-text: exit 0 on quit, interrupt or end of input, 1 on a refusal or an internal error;
source: ctr-pmmvureb «Shows the terminal fleet console in the human's terminal; it takes no argument, the global `--home` only and no `--json`, and exits 0 on quit, interrupt or end of input, 1 on a refusal or an internal error; a hangup of its terminal ends it by the signal, with no exit line.»
replace-with: exit 0 on quit, interrupt or end of input, 1 on a refusal or an internal error; a hangup of its terminal ends it by the signal, with no exit line;
@leaf_stands n=1 leaf=.claude/docs/design-summary.md line=50
because: Line 50's wrapped-row wording describes `viola list`'s tree, not the console selection, and the gone-row contract keeps `viola list` drawing no gone row, so it still matches the sources.
