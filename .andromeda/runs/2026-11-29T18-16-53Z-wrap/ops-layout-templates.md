@row_set n=1 row=contract/cli-verbs/adopt cell=promise seen=1 detector=none
value: Resumes a plain claude session by its session id under viola with the given name and parent, in the current folder, opening no window and moving none, its own terminal's window read once at start and recorded unplaced, logging as process run.
basis: fct-xov63nif, fct-jiy2stlv
because: viola adopt now reads its own terminal window once at start and records it unplaced, so «with no window» no longer states what the start records.
@row_set n=2 row=contract/viola-revive/no-window cell=promise seen=2 detector=none
value: viola revive places no window unless given its hidden `--origin <cli|agent>`, under which the revived window moves to the workspace a real snapshot recorded, or reads unplaced when none was recorded; without `--origin` it records the window its start read found, unplaced, and moves none.
basis: fct-tz5uhpbr, fct-jiy2stlv
because: a hand viola revive now reads and records its own window, which the row, saying only that it places none, leaves out.
@row_set n=3 row=contract/cli-verbs/up cell=promise seen=1 fact=F1 detector=none
value: Re-opens the fleet after a reboot: each candidate instance is revived in its own terminal at its recorded working directory and workspace, parents before children, and instances already live are skipped; it is CLI-only, with no MCP tool and no channel method.
basis: fct-yurd6urs, fct-hdocufyg
because: viola up now returns every instance to its recorded workspace, a hand-started root included, which the row does not state.
@row_add n=1 row=contract/start-window-read/own-window area=surface-cli fact=F1 detector=none
boundary: viola run, viola revive and viola adopt starts
item: own window read
promise: A viola run, a viola revive without `--origin` and a viola adopt read their own terminal window once at start, with one compositor clients read, no poll and nothing moved, and record it with placement unplaced; a start that reads nothing keeps a real recovered snapshot's window record.
basis: fct-xov63nif, fct-jiy2stlv, fct-fhjxyp6w
because: the starts gain a read-only record of their own window that no standing row of the cli surface states.
