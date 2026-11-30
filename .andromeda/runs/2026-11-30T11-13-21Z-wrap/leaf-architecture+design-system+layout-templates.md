@leaf_group group=architecture+design-system+layout-templates
@leaf_read leaf=.claude/rules/frontend.md lines=29
last: _This section is owned by `/wrap-session`. setup-project pre
@leaf_edit n=1 leaf=.claude/rules/frontend.md line=8 class=omission
leaf-text: re-reading the board once a second off its drawing and key loop and redrawing only when its view changes
source: dec-gg3ccddy «The terminal fleet console reads the claude agents list on its own thread at most once every 5 s, off its drawing and key loop, so a key never waits on it.»
replace-with: re-reading the board once a second and the claude agents list at most once every 5 s, each on its own thread off its drawing and key loop, and redrawing only when its view changes
@leaf_edit n=2 leaf=.claude/rules/frontend.md line=8 class=omission
leaf-text: a answer and o open each run on the selected row as its CLI verb in a child
source: ctr-ai6fjobs «`a` on a pending question runs `viola pause` on the session, then `viola focus` on its exit 0, and draws the wheel line `<name>  wheel is yours - r returns it`; no question or option text is read or shown.»
replace-with: a answer (on a pending question `viola pause`, then `viola focus` on its exit 0, drawing `<name>  wheel is yours - r returns it`, no question or option text read or shown) and o open each run on the selected row as its CLI verb in a child
@leaf_edit n=3 leaf=.claude/rules/frontend.md line=25 class=omission
leaf-text: `last`'s `no message` for `null`,
source: ctr-23htow6m «After its lines, `viola up` writes one fixed stderr `hint:` line when any line reads `not-live`, and none under `--json`.»
replace-with: `last`'s `no message` for `null`, `up`'s one fixed `hint:` line after its lines when any line reads `not-live` (none under `--json`),
@leaf_stands n=1 leaf=.claude/rules/frontend.md line=11
because: abs-jrf24plx and the Color Palette N/A notes still say viola renders no page, so no stylesheet value, alias, length token or breakpoint is traced.
@leaf_stands n=2 leaf=.claude/rules/frontend.md line=12
because: dec-n47v3ec6, dec-nef6jbll and ctr-p5tul4pv still hold amber for dialog_pending only, blue for handoff only and never used on the CLI, link output plain.
@leaf_stands n=3 leaf=.claude/rules/frontend.md line=13
because: The Depth Strategy and Border Radius areas still read N/A, no depth or radius tokens, the cli drawing no depth.
@leaf_stands n=4 leaf=.claude/rules/frontend.md line=14
because: dec-nhril3su still has the cli use the user's configured terminal monospace, and the Typography area still declares no font stack.
@leaf_stands n=5 leaf=.claude/rules/frontend.md line=17
because: dec-nm4zmq4f and dec-nlw4yedf still set base expression 0.2 with the cli (0.2 on a TTY, 0.0 otherwise) having no motion at all.
@leaf_stands n=6 leaf=.claude/rules/frontend.md line=20
because: dec-lz3h724z, ctr-qke4gegu, ctr-jezharna, the eight placement-word rows, ctr-x63m6t5f, ctr-z7n7sjhl and ctr-vpsfkquh still state the captions, LAST, open, focus, up and switch output as written.
@leaf_stands n=7 leaf=.claude/rules/frontend.md line=21
because: dec-nlkfcb3b, dec-nmciaxz5 and dec-dhfntmue still say nothing shows delivered before readback, turn-ended fills no box, and an API-error turn end shows as any turn end with one of nine cause words.
@leaf_stands n=8 leaf=.claude/rules/frontend.md line=24
because: The colour decision order rows, dec-mb2y5wwt, ctr-i425qiqe, dec-yqlsn7eb, ctr-mpz3nqgk, ctr-mph4byfi, ctr-mp6pifjv and ctr-t7vcwnes still state the order, styling, LINKS block, depth source, STATUS join, rack, cut and tree as written.
@leaf_stands n=9 leaf=.claude/rules/frontend.md line=26
because: dec-naqagg5b, ctr-pnj46xxs, dec-mxgvkhis, dec-naojisrn, dec-mort5xha and ctr-6iwmj65y still state the row escaping, the console's escaping and the hint rules as written.
