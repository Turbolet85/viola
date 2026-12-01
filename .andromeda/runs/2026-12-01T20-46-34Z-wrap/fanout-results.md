# Fan-out results — 2026-12-01-harness-boot-per-adapter (wrap 2026-12-01T20-46-34Z-wrap)

architecture: add 3 · set 6 · retire 0 · none 0 · ops-architecture.md
security-plan: add 1 · set 2 · retire 0 · none 0 · ops-security-plan.md
design-system: none · ops-design-system.md — the chunk changes no CLI output, wording or element; send-deadline is a log detail and `boot --agent` the test harness's
layout-templates: none · ops-layout-templates.md — no verb, output wording, refusal pair or board column changes
test-plan: add 6 · set 1 · retire 0 · none 1 · ops-test-plan.md
obs-plan: add 1 · set 1 · retire 0 · none 0 · ops-obs-plan.md
a11y-plan: add 1 · set 0 · retire 0 · none 0 · ops-a11y-plan.md

The answer card (Q1): the rows the operator confirmed on the last card (inputs#I8 of 2026-12-01-diagnostics-schema-for-adapters, «Подтверждаю все 14») that change again, per the wrap directive inputs#I5 item 1 — its five named rows, plus three of the same fourteen whose text this chunk moves too (contract/hook-tiers/ordering-spine, decision/spine-hook-loses-event-not-turn, security-plan contract/hook-decision-detail/deadline), the directive's defining clause covering them. The cap (the spine deadline from the hook's start) and the one attempt past it are the overseer's technical answers (inputs#I2), marked so on the card.

ops-architecture.md
decision/hook-frame-send-bound · reject — check 7 by main: «then one attempt that does not wait» reads as an attempt after every cut, where the built write makes it only when it starts past its cap, and a constant name stands in the rule; main's own set in ops-main-architecture.md carries the row
decision/spine-deadline · escalate → Q1 — check 1: a row the operator confirmed on the last card returns to its wording before the exception (inputs#I5 item 1); the answer card · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)»
contract/hook-tiers/sync-spine · escalate → Q1 — check 1: returns to its wording before the exception (inputs#I5 item 1); the answer card · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)»
contract/hook-tiers/ordering-spine · escalate → Q1 — check 1: a row of the last card's fourteen whose clause «checks or frame write run past the deadline still writes its frame» the built cap makes false; the answer card · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)»
decision/spine-hook-loses-event-not-turn · escalate → Q1 — check 1: a row of the last card's fourteen; «always writes its frame» becomes «always attempts», the write cut at its bound; the answer card · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)»
decision/agent-contract-crate-direction · apply — check 1: routine, accurate this-chunk addition: the report's Dependencies bullet names viola-e2e → viola-agent
decision/total-write-bound-own-deadline · reject — check 2: the fact's home is architecture decision/hook-frame-send-bound (its why, ops-main-architecture.2.md)
contract/hook-role-file-order/channel-response-before-hook-decision · reject — check 2: the fact's home is obs-plan contract/hook-line-order/channel-response
contract/hook-decision-detail/send-deadline · reject — check 2: the fact's home is security-plan and obs-plan contract/hook-decision-detail/send-deadline; architecture registers no hook-decision detail word

ops-main-architecture.md
decision/hook-frame-send-bound · escalate → Q1 — check 1: the expected amendment's changed text, as built: a bound on the whole write, the cap on the event path, one non-waiting attempt past it (inputs#I5 items 1–2); the answer card · word: the cap and the one attempt relayed by the driving overseer, inputs#I2 · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)»

ops-main-architecture.2.md
decision/hook-frame-send-bound · escalate → Q1 — check 6: the plan's disproved one-write claim disposed as the row's why, the 16 KiB named as mechanism (inputs#I5 item 2); the answer card · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)»

ops-security-plan.md
contract/hook-decision-detail/send-deadline · reject — check 7 by main: the spine cap stated for every tier, where a dialog's write has none, and the cap's arithmetic restated beside the architecture row's; main's own set in ops-main-security-plan.md carries the row
contract/hook-decision-detail/deadline · escalate → Q1 — check 1: a row of the last card's fourteen; «always written … only the reply wait being bounded» becomes «always attempted … its write held to the send bound»; the answer card · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)»
decision/hook-frame-write-total-bound · reject — check 2: the fact's home is architecture decision/hook-frame-send-bound

ops-main-security-plan.md
contract/hook-decision-detail/send-deadline · escalate → Q1 — check 1: changed text named by the wrap directive (inputs#I5 item 1): the whole-write bound and the async tier among its writers; the answer card · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)»

ops-obs-plan.md
contract/hook-decision-detail/send-deadline · escalate → Q1 — check 1: changed text named by the wrap directive (inputs#I5 item 1): a spine, dialog or async-tier hook, a bound on the whole write; the answer card · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 9 (Recommended)»
contract/hook-line-order/channel-response · apply — check 1: routine, accurate this-chunk addition: the fold's order (the report's Symbols / APIs, `request_until`'s reply thread) as built and measured; no master row states the order of a hook's channel-response and hook-decision lines (the close's Sweep reach, by search)

ops-test-plan.md
decision/harness-boot-creates-stamps-and-starts · apply — check 5: the expected amendment, the stamp step the booted adapter's (the report's Harness / gate surface)
contract/harness-boot/agent · apply — check 5: the expected amendment's `boot --agent` row (the report's Symbols / APIs and Outcome)
contract/session-json/agent · apply — check 5: the expected amendment's session-record `agent` row (the report's Schema / config)
decision/agent-stand-in-census · reject — check 7: stands as decision/harness-scoped-path; main sets that row's rule (ops-main-test-plan.md), the census its guard in the code
decision/readiness-and-status-per-agent-kind · reject — check 7: not_master type 4 — the basis only retells how the harness derives readiness and status per kind, which the harness code holds
decision/hook-frame-bound-asserted-two-ways · apply — check 1: routine, accurate this-chunk addition (the report's Coverage of new surfaces and Outcome)
contract/hook-line-order/channel-response · reject — check 2: the fact's home is obs-plan contract/hook-line-order/channel-response

ops-main-test-plan.md
decision/harness-scoped-path · apply — check 5: the expected amendment's stand-in census, landed as the row fit names (the report's Harness / gate surface: the stand-ins planted per kind)

ops-a11y-plan.md
decision/hook-frame-write-bound · reject — check 2: the fact's home is architecture decision/hook-frame-send-bound; a hook's write bound is no cognitive-accessibility decision

ops-main-architecture.3.md
decision/hook-connect-deadline · escalate → Q2 — check 2 (the cascade's sweep of the amended claim): a row of the last card's fourteen still saying the hook «always writes its hook.event frame», the claim card rows 6 and 8 moved; missed by the card, put to the operator on its own · resolved: apply (Q2) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I7: «Подтверждаю обе (Recommended)»

ops-main-obs-plan.md
contract/hook-decision-detail/deadline · escalate → Q2 — check 2 (the cascade's sweep of the amended claim): a row of the last card's fourteen still saying «the frame is written whatever the deadline left, which bounds only the reply wait», the claim card row 8 moved in security-plan; missed by the card, put to the operator on its own · resolved: apply (Q2) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I7: «Подтверждаю обе (Recommended)»
