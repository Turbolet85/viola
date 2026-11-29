@row_set n=1 row=contract/fleet-console-keys/question cell=promise seen=1 detector=D-design-cli-wording
value: `a` on a pending question runs `viola pause` on the session, then `viola focus` on its exit 0, and draws the wheel line `<name>  wheel is yours - r returns it`; no question or option text is read or shown.
basis: fct-r7uz4qeo, fct-up7dpqci
because: The question line is retired and replaced by the pause-then-focus pair and its wheel line, so the row that states the question line no longer holds.
@row_set n=2 row=contract/fleet-console-view/selection cell=promise seen=1 detector=none
value: The selected row is marked by its gutter alone; the selection moves over wrapped and gone rows only, and none stands on a board with neither.
basis: fct-r7uz4qeo
because: Gone rows are now counted by the selection, so a selection over wrapped rows only no longer holds.
@row_set n=3 row=contract/fleet-console-keys/unbound cell=promise seen=2 fact=F2 detector=none
value: Every key the fleet console binds to nothing in its mode is unbound and ignored, `a` with nothing pending and every action key but `v` on a gone row included; the end of the console's input also ends it with exit 0.
basis: fct-r7uz4qeo, fct-7fhutztv
because: On a gone row only `v` acts, so the row of keys bound to nothing must name the other action keys there.
@row_set n=4 row=contract/fleet-console-keys/q cell=promise seen=1 detector=none
value: `q` quits the fleet console with exit 0 from the list.
basis: fct-xcqw73b3, fct-xxsexuzh
because: The operator's F1 answer narrows `q` to the list, Ctrl-C alone ending the console from every mode.
@row_set n=5 row=decision/console-one-action-at-a-time cell=guard seen=1 detector=none
value: console_run_running_line_stands_across_board_reads
basis: fct-r7uz4qeo, fct-7fhutztv
because: The report carries this test, green with its control holding, as the guard of the one-action-at-a-time decision.
@row_set n=6 row=decision/stable-session-slots cell=rule seen=1 detector=none
value: Every session keeps a slot in the strip bay stable across state changes: wrapped sessions in name order, then the fleet console's gone instances in name order, then unwrapped ones in name order; nothing is re-sorted by state, and a slot shifts only when a session arrives or leaves.
basis: fct-r7uz4qeo
because: The fleet console now draws gone rows by name between the wrapped and the unwrapped rows, so the slot order must name them.
@row_add n=1 row=contract/fleet-console-view/gone-row area=surface-console fact=F1 detector=D-design-cli-wording
boundary: Fleet console view
item: gone row
promise: An instance the board scan finds with no row draws a gone row after the wrapped rows and before the unwrapped separator, by name: LIVE `gone`, `n/a` in STATUS, WHEEL and DIALOG, CLI its version or `n/a`, LAST its age or `unknown`; `viola list`, `list --json` and the MCP list item draw none.
basis: fct-r7uz4qeo, fct-lkmzfxh6, fct-ybxdl2zy
because: The chunk adds the console's gone row with the printed word `gone` and its fixed cells, which no row of the console's view states.
