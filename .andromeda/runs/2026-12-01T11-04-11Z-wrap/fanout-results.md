# Fan-out results — 2026-12-01-hook-delivery-waits-for-the-append (wrap run 2026-12-01T11-04-11Z-wrap)

architecture: add 3 · set 7 · retire 0 · none 1 · ops-architecture.md
security-plan: add 4 · set 2 · retire 0 · none 0 · ops-security-plan.md
design-system: no proposer
layout-templates: no proposer
test-plan: add 1 · set 3 · retire 0 · none 0 · ops-test-plan.md
obs-plan: add 2 · set 3 · retire 0 · none 0 · ops-obs-plan.md
a11y-plan: none · ops-a11y-plan.md — reason: the chunk changes only the hook's delivery of hook.event and reuses the deadline detail; no a11y-facing output; the pickers' rows stay true.

ops-architecture.md
decision/hand-rolled-json-rpc-over-ndjson · escalate → Q1 — check 1: boundary widening (a reply crosses back to the hook) the operator answered himself, OF-4 inputs#I1; answer card; check 5: the plan's expected amendment · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/hook-connect-deadline · escalate → Q1 — check 1: the widening's answer card (the 750 ms now bounds the reply too); check 5: expected amendment · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
contract/channel-methods/hook-event · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
contract/hook-event/notification · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
contract/hook-tiers/session-end · escalate → Q1 — check 1: the widening's answer card (the SessionEnd direct append only for an unsent frame) · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/timestamp-field-names · escalate → Q1 — check 1: the widening's answer card (hook.event is now also a request frame carrying ts) · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
contract/diagnostics-role-files/hook-name · escalate → Q1 — check 1: the widening's answer card (the client channel-response line, corr) — the report's Counts moved · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/sync-hooks-wait-for-the-append · escalate → Q1 — check 1: the widening's answer card; the decision itself, as built (spine and SessionEnd wait; the async tier keeps the notification, the overseer's technical word inputs#I9 arm B) · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/hook-tier-split-from-agent-contract · reject — check 7: not_master type 4 — which enum one function reads to split hook delivery by tier is how deliver is built, no reason stated; the code holds it; escalated (Q1), not asked
contract/hook-event/unanswered-request · reject — check 2: the fact's home is security-plan contract/hook-decision-detail/deadline (and the channel-unreachable set beside it, security-plan and obs-plan)

ops-security-plan.md
contract/wrapper-channel-methods/hook-event · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
contract/hook-decision-detail/channel-unreachable · escalate → Q1 — check 1: the widening's answer card (the -32603 reply fails open channel-unreachable) · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
contract/hook-decision-detail/deadline · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment (a row for the spine deadline detail) · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/session-end-direct-append-only-unsent · reject — check 2: the fact's home is test-plan decision/session-end-direct-append
decision/hook-event-request-behind-ipc-controls · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment (the request form mapped to the IPC controls) · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/hook-wait-by-closed-tier · reject — check 2: the fact's home is architecture decision/hook-tier-split-from-agent-contract

ops-test-plan.md
contract/log-event-corr/channel-request · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/hook-connect-deadline · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/session-end-direct-append · escalate → Q1 — check 1: the widening's answer card (the direct append only for an unsent frame) · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/spine-hook-order-at-unit-tier · reject — check 7: not_master type 5 — the rule retells two unit tests and their stubs, an inventory the code holds; escalated (Q1), not asked

ops-obs-plan.md
contract/hook-decision-detail/channel-unreachable · escalate → Q1 — check 1: the widening's answer card (the -32603 reply fails open channel-unreachable) · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
contract/corr-by-event/channel · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
contract/diagnostics-line/corr-on-channel-lines · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
contract/hook-decision-detail/deadline · escalate → Q1 — check 1: the widening's answer card; check 5: expected amendment (a row for the spine deadline detail) · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I14: «Подтверждаю все 19 (Recommended)»
decision/hook-event-request-by-tier · reject — check 2: the fact's home is architecture decision/sync-hooks-wait-for-the-append
