@row_add n=1 row=decision/hook-send-bound area=cognitive-accessibility fact=F1 detector=none
name: A hook's frame write is bounded at 500 ms a blocked send
rule: A hook's frame write to the wrapper is bounded at 500 ms for each blocked send that moves no byte; the bound falls on the hook process, never on a key typed into a session, and a write cut there fails open under send-deadline.
basis: fct-uyh2sher
because: The chunk adds a send bound on the hook's frame write that no row holds, and the eight-bound rows cannot take a ninth within their cell's bound.
@row_add n=2 row=contract/hook-call/send-deadline area=a11y-scope-summary fact=F2 detector=none
boundary: viola hook event and dialog calls
item: send bound cut
promise: A hook event or dialog call whose frame write is cut at the 500 ms send bound fails open with the fixed detail code word send-deadline; a SessionEnd never reaches it and makes no direct append on it.
basis: fct-uyh2sher
because: The chunk adds a new fail-open outcome of the hook calls, beside the standing server-verify, socket-directory and strict-modes rows of that boundary.
