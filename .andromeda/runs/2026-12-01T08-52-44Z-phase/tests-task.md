@task_prose part=chunk
`viola hook`'s event path stops notifying `hook.event` fire-and-forget: it sends `hook.event` as a channel request and exits only once the wrapper answers after appending the event to events.ndjson, inside the hook's 750 ms deadline.
Two back-to-back hook events then land in the events log in the order their hooks ran, mending the product hook-order race (residual res-wmwjrte7).
Past the deadline or with no answer the hook fails open exactly as today (exit 0, no stdout or stderr byte) and records one new, closed fail-open detail word on its hook-decision / delivery log line.
It adds a deterministic witness of the order (fails on today's tree by forcing the interleaving, passes once the hook waits) and keeps the existing strict-order case as the witness the product mends.
P3 re-measures the wrapper's answer to a hook.event request, the flight-guard case, the spine hooks' perf headroom and what depended on fire-and-forget.
@task_file n=1 path=src/cmd/hook.rs mark=edits
what: the viola hook exec-form entry point, its event delivery to the wrapper channel, its deadline and its fail-open floor — edits: the deliver path (hook.event sent as a request bounded by the hook deadline, waiting on the wrapper's reply) and a new fail-open arm for an unanswered request
@task_file n=2 path=tests/hook_events.rs mark=re-reads
what: the hook event integration case hook_stop_failure_names_the_cause_of_each_cli_error_word, which keeps its strict order of the cause words in the events log and becomes the witness the product mends
@task_item n=1 part=needs
The wrapper channel's request form for hook.event: the hook sends a JSON-RPC request with an id in place of a notification and reads the wrapper's success reply; the request crosses the hook-to-wrapper boundary and a reply now crosses back to the hook.
@task_item n=2 part=needs
The wrapper's existing answer to a hook.event request: a null result given only after the event is appended to events.ndjson, which is the acknowledgement the hook waits on before it exits; what the wrapper appends and the event line's shape do not change.
@task_item n=3 part=needs
The order of hook events in the instance event log: two closely spaced hooks' records land in events.ndjson in the order their hooks ran, since each hook exits only after its own append.
@task_item n=4 part=needs
The hook's deadline: the whole request and its wait are bounded by the spine deadline taken from the product constant (750 ms), with the connect deadline staying below it, and the deadline asserted at unit speed through the hook driven under an Instant deadline, never by wall-clock sleeps.
@task_item n=5 part=needs
The new fail-open arm: a hook whose request goes unanswered within its deadline, or whose wrapper never answers, exits 0 with no stdout or stderr byte, exactly the existing hooks-fail-open floor; no other arm of that floor changes.
@task_item n=6 part=needs
The new closed fail-open detail word recorded on the hook's hook-decision / delivery process log line: a code word added to a closed set, so it changes only by decision, and the line stays codes-only with its corr defined.
@task_item n=7 part=needs
The channel-request and channel-response process log lines the wrapper writes for a hook.event now sent as a request: their corr and detail as the log event corr rows define them for a request that is answered.
@task_item n=8 part=needs
The performance budgets of the spine hooks (session-start, user-prompt-submit, stop) and of pre-tool-use and session-end: each spine hook now waits for the append, so it is slower but must stay inside its deadline under the hyperfine max gate timing the real hook path; P3 measures the headroom.
@task_item n=9 part=needs
A deterministic witness of the order: a new test that forces the interleaving of two hook events so it fails on today's tree for the race's own reason and passes once the hook waits, never by luck, sleeps or retries.
@task_item n=10 part=needs
The existing strict-order case keeps its strict order and is not rewritten to read counts; a red on it alone is recorded beside the carry and never re-run for green.
@task_item n=11 part=needs
The wrapper's turn and wheel logic reads the events log order: the running-turn mark and the fired-wake relabel of a human prompt that confirms a wheel take (a fired scheduled wake keeps the driver's wheel) are what a reversed pair would mislabel.
@task_item n=12 part=needs
The checks the hook makes before any frame still come first on the request path: instance check, socket directory check and server identity verified before any frame, so the hook writes no frame to an impostor server and fails open on it.
@task_item n=13 part=needs
A wrapper that is gone, killed or paused while a hook waits: the request path must not block past the deadline and falls to the fail-open arm, with the hook-decision record naming its instance-unreachable cause where one applies.
@task_item n=14 part=needs
A send's paste holding the wrapper's flight guard for up to 5 s: what a hook does when its frame went out and its deadline passes, and whether a late append still lands out of order (measured at P3, not assumed).
@task_item n=15 part=needs
Hook tiers whose event is appended elsewhere: SessionEnd's fallback to a direct append when the wrapper is unreachable, and whether every hook tier's event goes through the hook.event path (measured at P3).
@task_item n=16 part=needs
Hook tests run the real viola binary against a live test wrapper over the fake agent, which fires the hooks with recorded stdin payloads; the deadline is reached by the hook's own Instant deadline driver and wrapper deadlines through the injected clock.
@task_item n=17 part=needs
No live start: no real claude or other agent CLI, no live arm of a live-rig script, no window and no mutation run; every proof stays on the fake agent.
@task_standing n=1
convention: every new test function is named by the test function naming rule and table cases kept in rstest
home: 2-test-strategy
@task_standing n=2
convention: every new test synchronises on logged events and never on sleeps or retries
home: 2-test-strategy · test-strategy
@task_standing n=3
convention: every new integration test creates its own fresh private home and drops inherited env of a test-started viola
home: 5-integration-test-strategy · integration-test-strategy
@task_standing n=4
convention: every new test oracle is written as a literal and asserts on the contract, never fixture internals or Debug strings
home: 11-test-anti-patterns-never-do-these
@task_standing n=5
convention: every long-lived test wrapper is spawned tied and held in a Drop guard
home: integration-test-strategy
@task_standing n=6
convention: every new log line is a structured JSON process log line carrying no secrets
home: log-format
@task_item n=1 part=not_needed
MCP server, tool, tools/list and MCP reply-screen contracts: the chunk changes no MCP surface.
@task_item n=2 part=not_needed
revive refusal codes, revive exit codes and revive human or --json output: revive is untouched.
@task_item n=3 part=not_needed
viola list board, list --json fields and list row escaping: no listing behaviour changes.
@task_item n=4 part=not_needed
viola verify output, stamps, ledger probes and fixture recording or scrubbing by verify: no verify behaviour or recorded fixture changes.
@task_item n=5 part=not_needed
Harness CLI, session record, boot, cleanup, status document and pre-push contracts: the harness commands are not changed.
@task_item n=6 part=not_needed
CI artifacts, supply-chain, cargo-deny, zizmor and workflow permission rows: no workflow or dependency changes.
@task_item n=7 part=not_needed
Link and unlink channel methods and their event records: the chunk sends no link frame.
@task_item n=8 part=not_needed
Fuzz targets, fuzz corpora and property tests over parser surfaces: no parser surface is added or changed.
@task_item n=9 part=not_needed
Live rig readings, real window placement, raise, re-open and console live readings: the chunk makes no live start.
@task_item n=10 part=not_needed
viola send refusal words, send confirmation window and the send result documents: the send verb's outcomes do not change.
