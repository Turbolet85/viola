@row_set n=1 row=decision/hook-connect-deadline cell=rule seen=4 detector=none
value: The connect deadline a hook passes to the channel client is 750 ms, kept below the spine deadline; once connected, the hook always attempts its hook.event frame, its write held to the send bound, and the same deadline bounds only the wait for the reply.
basis: fct-sj4ex7bl
because: The frame write is now cut at its bound on the whole write, past the cap in one attempt that does not wait, so a connected hook attempts its frame rather than always writing it whole; the claim card rows 6 and 8 moved, swept to this row.
