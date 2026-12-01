@task_prose part=chunk
viola hook's event path stops notifying hook.event fire-and-forget: it sends hook.event as a channel request bounded by the hook's 750 ms deadline and exits only once the wrapper has answered after appending the event to events.ndjson.
Two back-to-back hook events then land in the events log in the order their hooks ran, mending the product hook-order race.
Past the deadline, or with no answer, the hook fails open exactly as today (exit 0, no stream byte) and records one new, closed fail-open detail word.
It adds a deterministic witness of the order that fails on today's tree for the race's own reason, and keeps the existing strict-order hook case as the witness the product mends.
At P3 it measures the wrapper's reply to a hook.event request, the hook's time budget against the spine hook perf gate, and what else depended on the old fire-and-forget.
@task_file n=1 path=src/cmd/hook.rs mark=edits
what: the viola hook role, its event path's delivery of hook.event over the channel, its deadline and its fail-open floor — edits: the deliver path (notification replaced by a request awaiting the reply), the new fail-open arm for an unanswered request
@task_file n=2 path=tests/hook_events.rs mark=re-reads
what: the hook integration check that names the cause of each CLI error word in strict events-log order, kept strict and never edited to read counts
@task_item n=1 part=needs
The hook's hook.event delivery changes from a fire-and-forget channel notification to a JSON-RPC request with an id that waits for the wrapper's reply; the reply crossing back to the hook is the one widening the operator's word covers, and any further widening stops.
@task_item n=2 part=needs
The wrapper's existing null reply, given after the append to events.ndjson, is the acknowledgement the hook waits on; what the wrapper appends and the event line's shape do not change.
@task_item n=3 part=needs
Order of the events log: two closely spaced hooks' events must land in the order the hooks ran, since the start's product order and the wrapper's turn and wheel logic read that order from the events log.
@task_item n=4 part=needs
The hook's latency budget: the awaited append must fit inside the 750 ms hook deadline and the spine hook budget the perf gate asserts on the maximum sample; each spine hook gets slower within that bound.
@task_item n=5 part=needs
The new fail-open arm: an unanswered request within the deadline exits 0 with no stdout or stderr byte and writes one closed detail word on the hook-decision line, beside the existing fail-open codes such as channel-unreachable; no other behaviour of the fail-open floor changes.
@task_item n=6 part=needs
The new detail word is a closed code with no path or pid, added to the diagnostic line's closed enums additively, so the diagnostics schema and the event enum still match.
@task_item n=7 part=needs
The hook stays silent: exit 0 always, nothing on stderr, stdout carries the decision body only, and a hook log write failure is swallowed.
@task_item n=8 part=needs
The hook's channel lines: a request now pairs a channel-request with a channel-response line on the hook side, correlated by corr and conn, carrying no params or result bodies.
@task_item n=9 part=needs
The hook reading a peer reply: the server is verified before any frame, and the reply is screened to code words and a fixed fault, never echoed raw.
@task_item n=10 part=needs
A wrapper that is gone, paused, or slow (a send's paste holding the flight guard) must leave the hook failing open inside its deadline; the hook adds no retry.
@task_item n=11 part=needs
The hook's spans and lines: the hook span chain, hook-invoked and hook-decision lines with their duration_ms and corr, emitted through the single obs event macro with one write per line.
@task_item n=12 part=needs
The order witness test forces the interleaving deterministically, never by luck, timing or sleep-based waits on the log, and fails on today's tree for the race's own reason.
@task_item n=13 part=needs
The dialog tiers' hook.dialog path, which already waits, is re-read only to see what delivery it shares; its own deadline_hit and dialog lines stay as they are.
@task_item n=14 part=needs
No live start: tests run against the fake agent only; no real claude, agy, pi or hermes, no window, no mutation run.
@task_standing n=1
convention: every new integration test keeps its home under the single scanned test-home root and keeps it until the gate steps run
home: ci-integration
@task_standing n=2
convention: every diagnostics line a new test drives is schema-checked against the diagnostic line schema in integration and E2E tests
home: ci-integration
@task_standing n=3
convention: a new test waits on a log or event line by reading it, never by sleeping, and no test or code path adds a retry
home: slo-invariants-telemetry-budgets
@task_item n=1 part=not_needed
The MCP stdio server's tools, frames, stdin limits and refusal bodies: the chunk does not touch viola mcp.
@task_item n=2 part=not_needed
The viola run start path: its start spans and attributes, start refusal exit details, pinned copy, version gate and window step; the chunk changes no start.
@task_item n=3 part=not_needed
The confirmed send path's own lines, spans, confirm window and send-refused details, and viola emit: the chunk builds the hook's delivery only.
@task_item n=4 part=not_needed
viola verify, the agents probe and version probe, revive and adopt: their spawn subjects, process-exit details and parse-rejected lines are untouched.
@task_item n=5 part=not_needed
State recovery and snapshot replay, the heartbeat file and list liveness: nothing the hook delivers changes them.
@task_item n=6 part=not_needed
Error reporters, OTel exporters, Sentry, network egress and hosted deployment absences: the chunk adds no exporter or endpoint.
@task_item n=7 part=not_needed
The PII and CI upload regime: secret scan, artifact retention, fuzz and mutation upload rules; the chunk adds no upload or artifact.
@task_item n=8 part=not_needed
The console's action, frame and key lines and the agent-run logs and status output: the chunk does not reach them.
