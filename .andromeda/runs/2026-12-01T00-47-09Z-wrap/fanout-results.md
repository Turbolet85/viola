# Fan-out results — 2026-11-30-agent-adapter-seam (wrap 2026-12-01T00-47-09Z-wrap)

architecture: add 5 · set 5 · retire 1 · none 0 · ops-architecture.md
security-plan: add 2 · set 1 · retire 0 · none 0 · ops-security-plan.md
design-system: none · ops-design-system.md (reason: no CLI output wording, refusal, exit code, colour or token changed)
layout-templates: none · ops-layout-templates.md (reason: no CLI verb, flag, output wording, MCP tool or surface changed)
test-plan: add 3 · set 0 · retire 0 · none 0 · ops-test-plan.md
obs-plan: add 2 · set 0 · retire 0 · none 0 · ops-obs-plan.md
a11y-plan: none · ops-a11y-plan.md (reason: no interactive UI element, violation or log schema changed)
main: ops-main-architecture.md (add 3 · set 1 · retire 1) · ops-main-security-plan.md (add 1) · ops-main-obs-plan.md (add 1)

Held by the directive (inputs#I7 item 3): OF-1 (the reading of v3-01's «no crate outside the adapters names a Claude behaviour») and OF-3 (`decision/second-agent-sibling-crate` against the new crate `viola-agent`) stay the operator's; nothing lands that settles them, and `decision/second-agent-sibling-crate` is not amended — it stands with the contradiction named in `founder-forks.md`.

Rows on the delegate's word alone, landed `state: provisional` (OF-3, viola-overseer 2026-12-01T00:02:48Z): architecture `decision/agent-contract-crate-direction`; security-plan `decision/agent-contract-shared-validators`; obs-plan `decision/viola-agent-emits-no-telemetry`; architecture `name/crate/viola-agent` (a name row holds no `state` cell: its sidecar Why marks it PROVISIONAL).

Report departures closed by name: `Verdict` and `Permit` moved with `Response` → security-plan `decision/agent-contract-shared-validators` (provisional); the path dependency (`[workspace.dependencies]` holds no viola crate) → no master site (the site sweep's `ws-deps` control unfired: no master states it), nothing to amend; the allow-list at 21, not 23 → no master site (`product-roots`/`namers` sweep), and the allow-list as a rule is OF-1's, held; the `viola-state` doc comment → code only, no master site (the cascade's leaves read `viola-state`'s service leaf).

ops-architecture.md
decision/sync-crates-tokio-free · apply — check 5: the plan's expected amendment; the code's list `scripts/sync-crates.txt` holds viola-hyprland and viola-agent (inputs#I7 item 2: viola-hyprland added because the code's list holds it)
decision/fake-agent-feature-on-named-members · apply — check 5: the plan's expected amendment; `viola-agent` declares `fake-agent = []` (fct-yx6725bt)
decision/mcp-dependencies · apply — check 5: the plan's expected amendment; viola-mcp's normal edge moved from viola-agent-claude to viola-agent (fct-o5gfnafh)
decision/one-error-enum-per-crate · apply — check 5: the plan's expected amendment; AgentError is viola-agent's, re-exported (fct-u2ukdb3k)
decision/thiserror-per-crate-anyhow-in-bin · apply — check 5: the same moved enum, the second one-enum row
decision/claude-first-no-adapter-trait · reject — check 5: superseded by ops-main-architecture.md's retire, whose heir keeps the rule and its named exceptions; this heir dropped the except cell and named the contract's home (OF-3)
name/crate/viola-agent · reject — restated in ops-main-architecture.md, its Why marking it PROVISIONAL on the delegate's word (OF-3)
decision/agent-adapter-contract · reject — check 3: names the trait's home crate, which is OF-3, the operator's own word owed (inputs#I7 item 3); the heir in ops-main-architecture.md leaves the home unnamed
decision/agent-contract-crate-direction · reject — restated in ops-main-architecture.md with `state: provisional` (OF-3, the delegate's word alone)
decision/claude-adapter-namers-allow-list · reject — check 3: the named allow-list of Claude namers is exactly the reading OF-1 holds for the operator; nothing that settles OF-1 lands (inputs#I7 item 3)
decision/agent-neutral-types-in-contract · reject — check 2: the fact's home is security-plan decision/agent-contract-shared-validators (the types) and architecture decision/one-error-enum-per-crate (the enum)

ops-security-plan.md
decision/switch-refusal-order · apply — check 1: the operator's own recorded word lands as his; his mark ends · word: relayed verbatim by viola-overseer, 2026-12-01, inputs#I7: «Подтверждаю (Recommended)», read back 2026-11-30T22:52:01Z
decision/agent-contract-shared-validators · reject — restated in ops-main-security-plan.md with `state: provisional` (OF-3, the delegate's word alone)
decision/agent-adapter-in-process-only · reject — check 3: the chunk's absence of a new surface is a fact of this chunk, not a decision it made; as a rule it would read against the route's Epoch 3 `viola emit`

ops-test-plan.md
decision/claude-adapter-namers-census · reject — check 3: the census's allow-list is the reading OF-1 holds for the operator; nothing that settles OF-1 lands (inputs#I7 item 3)
decision/mcp-depends-on-agent-contract · reject — check 2: the fact's home is architecture decision/mcp-dependencies
decision/claude-adapter-literal-oracle · reject — check 7: not_master type 5 — it lists one unit test, no strategy; the test code and the sidecar hold it

ops-obs-plan.md
decision/viola-agent-emits-no-telemetry · reject — restated in ops-main-obs-plan.md with `state: provisional` (OF-3, the delegate's word alone)
decision/agent-reached-through-adapter-contract · reject — check 3: «only an allow-listed set of files names it» is the reading OF-1 holds for the operator (inputs#I7 item 3)

ops-main-architecture.md
decision/claude-first-no-adapter-trait · apply — check 5: the plan's expected amendment, by the letter's retire-with-heir door (`@row_retire … heir=`) · word: the route's v3-01, approved by the operator 2026-11-30, relayed by viola-overseer, inputs#I7
decision/claude-first-behind-adapter-contract · apply — check 5: the retired row's heir, its rule and named exceptions kept, the contract's home left unnamed (OF-3 held) · word: the route's v3-01, approved by the operator 2026-11-30, relayed by viola-overseer, inputs#I7
name/crate/viola-agent · apply — check 5: the plan's expected amendment, a new crate in the code · word: delegate viola-overseer, 2026-12-01 (OF-3), PROVISIONAL
decision/agent-contract-crate-direction · apply — check 1: routine «Accurate this-chunk addition», `state: provisional` · word: delegate viola-overseer, 2026-12-01 (OF-3)
decision/thiserror-one-enum-per-crate · apply — check 5: the plan's expected amendment, the third one-enum row

ops-main-security-plan.md
decision/agent-contract-shared-validators · apply — check 6: disposes the disproved claim «Verdict stays in viola-agent-claude», `state: provisional` · word: delegate viola-overseer, 2026-12-01 (OF-3)

ops-main-obs-plan.md
decision/viola-agent-emits-no-telemetry · apply — check 1: routine «Accurate this-chunk addition», `state: provisional` · word: delegate viola-overseer, 2026-12-01 (OF-3)
