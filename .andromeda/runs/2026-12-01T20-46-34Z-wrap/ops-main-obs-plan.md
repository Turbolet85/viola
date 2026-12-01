@row_set n=1 row=contract/hook-decision-detail/deadline cell=promise seen=2 detector=none
value: Written by a spine or SessionEnd hook whose hook.event frame went out and got no reply by the hook's 750 ms deadline, beside the dialog hook's own use; once connected the frame is attempted whatever the deadline left, its write held to the send bound; the hook fails open, no SessionEnd append.
basis: fct-sj4ex7bl
because: The frame write is now cut at its bound on the whole write, so the frame is attempted rather than always written and the deadline no longer bounds only the reply wait; the claim card row 8 moved in security-plan, swept to this row.
