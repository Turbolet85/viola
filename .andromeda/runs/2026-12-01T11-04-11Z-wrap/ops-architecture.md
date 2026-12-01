@row_set n=1 row=decision/hand-rolled-json-rpc-over-ndjson cell=rule seen=1 detector=D-arch-decisions
value: The channel speaks a JSON-RPC 2.0 envelope over ndjson, hand-rolled with serde; requests carry an `id`, and only an async-tier hook's hook events are notifications without one.
basis: fct-yjl7rxi4
because: A spine-tier or SessionEnd hook now sends hook.event as a request with an id, so the rule that hook events are id-less notifications holds only for the async tier.
@row_set n=2 row=decision/hook-connect-deadline cell=rule seen=2 detector=none
value: The connect deadline a hook passes to the channel client is 750 ms, kept below the spine deadline; for a hook.event request the same deadline also bounds the wait for the reply.
basis: fct-yjl7rxi4
because: The hook's one deadline now bounds both the connect and, for a spine-tier or SessionEnd request, the read of the wrapper's reply.
@row_set n=3 row=contract/channel-methods/hook-event cell=promise seen=2 detector=none
value: Sent by `hook`, a request answered `null` after the append from a spine or SessionEnd hook, id-less with no reply from an async-tier one; `{ts, event:{kind, data}, transcript?}`; the wrapper re-validates the event and appends it to `events.ndjson` with `source:"hook"`, an invalid event not appended.
basis: fct-yjl7rxi4
because: The method is no longer only an id-less notification: the spine and SessionEnd tiers send it as a request and read the wrapper's null reply written after the append.
@row_set n=4 row=contract/hook-event/notification cell=promise seen=2 detector=none
value: Sent id-less with no reply only by an async-tier hook; a spine-tier or SessionEnd hook sends it as a request answered null. Either is sent only after the instance, socket-directory and server checks pass; otherwise nothing is sent and the hook fails open. Shape {ts, event:{kind, data}, transcript?}.
basis: fct-yjl7rxi4
because: The id-less, unanswered form now belongs to the async tier alone, while the checks before any send and the shape stay as they were.
@row_set n=5 row=contract/hook-tiers/session-end cell=promise seen=1 detector=none
value: Sync within about 1 s: the channel, else, only when the frame was never sent, a direct try-lock append of the event, else nothing; `hooks.json` gives it no `timeout` key.
basis: fct-yjl7rxi4
because: The SessionEnd direct append is now made only when the hook.event frame was never sent, never after a request that went out unanswered or faulted.
@row_set n=6 row=decision/timestamp-field-names cell=rule seen=1 detector=none
value: Every instance event, and the `hook.event` frame, request or notification, carries its own instant in the field `ts`; other request frames carry no instant, process-log and detail lines carry `timestamp`, and other instants use `*_at` fields, except the start instant a link record holds.
basis: fct-yjl7rxi4
because: hook.event is now also a request frame and still carries `ts`, so the rule that request frames carry no instant must except it.
@row_set n=7 row=contract/diagnostics-role-files/hook-name cell=promise seen=1 fact=F4 detector=none
value: The hook's hook-invoked, hook-decision and parse-rejected lines, and its channel-request line; a delivered spine-tier or SessionEnd hook also writes a channel-response line, both carrying the request id as corr, while an async-tier hook's channel-request carries no corr and has no channel-response.
basis: fct-v74l3pxv
because: A delivered spine or SessionEnd hook now writes a channel-response line beside its channel-request, both with the request id as corr, which the role file's list does not name.
@row_add n=1 row=decision/sync-hooks-wait-for-the-append area=established-decisions fact=F1 detector=none
name: Spine and SessionEnd hooks wait for the append
rule: A spine-tier or SessionEnd hook sends hook.event as a request and waits, inside its one hook deadline, for the wrapper's null reply written after the event line is appended, so sequential spine hooks land in order; an async-tier hook keeps the id-less unanswered notification.
why: The CLI does not await the async tier, so a wait there buys no order and adds a way to fail open under load.
basis: fct-yjl7rxi4, fct-rrbyroc7
because: The chunk makes the sync hooks wait for the append to order the spine, a decision no standing row states.
@row_add n=2 row=decision/hook-tier-split-from-agent-contract area=established-decisions fact=F2 detector=none
name: Hook delivery split read from the contract's tier
rule: The hook's delivery split by tier reads the agent contract's own hook tier enum and keeps no second list of hook words.
basis: fct-i2i7f7t3
because: The delivery now differs by tier, and the chunk ruled that the split reads the contract's enum rather than a list of its own; the adapter-contract row's rule cannot take the clause within its bound.
@row_add n=3 row=contract/hook-event/unanswered-request area=standard-contracts fact=F3 detector=D-arch-resources
boundary: channel hook.event
item: unanswered request
promise: A spine-tier or SessionEnd hook whose hook.event request got no reply by its deadline fails open with the hook-decision detail deadline; a fault reply, a reply of another shape or a failed read after the frame fails open with channel-unreachable; neither makes the SessionEnd direct append.
basis: fct-yjl7rxi4
because: The request form brings new fail-open outcomes with their hook-decision details, a contract no standing row states.
@row_none n=1 fact=F5 type=9
what: The unordered cases (an append held past the deadline under a send's flight lock, async-tier activity lines) are the open residual res-wmwjrte7, owned by the wrap's route adaptation.
