@row_set n=1 row=contract/hook-decision-detail/deadline cell=promise seen=1 fact=F2 detector=none
value: hook fails open with this detail when a dialog's reply, or a Spine or SessionEnd hook's hook.event request, gets no reply by its deadline: once connected the frame is always written, even past the hook's budget, only the reply wait being bounded; a SessionEnd hook so failed makes no direct append.
basis: fct-uo5k5o5o; fct-uyh2sher
because: Once connected the hook now always writes its frame and only the reply wait is bounded, so deadline means the frame went out with no reply, which the row must say.
@row_add n=1 row=contract/hook-decision-detail/send-deadline area=error-handling fact=F1 detector=none
boundary: hook-decision detail
item: send-deadline
promise: hook fails open with this detail, silent and exit 0, when once connected its frame write is cut at the 500 ms send bound, each blocked send that moves no byte; no direct append is made, and a SessionEnd never reaches it, its frame being too small to block.
basis: fct-tarftir4; fct-uyh2sher; fct-jny43tnq
because: The chunk adds send-deadline to the closed hook-decision detail words for a frame write cut at the new send bound, and the section holds one row per detail word.
@row_none n=1 fact=F3 type=5
what: the count of the closed seven and its equality with the emitted words are an inventory held by the schema contract test and obs-plan's schema-equality decision; each word stands as its own hook-decision detail row, and neither strict-modes-failed nor unverified-cli has such a row here.
