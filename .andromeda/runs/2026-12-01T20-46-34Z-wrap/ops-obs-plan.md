@row_set n=1 row=contract/hook-decision-detail/send-deadline cell=promise seen=1 fact=F2 detector=none
value: Written by a spine, dialog or async-tier hook whose frame write is cut at the send bound, a bound on the whole write; the hook fails open and makes no direct append; a SessionEnd hook never reaches it, its frame too small to block on an unread connection.
basis: fct-ycmg4dn2, fct-sj4ex7bl, fct-m5kyxu2k
because: The async tier's notify write is now bounded in total and a cut there reads send-deadline, so the row's writers grow by the async tier and the send bound bounds the whole write, no longer each blocked send.
@row_add n=1 row=contract/hook-line-order/channel-response area=span-trace-coverage fact=F1 detector=none
boundary: hook role file line order
item: channel-response
promise: A hook's channel-response line, written by the client's request thread, is written before the reply returns to the hook, so it precedes that hook's hook-decision line in the hook role file.
basis: fct-ycmg4dn2, fct-ezvcor7z, fct-up5apph7
because: The client's reply thread now writes its channel-response line before the reply goes back, and no obs-plan row states the order of a hook's channel-response and hook-decision lines.
