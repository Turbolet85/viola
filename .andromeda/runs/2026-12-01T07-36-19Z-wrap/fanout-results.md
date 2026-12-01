# Fan-out results — 2026-12-01-agent-selection-and-kind (wrap 2026-12-01T07-36-19Z)

architecture: add 4 · set 6 · retire 0 · none 1 · ops-architecture.md
security-plan: add 4 · set 4 · retire 0 · none 0 · ops-security-plan.md
design-system: add 3 · set 1 · retire 0 · none 0 · ops-design-system.md
layout-templates: add 3 · set 1 · retire 0 · none 0 · ops-layout-templates.md
test-plan: add 6 · set 0 · retire 0 · none 1 · ops-test-plan.md
obs-plan: add 2 · set 2 · retire 0 · none 0 · ops-obs-plan.md
a11y-plan: add 2 · set 0 · retire 0 · none 0 · ops-a11y-plan.md

Expected amendments (plan) — check 5: `decision/launch-flags-checked` no proposer offered (security's proposer added
`decision/agent-flag-closed-set` instead) — raised by main in ops-main-security-plan.md; `contract/cli-verbs/run`
(layout-templates) no proposer offered (its proposer added `contract/agent-flag/run-and-open`, reading the run row as
full; it holds the flag within its bound) — raised by main in ops-main-layout-templates.md;
`decision/launch-pair-kept-to-snapshot-and-event-log` «names the kind beside the pair» — the row's rule stands at 290 of
300 chars and the kind's exposure differs (no reader shows it, the pair leaves through list --json and the MCP item):
the kind stands as its own row, security's `decision/agent-kind-kept-to-snapshot-and-event-log`, the pair's row
unchanged; `decision/claude-first-behind-adapter-contract` — the last wrap's held set re-offered for a fresh fit
judgement in ops-main-architecture.md (inputs#I5 item 3). The provisional marks (OF-3, inputs#I2): architecture
`decision/agent-contract-crate-direction` (the proposer's state set), security `decision/agent-contract-shared-validators`
and obs `decision/viola-agent-emits-no-telemetry` (main's, ops-main-security-plan.md and ops-main-obs-plan.md); the four
sidecar entries by `rec.py amend`.
Spec claims disproved (check 6): the plan's «eleven expectations» — a plan-and-ledger fact, no master states it (the
close's sweep, pattern `expectations`, master zero): disposed to the report's Outcome, final and P7.1's plan-wording arm.

ops-architecture.md
contract/event-data/launch · apply — check 5: the plan's expected amendment, the launch data `{model, effort, agent}` (the report's Schema / config)
contract/instance-snapshot/launch · apply — check 5: the plan's expected amendment, the optional `agent` member, no `v` move (the report's Schema / config)
contract/wrapper-event-appends/launch · apply — check 5: the plan's expected amendment, the kind each launch line carries (the report's Symbols / APIs, the switch)
contract/cli-verbs/open · apply — check 5: the plan's expected amendment, `[--agent claude]` in the open synopsis · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2
decision/second-agent-sibling-crate · apply — check 1: settled by the operator's recorded direction, OF-3 «Новый крейт, правим строку» — the contract stays in viola-agent, later adapters sibling crates · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2
decision/agent-contract-crate-direction · apply — check 1: the provisional mark ends on the operator's OF-3 answer, which ratifies the contract's home (the wrap directive item 3, inputs#I5) · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2
contract/viola-cli-arguments/run-agent · apply — check 5: the plan's expected amendment, the new run-agent row of the CLI arguments register · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2
contract/viola-cli-arguments/open-agent · apply — check 5: the plan's expected amendment, open's `--agent` in the register · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2
contract/viola-cli-arguments/hook-agent · escalate → Q2 — check 1: a boundary widening by its subject (the hidden hook's validated argv admits `--agent`), the operator's widening answer names open's allowlist and run's launch flags, not the hook · resolved: apply (Q2) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I6: «Разрешаю (Recommended)»
decision/agent-kind-selects-adapter · reject — check 7: not_master type 4 — how the closed kind and its selection function are built is a mechanism the code holds

ops-security-plan.md
decision/open-closed-argument-allowlist · escalate → Q1 — check 1: Boundary widening (rul-r74hshif) the operator answered himself to a P4 fork (rul-bznresq5): `--agent` joins open's closed argument allowlist — the answer card · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I6: «Подтверждаю (Recommended)»
decision/cli-input-trust-boundary · apply — check 3: the closed agent-kind check joins the CLI checks (the report's Symbols / APIs), a list the row keeps
decision/hook-unknown-event-silent-exit · escalate → Q2 — check 1: the hook's argv admits `--agent`, its outside word a silent exit — the same widening as Q2 · resolved: apply (Q2) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I6: «Разрешаю (Recommended)»
decision/agent-contract-shared-validators · apply — check 3: the closed agent kind lives beside the contract's validators in viola-agent (the report's Symbols / APIs)
decision/agent-flag-closed-set · reject — check 2: the fact's home is security-plan decision/launch-flags-checked (run's checked flags), decision/open-closed-argument-allowlist (open) and decision/hook-unknown-event-silent-exit (hook) — the plan's expected rows
decision/recorded-agent-kind-re-parsed · reject — check 7: not_master type 4 — how the recorded kind is read back, replayed and carried across a switch is a mechanism the code holds
decision/agent-kind-authenticates-nothing · apply — check 5: the plan's expected row, as `decision/launch-pair-authenticates-nothing` · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2
decision/agent-kind-kept-to-snapshot-and-event-log · apply — check 5: the plan's expected «names the kind beside the pair», as its own row: the pair's row holds 290 of 300 chars and the kind's exposure differs (no reader shows it) · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2

ops-design-system.md
decision/fixed-phraseology-vocabulary · reject — check 7: not_master type 5 — the set adds the agent word to the row's list of example words, an inventory of tokens the code's value parser holds; the row stays true unamended (the plan's expected amendment; the operator's word covers the widening, not this row)
contract/cli-agent-flag/claude · reject — check 2: the fact's home is architecture contract/viola-cli-arguments/run-agent (the argument and its refusal) and layout-templates contract/cli-verbs/run
contract/hook-verb/agent-flag · reject — check 2: the fact's home is architecture contract/viola-cli-arguments/hook-agent
decision/agent-kind-shown-in-no-output · reject — check 2: the fact's home is security-plan decision/agent-kind-kept-to-snapshot-and-event-log

ops-layout-templates.md
contract/cli-verbs/open · apply — check 5: the plan's expected amendment, `--agent` in the open verb's closed allowlist · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2
contract/agent-flag/run-and-open · reject — check 2: the fact's home is layout-templates contract/cli-verbs/run (main's set, within its bound) and contract/cli-verbs/open, and architecture contract/viola-cli-arguments/run-agent
contract/agent-flag/hook · reject — check 2: the fact's home is architecture contract/viola-cli-arguments/hook-agent
decision/agent-kind-shown-by-no-reader · reject — check 2: the fact's home is security-plan decision/agent-kind-kept-to-snapshot-and-event-log

