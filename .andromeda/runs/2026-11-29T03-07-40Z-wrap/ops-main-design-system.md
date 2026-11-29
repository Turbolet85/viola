@row_set n=1 row=contract/fleet-console-keys/unbound cell=promise seen=3 detector=none
value: Every key the fleet console binds to nothing in its mode is unbound and ignored, `a` with nothing pending, every action key but `v` on a gone row and, below the 80x24 frame floor, every key but `q` and Ctrl-C included; the end of the console's input also ends it with exit 0.
basis: fct-zj54an7r · fct-rc2mfsq6
because: Below the frame floor every key but q and Ctrl-C is now read and dropped as unbound, the operator's own F2 answer, so the unbound row must name them.
@row_set n=2 row=contract/fleet-console-keys/confirm cell=promise seen=1 detector=none
value: Release and revive ask a confirm naming the verb and the session; `y` runs it, `n` or Escape leaves it and runs nothing; below the 80x24 frame floor the confirm is kept, `y`, `n` and Escape unbound until the frame fits.
basis: fct-zj54an7r · fct-rc2mfsq6
because: Below the frame floor y, n and Escape no longer act on a confirm, which is kept until the frame fits (F2), so the row's key promise must say so.
@row_set n=3 row=contract/fleet-console-keys/answer cell=promise seen=1 detector=none
value: `a` on a pending permission opens `answer <name> permission? y allow  n deny`, on a plan `answer <name> plan? y approve  n revise`; Escape leaves it answering nothing; below the 80x24 frame floor the prompt is kept, its keys unbound until the frame fits.
basis: fct-zj54an7r · fct-rc2mfsq6
because: Below the frame floor the answer prompt's keys no longer act and the prompt is kept (F2), so the row's key promise must say so.
@row_set n=4 row=contract/fleet-console-keys/editing-line cell=promise seen=1 detector=none
value: `s`, `m` and `o` open one editing line with the prompt `send <name>: `, `switch <name>: ` or `open child of <name>: `; Enter hands the text to the verb, Escape cancels and runs nothing; below the 80x24 frame floor the line and its text are kept, its keys unbound until the frame fits.
basis: fct-zj54an7r · fct-rc2mfsq6
because: Below the frame floor Enter, Escape and typed chars no longer act on the editing line, which keeps its text (F2), so the row's key promise must say so.
