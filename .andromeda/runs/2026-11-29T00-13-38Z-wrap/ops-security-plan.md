@row_set n=1 row=decision/console-answer-reads-kind-and-id cell=rule seen=1 fact=F2 detector=none
value: The console's answer prompt reads only the board's pending dialog kind and id, never dialog, question or option text; on a pending question the answer key runs viola pause, then viola focus on its exit 0, and the console draws a wheel line naming the session.
basis: fct-r7uz4qeo (design-system · contract/fleet-console-keys/question carried: `a` on a question runs viola pause, then viola focus on its exit 0, the wheel line replaces the question line); fct-up7dpqci (the question line retired); fct-r2xcb7qq (PII: no question or option text read)
because: A pending question no longer draws one fixed line with no child: the answer key now runs the pause-then-focus pair and the wheel line replaces the question line, so the row's second clause is false while its read-only-kind-and-id clause stands.
@row_add n=1 row=decision/one-gone-instance-reader area=input-validation fact=F1 detector=D-security-input
name: One gone-instance reader of the board read model
rule: viola up's selection and viola console read gone instances through one gone-instance reader of the board read model, over the strict board scan's own reads, with no second read rule.
state: provisional
basis: fct-ybxdl2zy (board::gone_instances, the one gone reader, called by the console's fleet source and viola up's select); fct-up7dpqci (viola up's own gone classification retired, replaced by the one gone reader); fct-r7uz4qeo (architecture carried, delegate viola-overseer, PROVISIONAL); fct-r2xcb7qq (validation n/a: read from the strict board scan's own reads)
because: The chunk makes the gone-instance read one reader shared by up and the console over the strict scan's reads, a boundary rule no standing input-validation row states, applied ahead of its ratification on a delegate's word.
@row_add n=2 row=decision/console-gone-row-revive-only area=authentication-authorization fact=F4 detector=none
name: Console gone row acts only by revive
rule: On a viola console gone row only v acts, running viola up for that name as a child of the console's own executable; every other action key does nothing there.
basis: fct-r7uz4qeo (gone rows carried, only v acting, his own word D2); fct-r2xcb7qq (console gone rows; console_run_on_a_gone_row_only_v_acts)
because: The chunk adds gone rows to the console and rules, on the operator's own word, that the one action reachable on them is a revive through the console's own executable, a limit on what the console may act on that no standing row states.
@row_none n=1 fact=F3 type=4
what: How the console's fleet source reads each instance's event log, from a kept offset when grown in place and whole when replaced, is a mechanism of one read loop built for responsiveness; the code holds it, its decision row standing in layout-templates.
