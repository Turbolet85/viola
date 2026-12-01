# Fan-out results — 2026-12-01-diagnostics-schema-for-adapters (wrap 2026-12-01T17-41-54Z-wrap)

architecture: add 2 · set 8 · retire 0 · none 0 · ops-architecture.md
security-plan: add 1 · set 1 · retire 0 · none 1 · ops-security-plan.md
test-plan: add 2 · set 4 · retire 0 · none 2 · ops-test-plan.md
obs-plan: add 2 · set 6 · retire 0 · none 1 · ops-obs-plan.md
a11y-plan: add 2 · set 0 · retire 0 · none 0 · ops-a11y-plan.md
design-system: none · ops-design-system.md — The chunk changes only the hook's channel write bound, its diagnostics detail word and the diag-line schema's closed lists; no design-system row is made false.
layout-templates: none · ops-layout-templates.md — The chunk changes no CLI output wording and adds no user-facing surface.

Q1 — the answer card of the operator's own two answers (inputs#I2 fork 2 «Всегда отправлять (Recommended)», inputs#I4 fork 4 «500 мс, новое слово (Recommended)»); the rows stand in the built words of inputs#I7 item 2 (each blocked send that moves no byte cut at 500 ms, no total bound).

ops-architecture.md
decision/hook-connect-deadline · escalate → Q1 — check 1: rests on fork 2 (the frame always written once connected, the deadline bounds the reply alone); the operator's own answer, shown on his card (inputs#I7 item 1) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
decision/spine-hook-loses-event-not-turn · escalate → Q1 — check 1: rests on forks 2 and 4 (a connected hook always writes; a cut write under its own word) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
decision/sync-hooks-wait-for-the-append · escalate → Q1 — check 1: rests on fork 2 (the frame written before the bounded wait) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
contract/hook-tiers/ordering-spine · escalate → Q1 — check 1: rests on fork 2 (a start whose checks or write run past the deadline still writes) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
decision/spine-deadline · escalate → Q1 — check 1: rests on fork 4 as built (the write bounded per blocked send, not in total; the total bound owed to «Harness boot per adapter», inputs#I7 item 2) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
contract/hook-tiers/sync-spine · escalate → Q1 — check 1: rests on fork 4 as built (a write a slow wrapper holds runs past the spine deadline) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
contract/hook-tiers/session-end · escalate → Q1 — check 1: rests on fork 4 (a SessionEnd reaches deadline or channel-unreachable, never send-deadline; inputs#I7 item 3) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
contract/diag-line/format · apply — check 5: the schema's process, parser and hook-decision detail enums held equal to the emitted literals (report Schema / config; the fold of the unwritten pair) · word: delegate the driving overseer, 2026-12-01, inputs#I7
decision/hook-frame-send-bound · escalate → Q1 — check 1: rests on fork 4 (the 500 ms send bound, its own word send-deadline), in the built words; the home of the send-bound decision (check 2) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
contract/hook-decision-detail/send-deadline · reject — check 2: the fact's home is obs-plan contract/hook-decision-detail/send-deadline (the detail-word family's rows stand in obs-plan and security-plan, the plan's expected amendments)

ops-security-plan.md
contract/hook-decision-detail/deadline · escalate → Q1 — check 1: rests on fork 2 (deadline = sent, no reply) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
contract/hook-decision-detail/send-deadline · escalate → Q1 — check 1: rests on fork 4 (the cut write's own word), the plan's expected amendment for security-plan §Error Handling · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»

ops-test-plan.md
decision/hook-connect-deadline · escalate → Q1 — check 1: rests on fork 2 (the deadline bounds the connect and the reply wait, not the write) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
decision/hook-deadline-timing · reject — check 7: not_master type 4 — the exception retells how the write bound is built; escalated (Q1), not asked — main's shorter set, ops-main-test-plan.md
contract/viola-hook/deadline · reject — check 7: not_master type 4 — the value lengthens the promise with the write bound's mechanism; escalated (Q1), not asked — main's shorter set, ops-main-test-plan.md
decision/session-end-direct-append · reject — check 7: not_master type 4 — a consequence of construction with no choice stated; escalated (Q1), not asked — the standing row stays true; which arm a SessionEnd reaches stands in architecture contract/hook-tiers/session-end and the send-deadline rows
decision/channel-send-deadline · reject — check 2: the fact's home is architecture decision/hook-frame-send-bound
decision/diag-schema-enums-held-to-literals · reject — check 2: the fact's home is obs-plan decision/diag-schema-matches-event-enum

ops-obs-plan.md
decision/diag-schema-matches-event-enum · apply — check 5: the plan's expected amendment (grows to process and parser, names the hook-decision detail enum); report Schema / config · word: operator, 2026-12-01, inputs#I6
contract/hook-decision-detail/fail-open-codes · escalate → Q1 — check 1: rests on fork 4 (send-deadline gained) beside the fold of the unwritten pair · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
contract/hook-decision-detail/deadline · escalate → Q1 — check 1: rests on fork 2 (deadline = sent, no reply) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
decision/unemittable-schema-words-removed · apply — check 5: the plan's Decisions Log entries (a schema word enters only with its emitter: the viola emit role, its parser word, emitted-kind words) · word: operator, 2026-12-01, inputs#I6
contract/parse-rejected-detail/control-character · apply — check 5: the plan's expected amendment (paste-text left the parser enum); report Retired
contract/dialog-spans/span-chain · reject — check 7: not_master type 4 — which thread writes and which reads is the code's — main's shorter set, ops-main-obs-plan.md
contract/hook-decision-detail/send-deadline · escalate → Q1 — check 1: rests on fork 4 (the cut write's own word), the plan's expected amendment for obs-plan §6 · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I8: «Подтверждаю все 14 (Recommended)»
decision/hook-frame-write-send-bound · reject — check 2: the fact's home is architecture decision/hook-frame-send-bound

ops-a11y-plan.md
decision/hook-send-bound · reject — check 2: the fact's home is architecture decision/hook-frame-send-bound
contract/hook-call/send-deadline · reject — check 2: the fact's home is security-plan contract/hook-decision-detail/send-deadline

ops-main-obs-plan.md
contract/dialog-spans/span-chain · apply — check 1: the standing promise's «on a thread of its own» is false (report Symbols / APIs: request_until carries channel.request on the calling thread); the shorter promise drops the claim

ops-main-test-plan.md
contract/viola-hook/deadline · escalate → Q2 — check 7: not_master type 9 (the slow-reader gap is the route's carry); the standing promise false for a hook a slowly reading wrapper holds — leave it until the carry, or his exception · resolved: reject (Q2)
decision/hook-deadline-timing · escalate → Q2 — check 7: not_master type 9 (the same gap); the standing rule false for the same hook · resolved: reject (Q2)
