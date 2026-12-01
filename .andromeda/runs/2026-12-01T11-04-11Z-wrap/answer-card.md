# Answer card — Q1 · 2026-12-01-hook-delivery-waits-for-the-append (wrap run 2026-12-01T11-04-11Z-wrap)

## The answer it rests on
- OF-4 «Хук ждёт записи (Recommended)» — the operator's OWN word, the overseer's question dialog read back
  2026-12-01T06:31Z, recorded in `inputs#I1` item 1: `viola hook` waits for the wrapper's append of its event before it
  exits, so back-to-back hook events land in order. He was told the price: a boundary widening (a reply crosses back to
  the hook), five wire rows re-written, a new fail-open detail, every spine hook grows by the append inside its 750 ms.
- What was BUILT is narrower than what he was told, and the rows say what is built (the wrap directive `inputs#I13`
  item 1): the SPINE hooks and SessionEnd send `hook.event` as a request and wait for the wrapper's reply after its
  append, under the hook's 750 ms deadline; the async tier (Notification, PostToolUse, PostToolUseFailure) keeps the
  id-less notification — the overseer's technical word, `inputs#I9` arm B (delegate viola-overseer).

## The operations it lists (19 lines), each lying wholly inside that answer, old → new

1. `ops-architecture.md · decision/hand-rolled-json-rpc-over-ndjson` · established-decisions · fit: fits type 1 · cell `rule`
   - old: The channel speaks a JSON-RPC 2.0 envelope over ndjson, hand-rolled with serde; requests carry an `id`, hook events are notifications without one.
   - new: The channel speaks a JSON-RPC 2.0 envelope over ndjson, hand-rolled with serde; requests carry an `id`, and only an async-tier hook's hook events are notifications without one.
2. `ops-architecture.md · decision/hook-connect-deadline` · established-decisions · fit: fits type 1 · cell `rule`
   - old: The connect deadline a hook passes to the channel client is 750 ms, kept below the spine deadline.
   - new: The connect deadline a hook passes to the channel client is 750 ms, kept below the spine deadline; for a hook.event request the same deadline also bounds the wait for the reply.
3. `ops-architecture.md · contract/channel-methods/hook-event` · conventions · fit: fits type 3 · cell `promise` — 300 of 300, members:
   - old: A notification sent id-less by `hook`, no reply, `{ts, event:{kind, data}, transcript?}`; the wrapper re-validates the event and appends it to `events.ndjson` with `source:"hook"`, an invalid event not appended.
   - new, member by member: (a) sent by `hook`; (b) a request answered `null` after the append from a spine or SessionEnd hook; (c) id-less with no reply from an async-tier one; (d) `{ts, event:{kind, data}, transcript?}`; (e) the wrapper re-validates the event and appends it to `events.ndjson` with `source:"hook"`; (f) an invalid event not appended. No old member dropped.
4. `ops-architecture.md · contract/hook-event/notification` · standard-contracts · fit: fits type 3 · cell `promise` — 300 of 300, members:
   - old: Sent id-less with no reply only after the instance, socket-directory and server checks pass; otherwise nothing is sent and the hook fails open. Shape {ts, event:{kind, data}, transcript?}.
   - new, member by member: (a) sent id-less with no reply only by an async-tier hook; (b) a spine-tier or SessionEnd hook sends it as a request answered null; (c) either is sent only after the instance, socket-directory and server checks pass; (d) otherwise nothing is sent and the hook fails open; (e) shape {ts, event:{kind, data}, transcript?}. No old member dropped.
5. `ops-architecture.md · contract/hook-tiers/session-end` · established-decisions · fit: fits type 3 · cell `promise`
   - old: Sync within about 1 s: the channel, else a direct try-lock append of the event, else nothing; `hooks.json` gives it no `timeout` key.
   - new: Sync within about 1 s: the channel, else, only when the frame was never sent, a direct try-lock append of the event, else nothing; `hooks.json` gives it no `timeout` key.
