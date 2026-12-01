@row_set n=1 row=contract/hook-decision-detail/send-deadline cell=promise seen=1 detector=none
value: hook fails open with this detail, silent and exit 0, when a spine, dialog or async-tier hook's frame write, once connected, is cut at its total bound, 500 ms from its start or the spine deadline if sooner; no direct append is made, and a SessionEnd never reaches it, its frame too small to block.
basis: fct-sj4ex7bl, fct-ycmg4dn2, fct-m5kyxu2k
because: The hook frame write's bound moved from per blocked send that moves no byte to a total bound capped by the spine deadline, and the async tier now writes send-deadline on a cut, so the promise must name the total bound and its writers.
@row_set n=2 row=contract/hook-decision-detail/deadline cell=promise seen=2 detector=none
value: hook fails open with this detail when a dialog's reply, or a Spine or SessionEnd hook's hook.event request, gets no reply by its deadline: once connected the frame is always attempted, even past the hook's budget, its write held to the send bound; a SessionEnd hook so failed makes no direct append.
basis: fct-ycmg4dn2, fct-4vdjgt2v
because: The frame write is now bounded in total, with past its cap one attempt that does not wait, so the clause that only the reply wait is bounded no longer holds.
@row_add n=1 row=decision/hook-frame-write-total-bound area=error-handling fact=F1 detector=none
name: Hook frame write bounded in total
rule: A connected hook's frame write is held to a total bound by its own deadline and by waiting write attempts of at most 16 KiB each; past that bound one write attempt that does not wait is still made.
why: A socket send timeout alone bounds no large write to a slow steady reader, since Linux re-arms it for each buffer allocation inside one send.
guard: client_request_until_bounds_its_write_to_a_slow_steady_reader
basis: fct-cjkigofe, fct-nxbobfcn, fct-kivpxod4
because: The chunk built the total bound from a deadline of its own plus 16 KiB waiting attempts after measurement showed a send timeout alone does not bound the write, a decision with its reason that no row of the area states.
