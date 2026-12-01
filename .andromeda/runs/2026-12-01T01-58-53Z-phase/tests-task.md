@task_prose part=chunk
Part 2 of the agent adapter seam: hook events, dialog answers, send gating and confirmation, and the live-session listing are reached through the agent contract instead of naming the Claude adapter directly.
The agent contract grows hook, dialog, readiness, send and listing methods; the Claude adapter implements them, its parse, screen-signature and ledger code unchanged in behaviour.
The live-session listing is read through the contract with a neutral row type in place of the Claude agents-listing row; Claude stays the only adapter.
No behaviour change for claude sessions: the whole existing suite stays green with no expectation edited; P3 re-measures the remaining session-path names of the Claude adapter and re-reads the hook fire-and-forget mechanism behind the carried turn-end cause red.
The census test's single allow-list keeps the Claude host half where it stands, on the provisional reading of the v3-01 acceptance.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate, the one adapter seam every agent-specific decision goes through — edits: the Agent trait (new hook, dialog, readiness, send and listing methods)
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter behind the agent contract — edits: its implementation of the contract's hook, dialog, readiness, send and listing methods
@task_file n=3 path=src/cmd/hook.rs mark=edits
what: the viola hook verb, its parse of hook payloads into normalised event kinds and its event dispatch — edits: its direct names of the Claude adapter
@task_file n=4 path=src/run/dialog.rs mark=edits
what: the wrapper's dialog handling: the dialog hold, the dialog answer mapping and the answer decision body — edits: its direct names of the Claude adapter
@task_file n=5 path=src/run/gate.rs mark=edits
what: the readiness gate before a send, its pre-send readiness predicate — edits: its direct names of the Claude adapter
@task_file n=6 path=src/run/send.rs mark=edits
what: the driver send path: refusal order, the local-command list, the delivery confirmation and its post-conditions — edits: its direct names of the Claude adapter
@task_file n=7 path=src/run/send/slot.rs mark=edits
what: the send path's input slot — edits: its direct name of the Claude adapter
@task_file n=8 path=src/run/send/classify.rs mark=edits
what: the send path's classification of sent text (prompt or ledger-listed local command) — edits: its direct name of the Claude adapter
@task_file n=9 path=src/run/send/echo.rs mark=edits
what: the send path's echo-based delivery confirmation — edits: its direct name of the Claude adapter
@task_file n=10 path=src/run/send/test_support.rs mark=edits
what: the send path's shared test support — edits: its direct name of the Claude adapter
@task_file n=11 path=src/run/agents.rs mark=edits
what: the live-session listing read from the agent's agents listing, its row type and its unknown fallback — edits: the row type (neutral in place of the Claude agents-listing row), its direct names of the Claude adapter
@task_file n=12 path=src/cmd/list.rs mark=edits
what: the viola list verb, its board and list document of wrapped and unwrapped sessions — edits: its direct names of the Claude adapter
@task_file n=13 path=src/cmd/run.rs mark=edits
what: the viola run verb's wrapper session path — edits: its direct names of the Claude adapter
@task_file n=14 path=tests/contract_agent_seam.rs mark=edits
what: the adapter seam census test — edits: its allow-list constant
@task_file n=15 path=tests/hook_events.rs mark=re-reads
what: the hook events check that the stop-failure hook names the cause of each CLI error word, the carried pre-push red whose turn-end cause order P3 decides
@task_item n=1 part=needs
The agent contract's Agent trait gains the hook, dialog, readiness, send and listing methods; the Claude adapter implements them and alone parses Claude's hook event names and payload shapes.
@task_item n=2 part=needs
The restructure's invariant: hook event parsing into normalised event kinds, the dialog hold, answer mapping and decision body, the pre-send readiness predicate, the local-command list, the send confirmation and its post-conditions, and the live-session listing all keep their behaviour for claude sessions once reached through the contract; the whole existing suite holds it, green with no expectation edited, and any test whose place or expectation must move is named in the P3 block.
@task_item n=3 part=needs
The live-session listing changes its row type to a neutral contract row in place of the Claude agents-listing row; an unreadable or unparsable listing still reads unknown, and an unwrapped row's name is still never a target.
@task_item n=4 part=needs
Screen signatures and ledger rows stay compiled in the Claude adapter: the screen is read only for compiled signatures, and every ledger row keeps its verify probe.
@task_item n=5 part=needs
Recorded hook payload fixtures are still walked and replayed against the hook parse now reached through the adapter; unknown hook payload fields stay tolerated and unknown events stay counted and skipped, never failed.
@task_item n=6 part=needs
Hooks still fail open, and an unwrapped session's hook stays a no-op, through the new contract path; the hook's instance check still comes first.
@task_item n=7 part=needs
Dialog decision bodies stay pinned by their insta snapshots and remain gated on a driver over a stamped CLI; no blanket dialog approval; the unverified CLI still degrades to send only.
@task_item n=8 part=needs
Local commands (/clear, /compact) remain confirmed by post-condition only, and a local command without a measured post-condition stays unconfirmable.
@task_item n=9 part=needs
The adapter seam census: no crate outside the adapters names a Claude behaviour, with the Claude host half named in one allow-list constant, on the provisional reading of the v3-01 acceptance; P3 states what the strict reading would still not hold.
@task_item n=10 part=needs
The carried turn-end cause red: the hook notifies the hook event fire-and-forget while the channel serves one thread a connection; the phase forks between the hook waiting for the append (a behaviour change reaching the hook deadlines and performance budgets) and the test reading a set (an order promise of event lines, if any row makes one).
@task_item n=11 part=needs
The contract crate and the Claude adapter crate are sync crates: the new methods must keep them building without tokio and compiling alone without features.
@task_item n=12 part=needs
Any test double of the new contract methods is a mock only at the product seam trait, never of code not owned; a pure contract mapping is tested directly.
@task_item n=13 part=needs
No live start: tests reach claude behaviour only through the fake agent serving the claude boundary; the real claude CLI is never run, in CI or by this phase.
@task_item n=14 part=needs
Any new or moved module must be reached from its crate root (no orphan modules); formatting and clippy warnings stay errors over the changed crates.
@task_item n=15 part=needs
The moved code stays inside the comprehensive-tier coverage floors rolled up across the workspace.
@task_item n=16 part=needs
The tracing target list stays with the Claude host half, so process log lines keep their targets and the codes-only role logs keep their fields for the hook, dialog and send events.
@task_item n=17 part=needs
The hook's decision body to stdout, its exit code, stderr and deadline stay as the viola hook entry points promise, now that the dialog mapping comes through the contract.
@task_standing n=1
convention: each new unit test lives inline in the module it tests, named by the test function naming rule
home: 2-test-strategy
@task_standing n=2
convention: each new table of unit cases is an rstest case table
home: 2-test-strategy
@task_standing n=3
convention: each new test's oracle is a literal, asserted on contract and public behaviour, never a Debug string or fixture internals
home: 11-test-anti-patterns-never-do-these
@task_standing n=4
convention: each new test synchronises on events, never on sleep, and runs in parallel without shared mutable state or process-wide env mutation
home: 11-test-anti-patterns-never-do-these
@task_standing n=5
convention: each new test that touches disk creates its own home and seeds its own data
home: 7-test-data-fixtures · test-data-fixtures
@task_item n=1 part=not_needed
Revive verb rows (revive refusal codes, exit codes, json and human output, preflight order): the chunk does not reach the revive verb.
@task_item n=2 part=not_needed
Test harness contract rows (session record, boot, cleanup, status document, supervisor, gate, pre-push, schema-check, secret scan): harness boot per adapter is a later entry and no harness surface changes.
@task_item n=3 part=not_needed
Link and unlink method rows and the link verb line: the chunk adds no link behaviour.
@task_item n=4 part=not_needed
Wait and last verb rows and the release verb rows: neither surface moves behind the seam in this chunk.
@task_item n=5 part=not_needed
Console view and actions, window placement, raise and re-open, adopt, and live rig readings: no live start and no window are allowed in this chunk.
@task_item n=6 part=not_needed
Workflow supply-chain rows (SHA-pinned actions, zizmor, least workflow permissions, artifact retention, CI artifact names, weekly advisories): no workflow changes.
@task_item n=7 part=not_needed
Mutation run verdict, thresholds and cadence rows: no mutation run is part of this chunk.
@task_item n=8 part=not_needed
MCP invalid-params field rows, MCP stdin line cap and tools/list: MCP was put behind the seam in Part 1 and its tool surface is untouched.
@task_item n=9 part=not_needed
Absences (database, outbound HTTP, browser suite, deploy stage, Windows and macOS support): nothing here adds any of them.
@task_item n=10 part=not_needed
Peer-credential and cross-user rows (peer euid admission, cross-user attacks at the peer check): the channel's admission is untouched.
@task_item n=11 part=not_needed
Agent selection, launch profiles, the recorded agent kind, a generic bridge, viola emit and a second adapter: out of scope, later entries.
