@task_prose part=chunk
Part 2 of the agent adapter seam: hook events, dialog answers, send gating and confirmation, and the live-session listing are reached through the viola-agent contract instead of naming viola-agent-claude directly.
The Agent trait grows hook, dialog, readiness, send and listing methods; the Claude adapter implements them with its parse and ledger code unchanged in behaviour, and stays the only adapter.
The live-session listing is read through a neutral row type in place of the claude agents --json row.
The Claude host half stays where it is, named in one allow-list of the census test, on the provisional reading of OF-1; v3-01 is claimed only on that reading.
It re-measures the remaining session-path names of viola-agent-claude in the root bin, and re-reads the pre-push red over turn-end cause order to decide its fork.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent adapter contract crate, the Agent trait every wrapped session's agent-specific decision goes through — edits: the Agent trait, growing the hook, dialog, readiness, send and listing methods
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter behind the contract, holding Claude's payload shapes, screen signatures and capability ledger rows — edits: the Agent trait implementation of the hook, dialog, readiness, send and listing methods
@task_file n=3 path=src/cmd/hook.rs mark=edits
what: the viola hook verb, parsing Claude's hook payloads into normalised event kinds and dialog requests over the wrapper channel — edits: the hook payload parse and the event dispatch
@task_file n=4 path=src/run/dialog.rs mark=edits
what: the wrapper's dialog handling — edits: the dialog hold, the dialog mapping and the answer body
@task_file n=5 path=src/run/gate.rs mark=edits
what: the pre-send readiness gate over the vt100 screen model — edits: the pre-send readiness predicate
@task_file n=6 path=src/run/send.rs mark=edits
what: the wrapper's send path, bracketed-paste send and its after-the-fact confirmation — edits: the delivery confirmation and its post-conditions
@task_file n=7 path=src/run/send/slot.rs mark=edits
what: the send path's slot handling within the wrapper send
@task_file n=8 path=src/run/send/classify.rs mark=edits
what: the send path's classification of typed text against the local-command list — edits: the local-command list
@task_file n=9 path=src/run/send/echo.rs mark=edits
what: the send path's local-command echo confirmation — edits: the delivery confirmation of a local command by its stdout echo
@task_file n=10 path=src/run/send/test_support.rs mark=edits
what: test support for the send path, kept out of product builds
@task_file n=11 path=src/run/agents.rs mark=edits
what: the live-session listing read, the agents listing of live sessions joined into the board — edits: the listing row type, a neutral row in place of Claude's claude agents --json row
@task_file n=12 path=src/cmd/list.rs mark=edits
what: the viola list verb, the board read of wrapped instances joined with the agents listing — edits: its read of the listing through the contract
@task_file n=13 path=src/cmd/run.rs mark=edits
what: the viola run verb and wrapper start, its remaining session-path names of the Claude adapter
@task_file n=14 path=tests/contract_agent_seam.rs mark=edits
what: the census test of the agent adapter seam, counting names of the Claude adapter outside the adapters — edits: its allow-list constant naming the Claude host half
@task_file n=15 path=tests/hook_events.rs mark=re-reads
what: the hook events check that StopFailure names the cause of each CLI error word, the pre-push red over two of 15 turn-end causes read swapped
@task_item n=1 part=needs
The agent adapter contract: Claude-first behind one adapter contract, viola-agent depending on viola-core alone among viola crates, the Agent trait growing hook, dialog, readiness, send and listing methods, and Claude staying the only adapter, a second agent being a later sibling crate.
@task_item n=2 part=needs
Claude payload shapes, event names and screen signatures isolated in the one Claude adapter crate; the root bin consumes only normalised events and names no Claude behaviour outside the census allow-list.
@task_item n=3 part=needs
The Claude adapter stays pure: it does no file I/O, so the hook, dialog, readiness, send and listing methods it implements take what they need as values handed in by the caller.
@task_item n=4 part=needs
Hook events reach the normalised event kinds and the hook to kind map through the contract; event kinds are added only in viola-core, never in the contract or adapter crate.
@task_item n=5 part=needs
Hook payloads stay parsed tolerantly through the adapter: unparseable external values become unknown, and the hook still fails open toward the human and exits as its exit and body contract says.
@task_item n=6 part=needs
Dialog answers through the contract: the dialog hold and its bound, the closed dialog kinds and answer behaviours already in viola-agent, the hook.dialog data and the hook contract's decision bodies, with hook output produced by one crate.
@task_item n=7 part=needs
Send gating through the contract: the pre-send readiness predicate over the vt100 readiness gate, compiled screen signatures and readiness gate timings staying compiled in the Claude adapter, and the partial gate on an unverified CLI.
@task_item n=8 part=needs
Send confirmation through the contract: the local-command list classified by the capability ledger, local commands confirmed by their echo, the delivery post-conditions, and ledger rows staying compiled in the Claude adapter.
@task_item n=9 part=needs
The live-session listing read through the contract with a neutral row type: the agents listing degrading and never erroring, its status and unwrapped sessions, and the board read model staying sync and Claude-free.
@task_item n=10 part=needs
The restructure's invariant: the hook parse and dispatch, dialog hold and answer, readiness predicate, local-command classification, send confirmation and the live-session listing move behind the contract doing what they do now for claude sessions, held by the whole existing suite green with no expectation edited; a test whose place or expectation must move is named in the P3 block.
@task_item n=11 part=needs
The census allow-list: the Claude host half (verify, the version gate and auto-verify, the trust record, the plugin marketplace, the test-only fake agent, the tracing target list) named in one allow-list constant of the census test, on the provisional reading of OF-1.
@task_item n=12 part=needs
Capability v3-01, the agent adapter seam: every agent-specific decision a wrapped session makes reached through the one seam, the MCP server included; claimed only on the provisional reading of OF-1, with what the strict reading would still not hold stated.
@task_item n=13 part=needs
The pre-push red's fork: viola hook notifies hook.event fire-and-forget over the ordering spine and the channel server serves one thread a connection; either the hook waits for the append (a behaviour change reaching the spine deadline, the hook connect deadline and the spine hook that loses the event never the turn) or the test reads the turn-end causes as a set; any promise of ordered events in the event log makes it the operator's fork.
@task_item n=14 part=needs
New contract errors follow one thiserror enum per crate with messages that interpolate nothing, and anyhow stays only in the root bin.
@task_item n=15 part=needs
The contract and adapter crates stay sync and tokio-free; Tokio stays contained in the MCP crate.
@task_item n=16 part=needs
No live start: proof runs against the fake agent only, no live claude in CI or here, the real claude CLI only locally and not in this chunk.
@task_item n=17 part=needs
Upstream text from hook payloads and screen stays untrusted content and kept out of human lines; sanitised error surfaces hold for anything the new contract methods return.
@task_standing n=1
convention: each new test runs in its own isolated viola home against the fake agent
home: established-decisions
@task_standing n=2
convention: tests run against the fake agent, never a real claude, in CI on ubuntu
home: ci-cd-approach
@task_standing n=3
convention: each new test that is OS-gated names its reason
home: cross-cutting-patterns
@task_standing n=4
convention: new code and tests stay under the coverage floors enforced by the harness gate
home: ci-cd-approach
@task_standing n=5
convention: no print macros or tracing level macros in new code; obs_event! is the only event emitter
home: build-system · project-directory-structure
@task_standing n=6
convention: snapshot tests run in check mode only, and end-to-end runs keep zero panic lines
home: project-directory-structure
@task_item n=1 part=not_needed
Agent selection with --agent, the recorded agent kind, launch profiles, the launch pair and the child's argv and environment strip: later entries.
@task_item n=2 part=not_needed
viola revive, adopt and up: their refusals, exit codes and --json documents; the chunk does not change those verbs.
@task_item n=3 part=not_needed
The Hyprland compositor seam, window events and its seam errors, and viola open and focus.
@task_item n=4 part=not_needed
The trust writer code words, the plugin install verb and its marketplace, and the pinned copy of the binary: the Claude host half stays where it is.
@task_item n=5 part=not_needed
viola verify's exit codes, refusal codes, stdout lines and probe runs: verify is not changed by this chunk.
@task_item n=6 part=not_needed
The wheel, link and unlink, pause and release channel methods and their CLI verbs.
@task_item n=7 part=not_needed
config.json keys, configuration precedence and the diagnostics role files.
@task_item n=8 part=not_needed
MCP stdin line cap, oversize handling and viola mcp exit codes.
@task_item n=9 part=not_needed
Release tooling, deployment, crates.io publishing, licensing and the fuzz workspace.
@task_item n=10 part=not_needed
The absences of a graphical frontend, database, broker, daemon, network port, containers and hosting.
