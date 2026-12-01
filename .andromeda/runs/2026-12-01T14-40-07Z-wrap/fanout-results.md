# Fan-out results — 2026-12-01-launch-profile-per-adapter

architecture: add 1 · set 5 · retire 0 · none 0 · ops-architecture.md
security-plan: add 2 · set 3 · retire 0 · none 1 · ops-security-plan.md
design-system: none · ops-design-system.md — reason: the chunk changes no design-system row (no new UI; the parse_model message is clap usage text no row states)
layout-templates: add 0 · set 1 · retire 0 · none 0 · ops-layout-templates.md
test-plan: add 4 · set 2 · retire 0 · none 0 · ops-test-plan.md
obs-plan: add 1 · set 1 · retire 0 · none 0 · ops-obs-plan.md
a11y-plan: none · ops-a11y-plan.md — reason: no interactive surface; the code-word row's class is not the model word's

Q1 — the answer card (rul-bznresq5): the operator's own answers — fork C «Разрешаю (Recommended)» (the model word grows by / and :, inputs#I2), fork B «Все CLAUDE* (Recommended)» (the every-adapter floor is every inherited CLAUDE* name, inputs#I2), the keep-list fork «Только для claude (Recommended)» (claude_env_keep is Claude's own, inputs#I3).

ops-architecture.md
contract/model-word/format · escalate → Q1 — check 1: boundary widening (rul-r74hshif) the operator answered himself at fork C (rul-bznresq5); expected amendment 1 · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»
contract/child-argv/launch-pair · apply — check 5: expected amendment 3 (the pair after --plugin-dir only for an adapter that declares flags); report Symbols / APIs, child_launch; narrows, no widening
decision/default-launch-pair · apply — check 5: expected amendment 3 (DEFAULT_PAIR the Claude adapter's declared default); report Symbols / APIs, LaunchFlags
decision/claude-env-stripped-from-child · escalate → Q1 — check 1: the keep list a claude child's alone, the operator's own keep-list answer (rul-bznresq5); expected amendment 4 · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»
decision/child-env-claude-strip · escalate → Q1 — check 1: the every-adapter CLAUDE* floor and the keep list Claude's own, the operator's own fork B and keep-list answers (rul-bznresq5); expected amendment 4 · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»
decision/adapter-declares-launch-flags · reject — check 7: not_master type 4 — the basis retells how the trait's launch-flags method and its unreachable refusal are built, no reason or trade; the code holds it (architecture-fit.w2.md); the refusal's two arms stand in test-plan decision/no-flags-adapter-refused-at-unit-tier and layout-templates contract/run-revive-start-json/internal-error

ops-security-plan.md
decision/model-word-class · reject — check 2: the fact's home is architecture contract/model-word/format; this master's row for the class is decision/launch-flags-checked, set in ops-main-security-plan.md within its bound
decision/launch-pair-argv-crossing · apply — check 5: expected amendment 3's crossing (the pair crosses only for an adapter that declares flags); narrows, no widening
decision/r8-claude-env-strip · escalate → Q1 — check 1: the every-adapter floor and the keep list Claude's own, the operator's own fork B and keep-list answers (rul-bznresq5); expected amendment 4 · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»
contract/config-json/claude-env-keep · escalate → Q1 — check 1: the keep list Claude's own, the operator's own keep-list answer (rul-bznresq5); expected amendment 5 · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»
decision/no-launch-flags-adapter-refused · reject — check 2: the fact's home is test-plan decision/no-flags-adapter-refused-at-unit-tier (the start's internal-error and the switch's -32603), the start's code cause in layout-templates contract/run-revive-start-json/internal-error

ops-main-security-plan.md
decision/launch-flags-checked · escalate → Q1 — check 5: expected amendment 2, raised by main (the proposer added a row instead, the cell bound 300 against 309 chars written whole); check 1: boundary widening the operator answered himself at fork C (rul-bznresq5) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»

ops-test-plan.md
decision/r8-claude-env-strip · escalate → Q1 — check 1: the keep list a claude child's alone, the operator's own keep-list answer (rul-bznresq5); expected amendment 4 · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»
decision/child-env-strip · escalate → Q1 — check 1: the keep list a claude child's alone, the operator's own keep-list answer (rul-bznresq5) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»
contract/model-word/format · reject — check 2: the fact's home is architecture contract/model-word/format
contract/child-argv/model-word · reject — check 2: the fact's home is security-plan decision/launch-pair-argv-crossing (one argv element per word); the witnesses stand in the report and v3-06's ref
decision/claude-floor-witnessed-at-unit-tier · escalate → Q1 — check 1: restates the every-adapter floor and the Claude-only keep list (rul-bznresq5); the unit tier the operator's directive (inputs#I5, item 1) · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»
decision/no-flags-adapter-refused-at-unit-tier · apply — check 1: no rule; the operator's recorded direction settles it (the no-flags arm witnessed at the unit tier) · word: the operator's wrap directive, inputs#I5

ops-obs-plan.md
decision/claude-env-strip · escalate → Q1 — check 1: the every-adapter floor and the keep list Claude's own, the operator's own fork B and keep-list answers (rul-bznresq5); expected amendment 4 · resolved: apply (Q1) — relayed verbatim by the driving overseer, 2026-12-01, inputs#I6: «Подтверждаю все 10 (Recommended)»
decision/no-flags-adapter-refused-internal-error · reject — check 2: the fact's home is test-plan decision/no-flags-adapter-refused-at-unit-tier (the start's internal-error and the switch's -32603), the start's code cause in layout-templates contract/run-revive-start-json/internal-error

ops-layout-templates.md
contract/run-revive-start-json/internal-error · apply — check 1: no rule; the operator's recorded direction settles it (the existing internal-error carries the no-flags refusal at a start) · word: the operator's wrap directive, inputs#I5
