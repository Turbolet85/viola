# Answer card — 2026-12-01-diagnostics-schema-for-adapters (wrap 2026-12-01T17-41-54Z-wrap)

## Q1 — the rows that land on the operator's own two answers

His answers, as recorded:
- fork 2 — «Всегда отправлять (Recommended)», option A: once connected, a spine hook always writes its `hook.event`
  frame; only the wait for the wrapper's reply stays bounded; `deadline` then means «sent, no reply» (inputs#I2, the
  plan's Goal «The folded red, mended at its cause»).
- fork 4 — «500 мс, новое слово (Recommended)»: a bound on the frame write, a cut-off write under its own detail word
  `send-deadline` (inputs#I4).

What was built is narrower than what he was told for fork 4 (inputs#I7 item 2): he was told «500 ms from the write's
start». Built: `SEND_DEADLINE` (500 ms) is the socket's send timeout — each blocked `send` that moves no byte is cut at
500 ms; a wrapper that reads slowly but steadily can hold the write past 500 ms in total. The rows below say the built
bound, never «from the write's start». The total bound (500 ms in TOTAL from the write's start, with a slow-steady-reader
case red on today's tree) is OWED as a carry on «Harness boot per adapter».

Every operation below fit judged `fits`. No cell below was shortened to its bound: each new value keeps every member of
the old one, save where a member is struck as false (named under it).

1. ops-architecture.md · decision/hook-connect-deadline · established-decisions · fit: fits type 1 — fork 2
   - OLD rule: The connect deadline a hook passes to the channel client is 750 ms, kept below the spine deadline; for a hook.event request the same deadline also bounds the wait for the reply.
   - NEW rule: The connect deadline a hook passes to the channel client is 750 ms, kept below the spine deadline; once connected, the hook always writes its hook.event frame, and the same deadline bounds only the wait for the reply.
2. ops-architecture.md · decision/spine-hook-loses-event-not-turn · established-decisions · fit: fits type 1 — forks 2, 4
   - OLD rule: A spine hook that cannot reach or write the endpoint within the deadline records the failure in `diagnostics/` and exits 0, so the event is lost.
   - NEW rule: A spine hook that cannot reach its endpoint within the deadline, or whose frame write is cut at the send bound, records the failure in `diagnostics/` and exits 0, so the event is lost; a connected hook always writes its frame, and a reply missing at the deadline reads sent, no reply.
   - struck: «or write … within the deadline» (a connected hook now always writes; the write's cut is the send bound).
3. ops-architecture.md · decision/sync-hooks-wait-for-the-append · established-decisions · fit: fits type 1 — fork 2
   - OLD rule: A spine-tier or SessionEnd hook sends hook.event as a request and waits, inside its one hook deadline, for the wrapper's null reply written after the event line is appended, so sequential spine hooks land in order; an async-tier hook keeps the id-less unanswered notification.
   - NEW rule: A spine-tier or SessionEnd hook writes hook.event as a request once connected and waits, inside its one hook deadline, for the wrapper's null reply written after the event line is appended, so sequential spine hooks land in order; an async-tier hook keeps the id-less unanswered notification.
4. ops-architecture.md · contract/hook-tiers/ordering-spine · established-decisions · fit: fits type 3 — fork 2
   - OLD promise: SessionStart, UserPromptSubmit, Stop and StopFailure each write their `hook.event` and exit 0 within viola's spine deadline, below the 5 s `timeout` they get in `hooks.json`.
   - NEW promise: SessionStart, UserPromptSubmit, Stop and StopFailure each write their `hook.event` and exit 0 within viola's spine deadline, below the 5 s `timeout` they get in `hooks.json`; a hook whose checks or frame write run past the deadline still writes its frame once connected.
5. ops-architecture.md · decision/spine-deadline · established-decisions · fit: fits type 2 — fork 4 as built
   - OLD except: (none) — rule «Every ordering-spine hook finishes within one built-in spine deadline of 1 s, the same for every event.» unchanged
   - NEW except: A frame write that a wrapper reads slowly but steadily is bounded per blocked send, not in total, so such a hook can run past the deadline.
6. ops-architecture.md · contract/hook-tiers/sync-spine · established-decisions · fit: fits type 3 — fork 4 as built
   - OLD promise: SessionStart, UserPromptSubmit, Stop and StopFailure run synchronously with no reply body within viola's spine deadline; SessionEnd inside its 1.5 s budget, never raised.
   - NEW promise: SessionStart, UserPromptSubmit, Stop and StopFailure run synchronously with no reply body within viola's spine deadline, a frame write a slow wrapper holds past it excepted; SessionEnd inside its 1.5 s budget, never raised.
7. ops-architecture.md · contract/hook-tiers/session-end · established-decisions · fit: fits type 3 — fork 4 (inputs#I7 item 3)
   - OLD promise: Sync within about 1 s: the channel, else, only when the frame was never sent, a direct try-lock append of the event, else nothing; `hooks.json` gives it no `timeout` key.
   - NEW promise: Sync within about 1 s: the channel, else, only when the frame was never sent, a direct try-lock append of the event, else nothing; its frame never blocks on the write, so it fails open as deadline or channel-unreachable, never send-deadline; `hooks.json` gives it no `timeout` key.
8. ops-architecture.md · decision/hook-frame-send-bound · established-decisions · fit: fits type 1 — fork 4 (NEW ROW)
   - name: Hook frame write under a send bound
   - rule: A hook's frame write to its wrapper runs under a 500 ms send timeout, kept below the spine deadline, that cuts each blocked send moving no byte, never the write in total; a cut write fails open with the send-deadline detail and makes no direct append.
   - guard: send_deadline_is_below_the_spine_deadline
9. ops-security-plan.md · contract/hook-decision-detail/deadline · error-handling · fit: fits type 3 — fork 2
   - OLD promise: hook fails open with this detail when a dialog's reply, or a Spine or SessionEnd hook's hook.event request, gets no reply by its deadline; a SessionEnd hook so failed makes no direct append.
   - NEW promise: hook fails open with this detail when a dialog's reply, or a Spine or SessionEnd hook's hook.event request, gets no reply by its deadline: once connected the frame is always written, even past the hook's budget, only the reply wait being bounded; a SessionEnd hook so failed makes no direct append.
10. ops-security-plan.md · contract/hook-decision-detail/send-deadline · error-handling · fit: fits type 3 — fork 4 (NEW ROW)
   - promise: hook fails open with this detail, silent and exit 0, when once connected its frame write is cut at the 500 ms send bound, each blocked send that moves no byte; no direct append is made, and a SessionEnd never reaches it, its frame being too small to block.
11. ops-test-plan.md · decision/hook-connect-deadline · 10-quality-gates-coverage-targets · fit: fits type 1 — fork 2
   - OLD rule: The hook's own connect deadline is 750 ms, below the spine deadline the gate enforces; for a spine or SessionEnd hook it bounds both the connect and the wait for the wrapper's reply after its append, and an Activity-tier hook awaits no reply.
   - NEW rule: The hook's own connect deadline is 750 ms, below the spine deadline the gate enforces; for a spine or SessionEnd hook it bounds the connect and the wait for the wrapper's reply after its append, not its frame's write, always made once connected; an Activity-tier hook awaits no reply.
12. ops-obs-plan.md · contract/hook-decision-detail/fail-open-codes · log-coverage · fit: fits type 3 — fork 4, with the fold of the unwritten pair (the overseer's technical answer)
   - OLD promise: oversize-stdin, malformed-json, channel-unreachable, server-verify-failed, socket-dir-refused, deadline; no hook arm writes strict-modes-failed or unverified-cli.
   - NEW promise: oversize-stdin, malformed-json, channel-unreachable, server-verify-failed, socket-dir-refused, deadline, send-deadline.
   - struck: «no hook arm writes strict-modes-failed or unverified-cli» (the two words left the schema's hook-decision enum).
13. ops-obs-plan.md · contract/hook-decision-detail/deadline · log-coverage · fit: fits type 3 — fork 2
   - OLD promise: Written by a spine or SessionEnd hook whose hook.event request went out and got no reply by the hook's 750 ms deadline, beside the dialog hook's own use of it; the hook fails open and writes no SessionEnd direct append.
   - NEW promise: Written by a spine or SessionEnd hook whose hook.event frame went out and got no reply by the hook's 750 ms deadline, beside the dialog hook's own use; once connected the frame is written whatever the deadline left, which bounds only the reply wait; the hook fails open, no SessionEnd direct append.
14. ops-obs-plan.md · contract/hook-decision-detail/send-deadline · log-coverage · fit: fits type 3 — fork 4 (NEW ROW)
   - promise: Written by a spine or dialog hook whose frame write is cut at the send bound; the hook fails open and makes no direct append; a SessionEnd hook never reaches it, its frame too small to block on an unread connection.

Rejected before the question (fit `not_master`, escalated, not asked):
- ops-test-plan.md · decision/hook-deadline-timing — not_master type 4 (the write bound's mechanism) → main's shorter set, Q2
- ops-test-plan.md · contract/viola-hook/deadline — not_master type 4 (the write bound's mechanism) → main's shorter set, Q2
- ops-test-plan.md · decision/session-end-direct-append — not_master type 4 (a consequence of construction); the standing row stays true (a request that went out makes no direct append)

## Q2 — two test-plan rows the slow-reader gap makes false

Main's shorter sets (`ops-main-test-plan.md`), fit wave 2 read each `not_master` type 9 — «the gap is the route's carry,
owed to «Harness boot per adapter»»:
1. test-plan · contract/viola-hook/deadline · 1-test-scope-summary · fit: not_master type 9
   - OLD promise: Spine hooks finish within the spine deadline, and SessionEnd within about 1 s.
   - NEW promise: Spine hooks finish within the spine deadline, and SessionEnd within about 1 s, save a hook whose frame a slowly reading wrapper holds past it.
2. test-plan · decision/hook-deadline-timing · 1-test-scope-summary · fit: not_master type 9
   - OLD except: (none) — rule «Spine hooks exit within the spine deadline, SessionEnd within about one second, and heartbeat staleness flips at more than five seconds, each held by a timing assertion.» unchanged
   - NEW except: A hook whose frame a slowly reading wrapper holds past the deadline.
Options: (A) leave both rows as they stand until the carry's total bound makes them true again — the exception stands
in architecture decision/spine-deadline (Q1 item 5) and on the route (Recommended); (B) land both shorter sets as his
own exception against fit.

## Answers
Relayed verbatim (inputs#I8, `../additional/viola-overseer/relay-diag-schema-wrap-card.md`, written 2026-12-01T18:15:14Z):

- **Q1 — the operator's own word** (the overseer's question dialog, read back 2026-12-01T18:15:14Z): «Подтверждаю все 14
  (Recommended)». He was shown the fourteen by number: rows 1–4, 9, 11, 13 as his first answer; row 12's added word
  and struck clause; rows 5, 6, 7, 8, 10, 14 as his second answer AS BUILT — the bound on each blocked send, not on
  the write in total — with rows 5 and 6 named as the exception a slowly read frame makes, and told that the total
  bound is carried to the next chunk and rows 5, 6, 8, 10 are then amended again on a new card.
- **Q2 — the driving overseer's technical answer: (A).** Both test-plan rows stay as they stand; the exception stands
  in architecture `decision/spine-deadline` and on the route's carry. Nothing lands against fit.
