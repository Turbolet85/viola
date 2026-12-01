@task_prose part=chunk
Part 2 of the agent adapter seam: hook events, dialog answers, send gating and confirmation, and the live-session listing are reached through the viola-agent contract instead of naming the Claude adapter crate directly.
The Agent trait grows hook, dialog, readiness, send and listing methods; the Claude adapter, still the only adapter, implements them with its parse and ledger code unchanged in behaviour.
No behaviour change for claude sessions: the whole existing suite stays green with no expectation edited; P3 re-measures the remaining session-path names of the Claude adapter crate and the sizing.
It re-reads the carried pre-push red of the hook stop-failure test and decides, as a fork, whether the hook waits for the append or the test reads a set.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the viola-agent contract crate, the one adapter seam every agent-specific decision goes through — edits: the Agent trait, growing hook, dialog, readiness, send and listing methods
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter behind the contract, sole parser of Claude's hook event names and payload shapes, holder of screen signatures and ledger rows — edits: its implementation of the new contract methods
@task_file n=3 path=src/cmd/hook.rs mark=edits
what: the hook verb, parsing hook payloads into normalised event kinds and notifying the hook event to the wrapper — edits: the hook payload parse and the event dispatch
@task_file n=4 path=src/run/dialog.rs mark=edits
what: the dialog hold, dialog mapping and answer body behind dialog answers — edits: the dialog hold, the mapping and the answer body
@task_file n=5 path=src/run/gate.rs mark=edits
what: send gating, the pre-send readiness predicate and the local-command list — edits: the readiness predicate and the local-command list
@task_file n=6 path=src/run/send.rs mark=edits
what: the send path and its delivery confirmation with its post-conditions — edits: the delivery confirmation and its post-conditions
@task_file n=7 path=src/run/send/slot.rs mark=edits
what: the send slot of the send path
@task_file n=8 path=src/run/send/classify.rs mark=edits
what: the send outcome classification of the send path
@task_file n=9 path=src/run/send/echo.rs mark=edits
what: the send echo check of the delivery confirmation
@task_file n=10 path=src/run/send/test_support.rs mark=edits
what: the test support of the send path
@task_file n=11 path=src/run/agents.rs mark=edits
what: the live-session listing read — edits: the listing row, a neutral row type in place of Claude's agents JSON row
@task_file n=12 path=src/cmd/list.rs mark=edits
what: the list verb's read of the live-session listing — edits: its use of the listing row
@task_file n=13 path=src/cmd/run.rs mark=edits
what: the run verb's remaining session-path names of the Claude adapter crate
@task_file n=14 path=tests/contract_agent_seam.rs mark=edits
what: the census test of the adapter seam — edits: its allow-list constant naming the Claude host half
@task_file n=15 path=tests/hook_events.rs mark=re-reads
what: the hook stop-failure check that each CLI error word's turn-end cause is named, the carried pre-push red
@task_item n=1 part=needs
Restructure invariant: the hook payload parse to normalised event kinds, the dialog hold, mapping and answer body, the pre-send readiness predicate, the local-command list, the delivery confirmation and its post-conditions, and the live-session listing move behind the contract and do for claude sessions exactly what they do now; held by the whole existing suite green with no expectation edited.
@task_item n=2 part=needs
The one adapter seam: every agent-specific decision a wrapped session makes is reached through the contract; no crate outside the adapters names a Claude behaviour, the MCP server included; the Claude adapter alone answers for claude sessions (v3-01, claimed only on the provisional reading of OF-1).
@task_item n=3 part=needs
Where moved units may live: Claude's hook event names and payload shapes, screen signatures and ledger rows stay compiled in the Claude adapter; session-path code names only the contract.
@task_item n=4 part=needs
What the contract may expose: the closed dialog kinds and answer behaviours already in the contract; normalised hook event kinds; a readiness answer, a local-command list and a delivery confirmation that carry no Claude screen text.
@task_item n=5 part=needs
The neutral live-session row type replacing Claude's agents JSON row: what the listing read returns through the contract, including a failed read, with no Claude field name in it.
@task_item n=6 part=needs
The census test's allow-list: ONE allow-list constant names the Claude host half that stays where it is (the verify verb, the version gate and auto-verify, the trust record, the plugin marketplace, the test-only fake agent, the tracing target list).
@task_item n=7 part=needs
The hook event ordering fork: either the hook verb waits for the wrapper's append (a product behaviour change, bound by any promise of hook latency or fire-and-forget notifying) or the stop-failure check reads the turn-end causes as a set (bound by any promise that hook events arrive in order).
@task_item n=8 part=needs
Turn-end causes named for each CLI error word on a hook stop failure, as the wait verb and the turn-ended outcome report them.
@task_item n=9 part=needs
MCP tools that send, answer, list and wait reach the moved send, dialog and listing units through the same seam and name no Claude behaviour.
@task_item n=10 part=needs
How tests reach moved units: through the contract or the Claude adapter's own tests, with no live claude, agy, pi or hermes, no live script arm, no window and no mutation run; a test whose place or expectation must move is named in the P3 block.
@task_item n=11 part=needs
Claude stays the only adapter: no second adapter, no agent selection, no recorded agent kind added.
@task_item n=12 part=needs
No master row is amended by the phase; rows the chunk reaches are named as expected amendments for the wrap.
@task_item n=1 part=not_needed
The web surface: viola renders no page and this chunk adds none.
@task_item n=2 part=not_needed
The console's frame floor, key line, keys below the floor, quit key and fleet body line layout: the chunk draws nothing on the console.
@task_item n=3 part=not_needed
CLI token rendering, colour, SGR styling, TTY expression level and the no-banner, no-spinner, no-pager and no-footer rules: the chunk adds no output.
@task_item n=4 part=not_needed
The help output, per-verb usage and verb group rows: no verb is added or renamed.
@task_item n=5 part=not_needed
The link and unlink output, the wheel verbs pause and release, and the handoff phraseology: none of them is moved behind the seam here.
@task_item n=6 part=not_needed
The switch verb's output and the revive verb's list, refusals, preflight order and window placement: launch and revive are later entries.
@task_item n=7 part=not_needed
The adopt, focus, open and console verbs and deep links: no part of this chunk reaches them.