6. `ops-architecture.md · decision/timestamp-field-names` · conventions · fit: fits type 2 · cell `rule` — 288 of 300, members:
   - old: Every instance event, and the `hook.event` frame, carries its own instant in the field `ts`; request frames carry no instant, process-log and detail lines carry `timestamp`, and other instants use `*_at` fields, except the start instant a link record holds.
   - new, member by member: (a) every instance event, and the `hook.event` frame, request or notification, carries its own instant in `ts`; (b) OTHER request frames carry no instant; (c) process-log and detail lines carry `timestamp`; (d) other instants use `*_at` fields; (e) except the start instant a link record holds. No old member dropped. (A founder-verified row, 2026-11-12: its text moves only by the hook.event clause.)
7. `ops-architecture.md · contract/diagnostics-role-files/hook-name` · occupied-resources · fit: fits type 3 · cell `promise` — 299 of 300, members:
   - old: The hook's hook-invoked, hook-decision and parse-rejected lines.
   - new, member by member: (a) the hook's hook-invoked, hook-decision and parse-rejected lines; (b) and its channel-request line; (c) a delivered spine-tier or SessionEnd hook also writes a channel-response line; (d) both carrying the request id as corr; (e) an async-tier hook's channel-request carries no corr and has no channel-response.
8. `ops-architecture.md · decision/sync-hooks-wait-for-the-append` (ADD) · established-decisions · fit: fits type 1
   - name: Spine and SessionEnd hooks wait for the append
   - rule: A spine-tier or SessionEnd hook sends hook.event as a request and waits, inside its one hook deadline, for the wrapper's null reply written after the event line is appended, so sequential spine hooks land in order; an async-tier hook keeps the id-less unanswered notification.
   - why: The CLI does not await the async tier, so a wait there buys no order and adds a way to fail open under load.
9. `ops-security-plan.md · contract/wrapper-channel-methods/hook-event` · threat-model-summary · fit: fits type 3 · cell `promise`
   - old: A notification from the hook to the wrapper; for a SessionStart it may carry the optional transcript param beside the event, which the wrapper re-checks for a session-start line only and drops otherwise.
   - new: Hook to wrapper: a request answered null after the append for Spine and SessionEnd hooks, an id-less notification for Activity hooks; a SessionStart may carry the optional transcript param beside the event, which the wrapper re-checks for a session-start line only and drops otherwise.
10. `ops-security-plan.md · contract/hook-decision-detail/channel-unreachable` · error-handling · fit: fits type 3 · cell `promise`
    - old: hook fails open with this detail when the channel cannot be reached, a replayed or absent snapshot included.
    - new: hook fails open with this detail when the channel cannot be reached, a replayed or absent snapshot included, or when a hook.event reply is a fault, of another shape, or fails to read after the frame.
11. `ops-security-plan.md · contract/hook-decision-detail/deadline` (ADD) · error-handling · fit: fits type 3
    - promise: hook fails open with this detail when a dialog's reply, or a Spine or SessionEnd hook's hook.event request, gets no reply by its deadline; a SessionEnd hook so failed makes no direct append.
12. `ops-security-plan.md · decision/hook-event-request-behind-ipc-controls` (ADD) · threat-model-summary · fit: fits type 1
    - name: hook.event request form mapped to the IPC controls
    - rule: The request form of hook.event, sent by Spine and SessionEnd hooks and answered null after the wrapper's append, sits behind the same IPC controls as the notification: server verified before the frame, peer euid, frame cap and wrapper re-validation.
    - except: Activity hooks keep the id-less notification, which the server still accepts.
13. `ops-test-plan.md · contract/log-event-corr/channel-request` · log-format · fit: fits type 3 · cell `promise`
    - old: corr is the JSON-RPC request id; null for an id-less hook.event notification.
    - new: corr is the JSON-RPC request id, a spine or SessionEnd hook's hook.event request among them; null for an Activity-tier hook's id-less hook.event notification.
14. `ops-test-plan.md · decision/hook-connect-deadline` · 10-quality-gates-coverage-targets · fit: fits type 1 · cell `rule`
    - old: The hook's own connect deadline is 750 ms, below the spine deadline the gate enforces.
    - new: The hook's own connect deadline is 750 ms, below the spine deadline the gate enforces; for a spine or SessionEnd hook it bounds both the connect and the wait for the wrapper's reply after its append, and an Activity-tier hook awaits no reply.
