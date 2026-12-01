@row_set n=1 row=contract/hook-decision-detail/channel-unreachable cell=promise seen=1 fact=F2 detector=none
value: Written when the channel cannot be reached, a replayed or absent snapshot included; no frame is sent, the hook fails open and SessionEnd takes its direct append; a spine or SessionEnd hook whose frame got a fault, a reply of another shape or a failed read fails open with it and no direct append.
basis: fct-yjl7rxi4
because: channel-unreachable is now also written after a spine or SessionEnd hook's hook.event request went out and met a fault reply, a reply of another shape or a failed read, with no SessionEnd direct append, so the row's one cause no longer covers every case it is written for.
@row_set n=2 row=contract/corr-by-event/channel cell=promise seen=1 detector=none
value: corr is the JSON-RPC request id, a Spine- or SessionEnd-tier hook's hook.event request included; null for an Activity-tier hook's id-less hook.event notification and on a response to a frame that yielded no id.
basis: fct-v74l3pxv
because: a spine or SessionEnd hook's hook.event is now a request whose channel-request and channel-response lines carry its id as corr, while only the Activity tier's notification stays id-less, so the row must no longer read every hook.event as corr null.
@row_set n=3 row=contract/diagnostics-line/corr-on-channel-lines cell=promise seen=1 detector=none
value: On channel lines, corr carries the JSON-RPC id; a Spine- or SessionEnd-tier hook's hook.event is a request and carries its id, while an Activity-tier hook's hook.event is a notification with no id, so its channel-request has corr null.
basis: fct-v74l3pxv
because: the row names hook.event as a notification with no id, which now holds only for the Activity tier; the spine and SessionEnd hooks send it as a request whose lines carry the id as corr.
@row_add n=1 row=contract/hook-decision-detail/deadline area=log-coverage fact=F1 detector=none
boundary: hook-decision detail
item: deadline
promise: Written by a spine or SessionEnd hook whose hook.event request went out and got no reply by the hook's 750 ms deadline, beside the dialog hook's own use of it; the hook fails open and writes no SessionEnd direct append.
basis: fct-yjl7rxi4
because: the deadline detail, until now the dialog tier's, is now also written on the spine and SessionEnd path with no SessionEnd direct append, a contract on the hook-decision line no row states.
@row_add n=2 row=decision/hook-event-request-by-tier area=trace-context-propagation fact=F3 detector=none
name: hook.event sent as a request by hook tier
rule: Only the hooks the CLI waits on, the Spine and SessionEnd tiers, send hook.event as a request and wait for the wrapper's reply written after its append; an Activity-tier hook keeps the id-less unanswered notification, the split read from the agent contract's hook tier with no second word list.
why: A wait on the async tier, which the CLI does not await, buys no order and adds a way to fail open under load.
basis: fct-i2i7f7t3, fct-rrbyroc7
because: the tier split is a ruled decision that decides which hook.event lines carry a request id and a reply, and no row of the area states it.
