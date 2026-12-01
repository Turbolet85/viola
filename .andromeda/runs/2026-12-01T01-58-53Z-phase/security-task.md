@task_prose part=chunk
Part 2 of the agent adapter seam: hook event parsing, dialog answers, send gating and delivery confirmation, and the live-session listing are reached through the viola-agent contract instead of naming the Claude adapter crate directly.
The Agent trait of the contract crate grows hook, dialog, readiness, send and listing methods; the Claude adapter implements them with its parse, screen-signature and ledger code unchanged in behaviour.
The live-session listing is read through the contract with a neutral row type in place of the claude agents JSON row; Claude stays the only adapter.
No behaviour change for claude sessions: the whole existing suite stays green with no expectation edited; P3 re-measures the remaining session-path references to the Claude adapter crate and re-reads the hook event ordering mechanism behind the carried pre-push red.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate, home of the closed dialog kinds, answer behaviours and the shared dialog and typed-text validators — edits: the Agent trait, growing hook, dialog, readiness, send and listing methods
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter behind the contract, which alone parses Claude's hook event names and payloads, reads its screen signatures and ledger rows, and reads claude agents — edits: its implementation of the new Agent trait methods
@task_file n=3 path=src/cmd/hook.rs mark=edits
what: the viola hook verb, which reads the hook stdin payload, maps it to normalised event kinds and sends hook.event and hook.dialog frames to the wrapper — edits: its parse and event dispatch, reaching the adapter through the contract
@task_file n=4 path=src/run/dialog.rs mark=edits
what: the wrapper's dialog handling — the dialog hold, the dialog mapping and the answer body — edits: those three, reached through the contract
@task_file n=5 path=src/run/gate.rs mark=edits
what: the wrapper's pre-send readiness gate — the input box readiness predicate and the local-command list — edits: the readiness predicate and local-command list, reached through the contract
@task_file n=6 path=src/run/send.rs mark=edits
what: the wrapper's send method — typed text delivered as one bracketed paste, its delivery confirmation and post-conditions — edits: its references to the Claude adapter, reached through the contract
@task_file n=7 path=src/run/send/slot.rs mark=edits
what: the send path's slot handling for a send in flight — edits: its reference to the Claude adapter
@task_file n=8 path=src/run/send/classify.rs mark=edits
what: the send path's stdin classifier against the closed non-editing list — edits: its reference to the Claude adapter
@task_file n=9 path=src/run/send/echo.rs mark=edits
what: the send path's delivery confirmation, reading the echo of the typed text with its trailing whitespace tolerance — edits: its reference to the Claude adapter
@task_file n=10 path=src/run/send/test_support.rs mark=edits
what: the send path's test-only support — edits: its reference to the Claude adapter
@task_file n=11 path=src/run/agents.rs mark=edits
what: the live-session listing read from claude agents, bounded and failing open — edits: the listing read and its row type, replaced by a neutral row type through the contract
@task_file n=12 path=src/cmd/list.rs mark=edits
what: the viola list board, showing wrapped instances and unwrapped live sessions — edits: its read of the live-session listing rows
@task_file n=13 path=src/cmd/run.rs mark=edits
what: the viola run verb starting the wrapped session — edits: its remaining session-path references to the Claude adapter
@task_file n=14 path=tests/contract_agent_seam.rs mark=edits
what: the census test that no crate outside the adapters names the Claude adapter — edits: its allow-list constant naming the Claude host half
@task_file n=15 path=tests/hook_events.rs mark=re-reads
what: the hook events test of the stop-failure turn-end causes for each CLI error word, the carried pre-push red whose ordering P3 re-reads
@task_item n=1 part=needs
The restructure's invariant: hook payload parsing (tolerant, unknown event exits silently, hook fails open, silent and exit zero, security fields in closed enums), dialog hold, mapping and answer, the readiness predicate and local-command list, delivery confirmation and its post-conditions, and the live-session listing do what they did for claude sessions; the whole existing suite holds them with no expectation edited, and any test whose place or expectation must move is named at P3.
@task_item n=2 part=needs
The agent contract crate's boundary: the new Agent trait methods join the crate that already holds the closed dialog kinds, the closed answer behaviour and the shared dialog and typed-text validators; validators stay one shared function called by the CLI, the MCP server and the wrapper, not duplicated per adapter.
@task_item n=3 part=needs
Agent-specific knowledge stays inside the Claude adapter: Claude's hook event names and payload shapes, the input box readiness read against compiled literals, the compiled classification sources and the closed non-editing list of measured replies, and the API-error classes; none of it leaks into the session path or the contract crate as Claude names.
@task_item n=4 part=needs
The live-session listing's neutral row type: the claude agents read stays bounded and fails open, its names stay no targets for frame verbs, unwrapped session names are never a target, and the agents probe log stays content-free; the new row type carries no more than today's row shows.
@task_item n=5 part=needs
Hook security fields and dialog kinds crossing the contract stay closed types; hook payload text, question option text and upstream text stay content, never commands, never in error display text.
@task_item n=6 part=needs
Send gating through the contract keeps its rules: human typing takes the wheel and a send is refused with human-typing, text is one bracketed paste, empty text and control characters refused whole, and the wrapper re-checks text authoritatively.
@task_item n=7 part=needs
Dialog answers through the contract keep their rules: the dialog hold set only in config, answers only with a verify stamp, free text held to the dialog free text character set, and the answer refusal words unchanged.
@task_item n=8 part=needs
The carried hook ordering fork: viola hook notifies hook.event fire-and-forget and the channel serves one thread a connection; P3 names whether any plan row promises ordered hook events, making the fork the operator's, or none, making it technical.
@task_item n=9 part=needs
The sync crates stay tokio-free: the contract crate and the Claude adapter take no tokio dependency through the new methods.
@task_item n=10 part=needs
Test seams stay compiled out of release: any test-only support the contract or adapter gains sits under the fake-agent feature or the dev-only test-support feature, never in a release build.
@task_item n=11 part=needs
The v3-01 capability claim: every agent-specific decision a wrapped session makes is reached through the one adapter seam and no crate outside the adapters names a Claude behaviour, claimed only on the provisional reading of OF-1, with the census allow-list naming the Claude host half in one place.
@task_item n=12 part=needs
No live start: no real claude, agy, pi or hermes, no live arm of a rig script, no window and no mutation run; the real claude CLI stays local-only and CI holds no secrets.
@task_item n=13 part=needs
Errors any new contract method returns keep the error-enum convention and fixed display messages that interpolate nothing, with full detail only in diagnostics.
@task_standing n=1
convention: each new test uses its own viola home, kept out of git, and never the user's
home: secret-management
@task_standing n=2
convention: each new test seam sits only under the fake-agent feature and is compiled out of release
home: security-anti-patterns
@task_standing n=3
convention: each new seam or environment read needs a diagnostics log entry
home: security-anti-patterns-never-do-these
@task_item n=1 part=not_needed
Socket binding, socket directory and file modes, peer euid checks and server verification before a frame: the chunk changes no channel endpoint or client check order.
@task_item n=2 part=not_needed
Revive, link and unlink, pause and release, switch, focus, open and window placement verbs and their refusal codes: the chunk does not reach them.
@task_item n=3 part=not_needed
Launch side of the adapter: credential stripping from the child environment, claude_env_keep, launch pair flags and the child PATH, done in Part 1 and untouched here.
@task_item n=4 part=not_needed
Release, signing, self-update, attestations and the release workflow: there is no release stage and the chunk adds none.
@task_item n=5 part=not_needed
CI workflow hardening: actions pinned by SHA, zizmor, least permissions, cache and canary-scanned uploads; the chunk adds no CI job.
@task_item n=6 part=not_needed
Fuzzing scope, the fuzz lockfile and nightly pin, and mutation testing at the epoch audit: no mutation run and no new parser surface.
@task_item n=7 part=not_needed
Fixture recording, scrubbing and the live rig arms and their credentials copies: no live start, no new recorded fixture.
@task_item n=8 part=not_needed
Event log rotation, plaintext state store and its growth risk, and the snapshot writer: the chunk changes no state file format.
@task_item n=9 part=not_needed
The console's key reader, editing line and action children: the console is not on the chunk's path.
@task_item n=10 part=not_needed
Absences of network, accounts, database, webhooks and secrets: the chunk adds no such surface.
