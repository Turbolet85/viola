@task_prose part=session
The hook now waits for the wrapper's append: a spine-tier or SessionEnd hook sends hook.event as a JSON-RPC request with an integer id and reads the wrapper's existing null reply, written after the event line is appended, all inside the hook's one 750 ms deadline (the same deadline as the connect).
An async-tier hook (Notification, PostToolUse, PostToolUseFailure) keeps the id-less, unanswered hook.event notification as before; the tier is read from the agent contract's own hook tier enum, with no second word list.
A spine or SessionEnd request sent but unanswered by the deadline fails open with the hook-decision detail deadline; a fault reply, a reply of another shape or a failed read after the frame fails open with channel-unreachable; the SessionEnd direct append now happens only when the frame was never sent.
The params (ts, event, transcript) keep their shape, the protocol v does not bump, and the wrapper, the server and the channel client are unchanged; the planned retirement of the channel client's notify was withdrawn.
A delivered spine or SessionEnd hook writes one more diagnostics line, its channel-response, and its channel-request now carries the request id as corr; measured session-start hook latency rose from about 2 ms to 13.2 ms mean (23.0 ms max), still under every budget.
Two integration tests were made to wait for a line before reading (no assertion moved); the ordering residual stays open and narrowed: an append held past the deadline while a send holds the flight lock, and async-tier activity lines against later events, are not ordered.
@task_file n=1 path=src/cmd/hook.rs
what: the viola hook command in the root bin: the hook role that normalises a claude hook payload, delivers hook.event to the wrapper over the channel by hook tier under the hook connect deadline, makes the SessionEnd direct append, and fails open with a hook-decision detail
@task_file n=2 path=tests/cli_open.rs
what: the integration tests of the viola open verb: its exit codes and the window event line of a started instance
@task_file n=3 path=tests/hook_agent_kind.rs
what: the integration tests of viola hook --agent: an agent word outside the set exits silently, and the agent kind each start records
@task_item n=1 part=touches
The hook.event channel method item: for spine-tier and SessionEnd hooks it is now a request with an id answered null after the append, while async-tier hooks keep the id-less notification; a row stating hook.event is only a notification is stale.
@task_item n=2 part=touches
The channel hook.event notification item: true now only of the async tier (Notification, PostToolUse, PostToolUseFailure); the spine and SessionEnd tiers send a request and wait for the reply.
@task_item n=3 part=touches
The hand-rolled JSON-RPC 2.0 over ndjson decision: its statement that hook events are notifications without an id no longer holds for the spine and SessionEnd tiers.
@task_item n=4 part=touches
The hook connect deadline decision: the 750 ms value is unchanged but now bounds both the connect and, for a request, the wait for the wrapper's reply.
@task_item n=5 part=touches
The wrapper channel frames id-less frames item: still true (only hook.event may be id-less, the server still accepts an id-less hook.event), but hook.event is now id-less only from the async tier.
@task_item n=6 part=touches
The hook tiers items (ordering spine, sync spine, SessionEnd, async): the spine and SessionEnd tiers now wait for the append so sequential spine hooks land in order; the async tier still does not wait.
@task_item n=7 part=touches
The hook-event appended-line item and the wrapper-appended events rules: the wrapper's null reply is now the hook's confirmation that the line was appended, read before the hook exits.
@task_item n=8 part=touches
The hooks fail open decisions (hooks fail open, hook fails open toward the human, spine hook loses the event never the turn, a lost endpoint loses the event): a new fail-open path, a sent request unanswered by the deadline, reports deadline and loses the event.
@task_item n=9 part=touches
The hook-decision detail items: the deadline detail, until now written only by the dialog tier, is now also written by a spine or SessionEnd hook; channel-unreachable now also covers a fault reply, a reply of another shape or a failed read after the frame.
@task_item n=10 part=touches
The SessionEnd tier and its budget: the SessionEnd direct append is now made only when the frame was never sent, never after a sent but unanswered request; the 1.5 s SessionEnd budget and the 1 s spine deadline values are unchanged.
@task_item n=11 part=touches
The spine deadline and perf gate rows: measured session-start hook time moved from 2.11 to 13.2 ms mean and 2.39 to 23.0 ms max because the wrapper's snapshot write now falls inside the hook's wait; every max is still under the spine deadline, and no row holds a per-hook figure.
@task_item n=12 part=touches
The hook-name diagnostics role file and the codes-only role logs: a delivered spine or SessionEnd hook adds a channel-response line and its channel-request line now carries corr; async-tier hooks' lines are unchanged.
@task_item n=13 part=touches
The nothing-polls-the-channel and wait-blocks decisions: the hook now blocks on one reply under its deadline rather than sending and leaving; no polling is added.
@task_item n=14 part=touches
The protocol version bump rule: hook.event changed form for some tiers with unchanged params and no v bump, the wrapper reply being one it already sent.
@task_item n=15 part=touches
The agent adapter contract rules (Claude-first behind one adapter contract, root bin consumes only normalised events): the hook's delivery split reads the contract's hook tier enum, adding no Claude-specific word list in the root bin.
@task_item n=16 part=touches
The async-tier hook contract item: async-tier hooks still send one id-less frame and wait for no reply.
@task_fact n=1 slug=established-decisions
fact: A spine-tier or SessionEnd hook sends hook.event as a request with an id and waits, inside its one 750 ms hook deadline, for the wrapper's null reply written after the event line is appended, so sequential spine hooks land in order; an async-tier hook (Notification, PostToolUse, PostToolUseFailure) keeps the id-less unanswered notification, since the CLI does not await that tier.
@task_fact n=2 slug=established-decisions
fact: The hook's delivery split by tier reads the agent contract's own hook tier enum and keeps no second list of hook words.
@task_fact n=3 slug=standard-contracts
fact: A spine or SessionEnd hook whose hook.event request went out and got no reply by its deadline fails open with the hook-decision detail deadline; a fault reply, a reply of another shape or a failed read after the frame fails open with channel-unreachable; in either case the SessionEnd direct append is not made, which happens only when the frame was never sent.
@task_fact n=4 slug=occupied-resources
fact: A delivered spine or SessionEnd hook writes a channel-request and a channel-response line to its hook-name diagnostics file, each carrying the request id as corr; an async-tier hook's channel-request line carries no corr and has no channel-response.
@task_fact n=5 slug=established-decisions
fact: Hook event ordering is guaranteed only for the CLI's sequential spine hooks: an append held past the hook's deadline while a send's paste holds the flight lock, and async-tier activity lines against later events, are not ordered (an accepted open residual).
@task_item n=1 part=untouched
The MCP server, its tools, results, stdin bounds and exit codes: the MCP surface was not changed.
@task_item n=2 part=untouched
Send, paste, wheel, dialog hold, answer and readiness gate rows: the wrapper's send path and its flight lock were not changed.
@task_item n=3 part=untouched
CLI verb exit codes, --json documents and refusal details of the frame verbs, list, revive, up, link and verify: none moved.
@task_item n=4 part=untouched
The capability ledger, CLI version verify, stamps and probe rows: no capability was claimed, flipped or added.
@task_item n=5 part=untouched
The build system, CI and crate dependency rows (toolchain, cargo-deny, lints, fuzz, coverage floors, workflows): no dependency, crate, schema or gate changed.
@task_item n=6 part=untouched
The names sheet: no binary, crate, command, environment variable or hook name was taken or freed.
@task_item n=7 part=untouched
The instance snapshot, events log format, event kinds and event data rows: no event kind or field was added and the diagnostics line schema is unchanged.
