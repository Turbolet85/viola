@row_set n=1 row=decision/console-fleet-body-lines cell=rule seen=1 fact=F2 detector=D-layout-surface
value: The terminal fleet console draws the fleet as body lines between its title line and its key line, the board's rows in the board's forest order and indent, then the gone rows by name before the unwrapped separator; only the console draws a gone row, and on one only v acts.
basis: fct-r7uz4qeo (Expected amendments: gone rows after the wrapped rows, before the unwrapped separator, sorted by name, only v acting); fct-7fhutztv (D2: gone rows drawn by the console alone, list / list --json / MCP list item unchanged)
because: The chunk adds gone rows as a new region of the console's fleet body, drawn by the console alone, so the row that places the body lines must say where they stand.
@row_set n=2 row=decision/console-redraw-on-change cell=rule seen=1 detector=none
value: The terminal fleet console re-reads the board once a second off its drawing and key loop and redraws only when its view changes, with no redraw while the terminal size and the view stand.
basis: fct-r7uz4qeo (Expected amendments: layout-templates decision/console-redraw-on-change — the board read on its own thread); fct-xcqw73b3 (board-thread: console-redraw-on-change stale → set)
because: The board re-read moved off the key loop onto a thread of its own, so the row that says how the console re-reads the board must follow.
@row_set n=3 row=decision/console-own-surface cell=guard seen=2 detector=none
value: console_run_frame_holds_no_sgr
basis: fct-r7uz4qeo (Guard cells: layout-templates decision/console-own-surface — console_run_frame_holds_no_sgr, its case green and its control holds)
because: The chunk adds the test that holds the console's no-colour frame, so the decision takes it as its guard.
@row_add n=1 row=decision/console-board-read-off-loop area=surface-console fact=F1 detector=none
name: Console board read off the key loop
rule: The terminal fleet console reads the board on a thread of its own and takes the newest finished read at each poll, never waiting for one, so a key lands while a board read is held; a log grown in place is read from its kept offset and a replaced log is read whole.
state: provisional
basis: fct-r7uz4qeo (Expected amendments: a new decision beside decision/console-agents-read-off-loop, PROVISIONAL on a delegate's technical word, D3); fct-wrt4fhfh (D3's layout-templates rows PROVISIONAL on a delegate's word)
because: The chunk decides how the console's board read stays off its key loop, a decision no standing row holds, applied ahead of the operator's ratification.
