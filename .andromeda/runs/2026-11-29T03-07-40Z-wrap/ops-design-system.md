@row_set n=1 row=contract/viola-up-outcome/not-taken cell=promise seen=1 detector=none
value: `not-taken` is one of the nine closed outcome words of `viola up`: a name given that the scan did not find; a line reading it makes `up` exit 1.
basis: fct-zj54an7r, fct-ngbwhdea, fct-mrt27ujp
because: A named gone instance is now taken whatever its heartbeat reads, so `not-taken` comes only from a name the scan did not hold, and the row's second clause is false.
@row_set n=2 row=contract/fleet-console-keys/confirm cell=promise seen=1 detector=none
value: Release and revive ask a confirm naming the verb and the session; `y` runs it, `n` or Escape leaves it and runs nothing; below the frame floor the confirm is kept and every key but Ctrl-C is `unbound`.
basis: fct-zj54an7r, fct-kksjepox, fct-rc2mfsq6
because: Below the frame floor `y`, `n` and Escape no longer act on a confirm, which stays open until the frame fits, so the row's key promise is incomplete.
@row_set n=3 row=contract/fleet-console-keys/answer cell=promise seen=1 detector=none
value: `a` on a pending permission opens `answer <name> permission? y allow  n deny`, on a plan `answer <name> plan? y approve  n revise`; Escape leaves it answering nothing; below the frame floor the prompt is kept and every key but Ctrl-C is `unbound`.
basis: fct-zj54an7r, fct-mdd7fury, fct-rc2mfsq6
because: Below the frame floor Escape and the answer keys no longer act on the answer prompt, which is kept, so the row's key promise is incomplete.
@row_set n=4 row=contract/fleet-console-keys/editing-line cell=promise seen=1 detector=none
value: `s`, `m` and `o` open one editing line with the prompt `send <name>: `, `switch <name>: ` or `open child of <name>: `; Enter hands the text to the verb, Escape cancels and runs nothing; below the frame floor the line and its text are kept and every key but Ctrl-C is `unbound`.
basis: fct-zj54an7r, fct-mdd7fury, fct-rc2mfsq6
because: Below the frame floor Enter, Escape and typed keys no longer act on the editing line, which keeps its text, so the row's key promise is incomplete.
@row_add n=1 row=contract/fleet-console-keys/below-the-floor area=surface-console detector=none
boundary: Fleet console keys
item: below the frame floor
promise: Below the 80x24 frame floor only `q` in the list and Ctrl-C act; every other key is `unbound` and ignored, the mode, its prompt and text, the selection and the shown result kept, and a kept prompt is drawn again once the frame fits.
basis: fct-zj54an7r, fct-mdd7fury, fct-jhwggvt3, fct-kksjepox
because: The console now reads its size ahead of each key read and drops every key but `q` and Ctrl-C below the floor, a key promise the standing unbound row cannot take within its bound.