ops-test-plan.md
contract/viola-agent-flag/word-outside-the-set · reject — check 2: the fact's home is architecture contract/viola-cli-arguments/run-agent and security-plan decision/launch-flags-checked
contract/viola-hook/agent-flag · reject — check 2: the fact's home is architecture contract/viola-cli-arguments/hook-agent
contract/event-data/launch · reject — check 2: the fact's home is architecture contract/event-data/launch
contract/instance-snapshot/launch · reject — check 2: the fact's home is architecture contract/instance-snapshot/launch
contract/switch-launch-line/agent · reject — check 2: the fact's home is architecture contract/wrapper-event-appends/launch
contract/viola-open-argv/agent · reject — check 2: the fact's home is architecture contract/viola-cli-arguments/open-agent

ops-obs-plan.md
decision/launch-line-untraced · apply — check 3: the kind rides the untraced launch line only (the report's Coverage of new surfaces: instrumentation n/a, log-only line)
decision/hook-lines-required · apply — check 3: a correction — a hook given an agent word outside the set writes neither line (the report's Symbols / APIs, `Outcome::Unparsed`), which the row's «every hook process» would read false
decision/hook-unparsed-agent-word-silent · reject — check 2: the fact's home is obs-plan decision/hook-lines-required and architecture contract/viola-cli-arguments/hook-agent
decision/agent-word-refusal-writes-no-line · reject — check 7: not_master type 4 — the clap value parser's refusal before any log opens is a mechanism the code holds

ops-a11y-plan.md
contract/hook-call/agent-word-outside-set · reject — check 2: the fact's home is architecture contract/viola-cli-arguments/hook-agent
contract/agent-flag/outside-the-set · reject — check 2: the fact's home is architecture contract/viola-cli-arguments/run-agent and design-system decision/fixed-phraseology-vocabulary

ops-main-architecture.md
decision/claude-first-behind-adapter-contract · reject — check 7: not_master type 5 — on a fresh judgement the set lengthens a row still true with the list of paths that cross the adapter, an inventory the code holds; per the wrap directive item 3 (inputs#I5) the row stays as it stands

ops-main-security-plan.md
decision/launch-flags-checked · escalate → Q1 — check 1: Boundary widening (rul-r74hshif) the operator answered himself to a P4 fork (rul-bznresq5): `--agent` joins run's checked launch flags — the answer card · resolved: apply (Q1) — relayed verbatim by viola-overseer, 2026-12-01, inputs#I6: «Подтверждаю (Recommended)»
decision/agent-contract-shared-validators · apply — check 1: the provisional mark ends on the operator's OF-3 answer (the wrap directive item 3, inputs#I5) · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2

ops-main-layout-templates.md
contract/cli-verbs/run · apply — check 5: the plan's expected amendment, `--agent <AGENT>` on the run verb row · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2

ops-main-obs-plan.md
decision/viola-agent-emits-no-telemetry · apply — check 1: the provisional mark ends on the operator's OF-3 answer (the wrap directive item 3, inputs#I5) · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I2
