@task_prose part=chunk
viola hook's event path stops notifying hook.event fire-and-forget: it sends hook.event as a channel request bounded by the hook's 750 ms deadline and exits only once the wrapper has answered after appending the event to events.ndjson.
Two back-to-back hook events then land in the events log in the order their hooks ran, mending the product hook-order race.
Past the deadline or with no answer the hook fails open exactly as today (exit 0, no stream byte) and records one new closed fail-open detail word.
It adds a deterministic witness of the order that fails on today's tree for the race's own reason, and keeps the existing strict-order StopFailure cause test as the witness the product mends.
It re-reads, at P3, the five standing hook.event wire rows (re-written to the request form only at the wrap) and re-measures the wrapper's reply, the flight-guard interaction, the spine hook's time budget and what depended on fire-and-forget.
@task_file n=1 path=src/cmd/hook.rs mark=edits
what: the viola hook command, the hook event path's delivery to the wrapper channel and its fail-open floor — edits: the deliver path (hook.event sent as a request under the hook's deadline, waiting on the reply) and a new fail-open arm with its detail word
@task_file n=2 path=src/cmd/run.rs mark=re-reads
what: the wrapper's channel server and its answer to hook.event, the null reply given after the append, read back as the acknowledgement the hook waits on
@task_file n=3 path=tests/hook_events.rs mark=re-reads
what: the hook events end-to-end check hook_stop_failure_names_the_cause_of_each_cli_error_word, kept with its strict order and re-run as the witness of the hook-order race
@task_item n=1 part=needs
The hook.event channel method changes form: from an id-less notification to a JSON-RPC request carrying an id, answered by the wrapper; the hook waits for that answer before exiting (a boundary widening: a reply now crosses back to the hook).
@task_item n=2 part=needs
The wrapper's reply to a hook.event request is its existing null ok result, given only after the event line is appended to events.ndjson; what the wrapper appends and the event line's shape do not change.
@task_item n=3 part=needs
The hook's wait is bounded by its 750 ms deadline and must stay inside the spine deadline and the spine hook budget; the SessionEnd budget is never raised; each spine hook gets slower only inside its deadline.
@task_item n=4 part=needs
New fail-open arm: a hook whose request goes unanswered within its deadline exits 0 with no stdout or stderr byte and writes one new closed detail word on its hook-decision / delivery diagnostics line; no other behaviour of the hooks-fail-open floor changes.
@task_item n=5 part=needs
Order of the events log: two closely spaced hooks' appends must land in events.ndjson in the order the hooks ran; the wrapper's running-turn mark and the fired-wake relabel of the human-prompt wheel take read that order.
@task_item n=6 part=needs
The wrapper's channel server serves one thread per connection; the hook's blocking wait for the reply must not poll the channel and must not hold the wrapper past the hook's deadline.
@task_item n=7 part=needs
Channel framing and frame-client checks the request form must honour: JSON-RPC 2.0 over ndjson, the request envelope with v and sender params, the ok result frame, the max frame bound, and the frame client's server verification and check order before the first frame.
@task_item n=8 part=needs
The send flight guard: a send's paste holds the flight lock for up to the send time bound (5 s); a hook whose frame went out and whose deadline passed must still fail open, and a late append landing out of order is measured at P3.
@task_item n=9 part=needs
Which hook tiers' events travel this path: the sync spine, the ordering spine, the async tier and SessionEnd each appended via hook.event, or appended elsewhere, measured at P3; the dialog tiers' hook.dialog path already waits and is read only for what it shares.
@task_item n=10 part=needs
What depended on fire-and-forget: a wrapper that is gone (a failed connect reads instance-dead, the hook loses the event never the turn), a wrapper paused (frozen, answers nothing within the deadline), and a lost endpoint losing the event rather than the turn.
@task_item n=11 part=needs
A spine hook loses the event and never delays the turn: the wait must never turn into a blocked CLI turn past the deadline.
@task_item n=12 part=needs
Hook output: the hook writes nothing to stderr and only the decision body (none, for event tiers) to stdout; its diagnostics go only to its hook role log file as codes, never content.
@task_item n=13 part=needs
The new detail word joins a closed set of hook-decision / delivery detail words, spelled as a kebab-case wire enum value.
@task_item n=14 part=needs
Mixed-version tolerance across the request form: a hook of the new form talking to a wrapper of the old form (and the reverse, through the pinned copy) must still fail open, and the protocol-version bump rule decides whether the form change bumps the version.
@task_item n=15 part=needs
The five standing wire rows on the hook.event request form (channel methods hook.event, channel hook.event notification, wrapper channel methods hook.event, and the obs-plan and test-plan corr rows) are re-read at P3 as wrap amendments, never edited by the phase.
@task_item n=16 part=needs
The perf gate's own numbers for a spine hook today and the headroom the awaited append leaves under 750 ms are re-measured at P3.
@task_item n=17 part=needs
A deterministic order witness: a test that forces the interleaving of two hook events (through a fake-agent test seam or a held wrapper, never by luck), fails on today's tree for the race's reason and passes once the hook waits; plus a test of the new fail-open word past the deadline.
@task_item n=18 part=needs
The existing strict-order StopFailure cause test is not edited to read counts; a red on that case alone is recorded beside the carry and never re-run for green.
@task_item n=19 part=needs
No live start: no real claude, agy, pi or hermes, no live arm of a rig script, no window, no mutation run; every proof runs against the fake agent.
@task_standing n=1
convention: each new end-to-end test runs against the fake agent in its own isolated viola home, never a live claude
home: established-decisions · ci-cd-approach
@task_standing n=2
convention: a test that freezes a wrapper does it through the one SIGSTOP guard, and its waits share the one root wait bound
home: occupied-resources
@task_standing n=3
convention: a new fake-agent or hook test seam is a named test seam variable, never a configuration channel, and is never read by the product outside test support
home: occupied-resources · conventions
@task_standing n=4
convention: each new diagnostics line is a codes-only process-log line in the role's log file, holding no content
home: cross-cutting-patterns
@task_standing n=5
convention: end-to-end runs carry zero panic lines
home: project-directory-structure
@task_standing n=6
convention: an OS-gated test names its reason
home: cross-cutting-patterns
@task_item n=1 part=not_needed
MCP server rows (tools, tool results, stdin line cap, mcp exit codes): the hook path does not reach the MCP server.
@task_item n=2 part=not_needed
viola verify, the capability ledger stamps and their writer, fixtures and probe directories: no CLI version is verified or stamped here.
@task_item n=3 part=not_needed
Revive, up, adopt and the start order, child argv and child environment rows: no instance is started or resumed.
@task_item n=4 part=not_needed
Hyprland window seam, focus and open rows: no window is touched.
@task_item n=5 part=not_needed
The board and list payload rows, agents listing and session liveness readings: list reads nothing of this change.
@task_item n=6 part=not_needed
Send text normalisation, paste bound, cut mark and send refusal details: what a send types and how it is refused are untouched by the hook's delivery.
@task_item n=7 part=not_needed
Plugin install, marketplace and plugin .mcp.json rows: the installed plugin carries no hooks and is unchanged.
@task_item n=8 part=not_needed
Trust writer code words and the trust record rows: no trust config is written.
@task_item n=9 part=not_needed
Release, deploy, fuzz workspace and weekly advisory rows: no release or fuzz work in this chunk.
@task_item n=10 part=not_needed
Link, unlink, pause, switch and wheel-release channel method rows: their methods are not reached by the hook event path.
@task_item n=11 part=not_needed
config.json keys and the dialog hold seconds: no configuration key is added or read anew.
@task_item n=12 part=not_needed
viola emit and its delivery: Epoch 3 builds it later on this delivery, not here.
