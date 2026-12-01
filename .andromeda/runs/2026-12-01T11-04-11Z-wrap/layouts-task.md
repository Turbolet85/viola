@task_prose part=session
The session changed how the hidden viola hook verb delivers a hook event to the wrapper over the wrapper channel.
A Spine-tier or SessionEnd hook now sends hook.event as a request with an id and waits for the wrapper's null reply, written after the wrapper appends the event, all inside the hook's one 750 ms deadline (the connect's).
An Activity-tier hook (Notification, PostToolUse, PostToolUseFailure) keeps the id-less unanswered notification; the params, the protocol version, the wrapper and the server are unchanged.
Past the deadline the hook fails open with the hook-decision detail deadline, and a fault reply or a reply of another shape fails open channel-unreachable; neither makes the SessionEnd direct append.
Measured: the perf session-start row moved from 2.11 to 13.2 ms mean (max 23.0 ms), every row still below the 1.0 s spine budget; a delivered spine hook writes one more diagnostics line, its channel-response, and its channel-request now carries corr.
Two integration tests now wait for a line before reading (the open case for its window line, the outside-agent-word case for the boot hook's hook-decision line); no assertion moved, and nothing was retired.
@task_file n=1 path=src/cmd/hook.rs
what: the hidden viola hook verb's handler — the hook-event delivery to the wrapper channel, its tier split, its deadline and its fail-open hook-decision details
@task_file n=2 path=tests/cli_open.rs
what: the integration check of viola open — its start, its window placement and the events it records
@task_file n=3 path=tests/hook_agent_kind.rs
what: the integration check of the hook's agent word — the agent kind recorded at a start and the silent exit on a word outside the set
@task_item n=1 part=touches
The hidden viola hook verb's delivery: a Spine or SessionEnd hook's hook.event is now a request answered after the wrapper's append, while the Activity tier stays an id-less notification; any cli-surface row describing what the hook verb sends or waits for.
@task_item n=2 part=touches
The hook's fail-open detail words: deadline is now also written by a spine or SessionEnd hook whose request got no reply by its deadline, and channel-unreachable also by a fault reply, a reply of another shape or a failed read after the frame; any row naming the hook-decision details or the hook's silent fail-open.
@task_item n=3 part=touches
The 750 ms hook deadline now bounds both the connect and, for a request, the reply; any row whose cell holds that 750 ms bound or the 1.0 s or 1.5 s hook budgets (the budgets themselves are unchanged).
@task_item n=4 part=touches
The session-start hook latency moved from 2.11 to 13.2 ms mean, max 23.0 ms, the wrapper's snapshot write now inside the hook's wait; a touch only where a row states a hook time or a per-hook figure.
@task_item n=5 part=touches
The hook's diagnostics lines: a delivered spine or SessionEnd hook adds its channel-response line and its channel-request carries corr; any row stating which lines a hook writes or that hook events carry no id.
@task_item n=6 part=touches
viola open (contract/cli-verbs/open and the viola-open rows): its integration check now waits for the window line before reading events; its output, window placement and parent default are unchanged.
@task_item n=7 part=touches
The hook's agent word and the agent kind recorded at a start: the outside-word case now waits for the boot hook's hook-decision line before its baseline; the silent exit on a word outside the set is unchanged.
@task_item n=1 part=untouched
The viola list board, the BAY line, the --json list document and every board styling, truncation, colour and column decision: nothing of the board's rendering or reading moved.
@task_item n=2 part=untouched
The CLI token rendering rows, the SGR styling, TTY detection and the no-banner, no-spinner, no-pager and no-footer decisions: no human output changed.
@task_item n=3 part=untouched
viola send, its readback mirror, its refusals, hints and --json output, and viola wait, last, answer and switch output: the send and dialog paths are unchanged.
@task_item n=4 part=untouched
viola revive, viola run start output and refusals, viola verify, viola plugin install, viola link and unlink, and the help and per-verb usage rows: none of these verbs moved.
@task_item n=5 part=untouched
The CLI exit codes, the refusal line form, the exit-21 instance-unreachable details and frame-verb hints: the hook still exits silently and no refusal word or code was added.
@task_item n=6 part=untouched
The MCP server and its tools and results, the console surface and its frame floor, keys and redraw, and the web-surface absence: none is reached.
