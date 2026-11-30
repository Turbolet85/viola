@row_set n=1 row=contract/refusal-hints/server-verify cell=promise seen=1 detector=none
value: `the process on <name>'s endpoint is not its recorded wrapper; it was not contacted`, printed byte for byte by the nine frame-writing verbs, plain ASCII with no SGR, holding no pid, start time, path or endpoint.
basis: fct-uyzpvnfn, fct-xdqflqo2
because: `switch` reaches the endpoint connect as a frame verb, so the frame-writing verbs printing the server-verify hint are nine, not eight, and the row's count must follow.
@row_set n=2 row=contract/log-detail-codes/socket-dir-refused cell=promise seen=1 detector=none
value: Written to the log by `send`, `wait`, `last`, `answer`, `pause`, `release`, `switch`, `link` and `unlink` at their exit-21 socket-directory refusal, and at `run`'s, `revive`'s and `adopt`'s start.
basis: fct-qdcujtvt, fct-xdqflqo2, fct-xrbdsjzl
because: the socket-directory refusal is reached by nine frame verbs with `switch`, and `adopt`'s start runs the same start whose bind refusal is `socket-dir-refused`, so the row's two lists must name both.
@row_set n=3 row=contract/log-detail-codes/server-verify-failed cell=promise seen=1 detector=none
value: Written to the log by `send`, `wait`, `last`, `answer`, `pause`, `release`, `switch`, `link` and `unlink` at their exit-21 server-verification refusal, whose `--json` document reads the same word.
basis: fct-xdqflqo2
because: `switch` reaches the endpoint connect like the other frame verbs, so its server-verification refusal logs the same code and the row's list of eight must gain it.