15. `ops-test-plan.md · decision/session-end-direct-append` · unit-test-strategy · fit: fits type 1 · cell `rule`
    - old: A SessionEnd hook whose server check fails appends the session end directly.
    - new: A SessionEnd hook whose server check fails appends the session end directly; one whose hook.event request went out makes no direct append, whether its reply came late, as a fault or in another shape.
16. `ops-obs-plan.md · contract/hook-decision-detail/channel-unreachable` · log-coverage · fit: fits type 3 · cell `promise` — 296 of 300, members:
    - old: Written when the channel cannot be reached, a replayed or absent snapshot included; no frame is sent, the hook fails open and SessionEnd takes its direct append.
    - new, member by member: (a) written when the channel cannot be reached, a replayed or absent snapshot included; (b) no frame is sent, the hook fails open and SessionEnd takes its direct append; (c) a spine or SessionEnd hook whose frame got a fault, a reply of another shape or a failed read fails open with it; (d) and no direct append. No old member dropped.
17. `ops-obs-plan.md · contract/corr-by-event/channel` · log-format-json-schema · fit: fits type 3 · cell `promise`
    - old: corr is the JSON-RPC request id; null for an id-less hook.event notification and on a response to a frame that yielded no id.
    - new: corr is the JSON-RPC request id, a Spine- or SessionEnd-tier hook's hook.event request included; null for an Activity-tier hook's id-less hook.event notification and on a response to a frame that yielded no id.
18. `ops-obs-plan.md · contract/diagnostics-line/corr-on-channel-lines` · trace-context-propagation · fit: fits type 3 · cell `promise`
    - old: On channel lines, corr carries the JSON-RPC id; a notification such as hook.event has no id, so its channel-request has corr null.
    - new: On channel lines, corr carries the JSON-RPC id; a Spine- or SessionEnd-tier hook's hook.event is a request and carries its id, while an Activity-tier hook's hook.event is a notification with no id, so its channel-request has corr null.
19. `ops-obs-plan.md · contract/hook-decision-detail/deadline` (ADD) · log-coverage · fit: fits type 3
    - promise: Written by a spine or SessionEnd hook whose hook.event request went out and got no reply by the hook's 750 ms deadline, beside the dialog hook's own use of it; the hook fails open and writes no SessionEnd direct append.

## Not asked (named beside the card)
- `ops-architecture.md · decision/hook-tier-split-from-agent-contract` — fit not_master type 4 (how deliver is built; the code holds it).
- `ops-test-plan.md · decision/spine-hook-order-at-unit-tier` — fit not_master type 5 (an inventory of two unit tests).
- Rejected at check 2 (one fact, one home): architecture `contract/hook-event/unanswered-request` → security-plan `contract/hook-decision-detail/deadline`; security-plan `decision/session-end-direct-append-only-unsent` → test-plan `decision/session-end-direct-append`; security-plan `decision/hook-wait-by-closed-tier` → architecture `decision/hook-tier-split-from-agent-contract`; obs-plan `decision/hook-event-request-by-tier` → architecture `decision/sync-hooks-wait-for-the-append`.
- No master row states a session-start time or a per-hook figure (the report's perf move 2.11 → 13.2 ms mean, max 23.0 ms): every row states only the budgets — 750 ms (architecture and test-plan `decision/hook-connect-deadline`), 1.0 s (`decision/spine-deadline`, `decision/spine-hook-budget`, `decision/hook-latency-budget`, `decision/perf-gate-spine-deadline`, `decision/spine-deadline-single-source`), 1.5 s (`decision/session-end-budget-never-raised`, `contract/hook-tiers/sync-spine`).

## The answer
- Confirm all 19 (Recommended) — the operator's own word, relayed verbatim by viola-overseer, read back 2026-12-01T11:31:38Z, `inputs#I14` (`relay-1.md`): «Подтверждаю все 19 (Recommended)». He was told what was built in four points, that it is narrower than the morning's telling, that no old member fell out of a bound-shortened cell, and that one edit touches the row he verified on 2026-11-12 by its hook.event clause alone.
