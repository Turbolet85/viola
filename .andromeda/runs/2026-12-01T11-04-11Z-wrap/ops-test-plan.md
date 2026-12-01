@row_set n=1 row=contract/log-event-corr/channel-request cell=promise seen=1 fact=F3 detector=D-tests-obs-harness
value: corr is the JSON-RPC request id, a spine or SessionEnd hook's hook.event request among them; null for an Activity-tier hook's id-less hook.event notification.
basis: fct-v74l3pxv, fct-yjl7rxi4, fct-nhwv3rvh
because: A spine or SessionEnd hook now sends hook.event as a request whose channel-request and channel-response lines carry its id as corr, so the row's null case narrows to the Activity tier's id-less notification.
@row_set n=2 row=decision/hook-connect-deadline cell=rule seen=2 fact=F4 detector=none
value: The hook's own connect deadline is 750 ms, below the spine deadline the gate enforces; for a spine or SessionEnd hook it bounds both the connect and the wait for the wrapper's reply after its append, and an Activity-tier hook awaits no reply.
basis: fct-yjl7rxi4, fct-nhwv3rvh
because: The hook's one deadline now bounds the reply of a spine or SessionEnd hook's hook.event request as well as the connect, so the row, which names the connect alone, must say so.
@row_set n=3 row=decision/session-end-direct-append cell=rule seen=1 fact=F2 detector=none
value: A SessionEnd hook whose server check fails appends the session end directly; one whose hook.event request went out makes no direct append, whether its reply came late, as a fault or in another shape.
basis: fct-yjl7rxi4
because: The hook now makes the SessionEnd direct append only when its frame was never sent; a request sent and unanswered by the deadline, or answered with a fault, fails open with no direct append.
@row_add n=1 row=decision/spine-hook-order-at-unit-tier area=unit-test-strategy fact=F1 detector=D-tests-coverage
name: Spine hook order witnessed at the unit tier
rule: Spine hook delivery order is witnessed at the unit tier by a stub wrapper holding the first hook's reply, two sequential spine hooks landing in the order sent; the tier split is witnessed by an Activity-tier hook sending one id-less frame and awaiting no reply.
guard: deliver_waits_for_the_append_so_two_spine_hooks_land_in_order
basis: fct-yjl7rxi4, fct-nfejhonl
because: The chunk's new hook.event request path and its Activity-tier split are held at the unit tier by stub wrappers on the channel dispatch seam, a tier choice no standing row states.
