# Answer card — Q1 — 2026-12-01-harness-boot-per-adapter (wrap 2026-12-01T20-46-34Z-wrap)

## The answers it rests on
- The operator's two answers of the last chunk (2026-12-01-diagnostics-schema-for-adapters), standing per the wrap
  directive inputs#I5 item 1: «Всегда отправлять» (a connected hook always sends its frame) and «500 мс, новое слово»
  (a 500 ms send bound with its own detail word, send-deadline).
- The overseer's technical answers, the chunk's inputs (inputs#I2), NOT the operator's own word: the cap — the frame
  write on the event path ends at the spine deadline from the hook's start if that comes before 500 ms from the
  write's start — and the one attempt — a write starting past that cap makes one attempt that does not wait.
- The rows below are the fourteen he confirmed on the last card (inputs#I8 there, «Подтверждаю все 14») that this
  chunk changes again: the five the directive names, and three more of the same fourteen
  (contract/hook-tiers/ordering-spine, decision/spine-hook-loses-event-not-turn, security-plan
  contract/hook-decision-detail/deadline) whose text the built cap makes false too.

## The operations (9)
1. ops-architecture.md · decision/spine-deadline · area established-decisions · fit: fits type 1 — `except` RETURNS to
   its text before the exception.
   - before the exception: (no `except` cell)
   - now: «A frame write that a wrapper reads slowly but steadily is bounded per blocked send, not in total, so such a hook can run past the deadline.»
   - new: (no `except` cell) — the rest of the row unchanged: «Every ordering-spine hook finishes within one built-in spine deadline of 1 s, the same for every event.» · guard: the perf gate (test-plan §10)
2. ops-architecture.md · contract/hook-tiers/sync-spine · area established-decisions · fit: fits type 3 — RETURNS to
   its text before the exception.
   - before the exception: «SessionStart, UserPromptSubmit, Stop and StopFailure run synchronously with no reply body within viola's spine deadline; SessionEnd inside its 1.5 s budget, never raised.»
   - now: «SessionStart, UserPromptSubmit, Stop and StopFailure run synchronously with no reply body within viola's spine deadline, a frame write a slow wrapper holds past it excepted; SessionEnd inside its 1.5 s budget, never raised.»
   - new: «SessionStart, UserPromptSubmit, Stop and StopFailure run synchronously with no reply body within viola's spine deadline; SessionEnd inside its 1.5 s budget, never raised.» — byte-equal to before the exception
3. ops-main-architecture.md · decision/hook-frame-send-bound · `rule` · area established-decisions · fit: fits type 1
   - now: «A hook's frame write to its wrapper runs under a 500 ms send timeout, kept below the spine deadline, that cuts each blocked send moving no byte, never the write in total; a cut write fails open with the send-deadline detail and makes no direct append.»
   - new: «A hook's frame write to its wrapper is bounded as a whole: it ends 500 ms after it starts or, on the event path, at the spine deadline from the hook's start, whichever comes first; a write that starts past that cap makes one attempt that does not wait; a cut write fails open with send-deadline.»
   - bounds: the whole write (500 ms, and the cap on the event path — the cap the overseer's, inputs#I2); one attempt past the cap (the overseer's, inputs#I2). A dialog hook's write has no cap: 500 ms alone.
4. ops-main-architecture.2.md · decision/hook-frame-send-bound · `why` (new cell) · fit: fits type 4
   - now: (no `why` cell)
   - new: «A send timeout cuts only one blocked send and Linux re-arms it per buffer allocation, so the write keeps a deadline of its own and hands the socket at most 16 KiB per waiting attempt.» — the 16 KiB as mechanism, in the reason, not as a promise
5. ops-architecture.md · contract/hook-tiers/ordering-spine · area established-decisions · fit: fits type 3
   - now: «… within viola's spine deadline, below the 5 s `timeout` they get in `hooks.json`; a hook whose checks or frame write run past the deadline still writes its frame once connected.»
   - new: «… within viola's spine deadline, below the 5 s `timeout` they get in `hooks.json`; a hook whose checks run past the deadline still attempts its frame once connected, in one attempt that does not wait.»
6. ops-architecture.md · decision/spine-hook-loses-event-not-turn · area established-decisions · fit: fits type 1
   - now: «A spine hook that cannot reach its endpoint within the deadline, or whose frame write is cut at the send bound, records the failure in `diagnostics/` and exits 0, so the event is lost; a connected hook always writes its frame, and a reply missing at the deadline reads sent, no reply.»
   - new: «… so the event is lost; a connected hook always attempts its frame, and a reply missing at the deadline reads sent, no reply.» (only «writes» → «attempts»)
7. ops-main-security-plan.md · contract/hook-decision-detail/send-deadline · area error-handling · fit: fits type 3
   - now: «hook fails open with this detail, silent and exit 0, when once connected its frame write is cut at the 500 ms send bound, each blocked send that moves no byte; no direct append is made, and a SessionEnd never reaches it, its frame being too small to block.»
   - new: «hook fails open with this detail, silent and exit 0, when a spine, dialog or async-tier hook's frame write, once connected, is cut at its bound on the whole write; no direct append is made, and a SessionEnd never reaches it, its frame too small to block.»
8. ops-security-plan.md · contract/hook-decision-detail/deadline · area error-handling · fit: fits type 3
   - now: «… once connected the frame is always written, even past the hook's budget, only the reply wait being bounded; a SessionEnd hook so failed makes no direct append.»
   - new: «… once connected the frame is always attempted, even past the hook's budget, its write held to the send bound; a SessionEnd hook so failed makes no direct append.»
9. ops-obs-plan.md · contract/hook-decision-detail/send-deadline · area log-coverage · fit: fits type 3
   - now: «Written by a spine or dialog hook whose frame write is cut at the send bound; the hook fails open and makes no direct append; a SessionEnd hook never reaches it, its frame too small to block on an unread connection.»
   - new: «Written by a spine, dialog or async-tier hook whose frame write is cut at the send bound, a bound on the whole write; the hook fails open and makes no direct append; a SessionEnd hook never reaches it, its frame too small to block on an unread connection.»

Not on the card, landed as routine this wrap: architecture decision/agent-contract-crate-direction (viola-e2e among the
dependents); obs-plan contract/hook-line-order/channel-response (new); test-plan
decision/harness-boot-creates-stamps-and-starts, decision/harness-scoped-path, contract/harness-boot/agent,
contract/session-json/agent, decision/hook-frame-bound-asserted-two-ways (new).

## The answer
Confirmed all 9 (Recommended) — the operator's own word, relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)».
