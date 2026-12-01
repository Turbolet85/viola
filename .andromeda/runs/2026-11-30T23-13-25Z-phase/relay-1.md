# Relay 1 — the dialog at P4/P5 on the trait's home, and the overseer's answer

## The question, as shown (P4/P5 of «Agent adapter seam»)
The architecture master already holds decision/second-agent-sibling-crate — «A second driven agent arrives as a
sibling viola-agent crate, at which point the adapter trait is extracted into viola-core.» The P3 block's master search
missed it (it never names viola-agent-claude), so the T1 answer («new crate viola-agent for the contract») was given
without it. That row both puts the trait in viola-core and reserves the name viola-agent for a second agent's crate.
Where should the Agent trait and the agent-neutral types (Response, StripPlan, Search, AgentError, typed_text) live?

1. viola-core (Recommended) — follow the standing row: no new crate, no sync-list line, no deny-sync run, no
   fake-agent feature; viola-mcp already depends on core. Cost: viola-core gains serde_json and veil as normal deps and
   its charter widens; the second-agent row stands unamended.
2. Keep T1: new viola-agent — the plan as written. Cost: decision/second-agent-sibling-crate contradicted twice (the
   trait's home and the crate name), a further wrap amendment; core's charter stays narrow.
3. viola-core trait, types new — the trait alone in viola-core, the serde-bearing types in a new crate under another
   name. Cost: two homes for one contract; the most churn.

## The answer (verbatim)
Selected: «Keep T1: new viola-agent».

delegate viola-overseer, 2026-12-01T00:02:48Z, PROVISIONAL — the operator is away and this is HIS fork (a standing
decision row against his newer words): keep T1, the new crate viola-agent. Ground, each read by the overseer: his
intent's Scope names the seam by that name («Extracting an AgentAdapter seam (viola-agent)»), and the route line he
approved on 2026-11-30 reads «new crates under deny, tokio ban, sync list»; the standing row
decision/second-agent-sibling-crate is older than both. Write the fork to founder-forks.md as OF-3 with all three arms
priced as in this dialog. At the wrap the row decision/second-agent-sibling-crate is NOT amended on this word: its
amendment is proposed there for his own word, and until then it stands with the contradiction named. Keep what the
other arm would need cheap: the trait and the neutral types sit in ONE module tree of viola-agent with no dependency the
core could not take, so a later move into viola-core is a path change.
