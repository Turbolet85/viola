@task_prose part=session
The viola hook verb now waits for the wrapper's append of each spine-tier and SessionEnd hook event: it sends hook.event as a request with an id and reads the wrapper's null reply, written after the append, inside the hook's one 750 ms deadline (the connect's).
The async-tier hooks (Notification, PostToolUse, PostToolUseFailure) keep the id-less, unanswered hook.event notification, as before; the params, the protocol version, the wrapper and the server are unchanged.
A spine or SessionEnd hook whose request went out and got no reply by its deadline fails open with the hook-decision detail deadline (a word already in the diagnostics schema's enum) and makes no SessionEnd direct append; a fault reply, a reply of another shape or a failed read fails open with channel-unreachable.
A delivered spine or SessionEnd hook writes one more diagnostics line, the client's channel-response, and its channel-request now carries the request id as corr; the perf session-start row moved 2.11 to 13.2 ms mean (max 23.0 ms), every budget unchanged and unbreached.
The retirement of the channel client's notify call was withdrawn and undone; two integration tests gained waits for a log line before reading, no assertion moved; an intermittent red of the every-event hook test stays open and unmeasured.
@task_file n=1 path=src/cmd/hook.rs
what: the viola hook verb, the plugin's hook entry that delivers each hook event to the wrapper over the IPC channel under its deadline and fails open with a hook-decision detail
@task_file n=2 path=tests/cli_open.rs
what: the viola open integration tests, reading the start's window line from the event log
@task_file n=3 path=tests/hook_agent_kind.rs
what: the viola hook integration tests for the agent word and kind, including the agent word outside the set that exits silently
@task_item n=1 part=touches
The viola hook event and dialog call contracts (server not the recorded wrapper, socket directory failure, strict-modes failure): the hook call they govern now waits for a reply on the spine and SessionEnd tiers; their refusal-before-any-frame rules are unchanged, check they still read true.
@task_item n=2 part=touches
Plugin and IPC channel not assertable: the change is wholly inside the hook-to-wrapper IPC channel (hook.event as a request for the spine and SessionEnd tiers); the decision's scope stands but its channel now carries a reply.
@task_item n=3 part=touches
Time bounds fall on the driver only, and time bounds never fall on the human: the hook's new wait for the append is bounded by the hook's 750 ms deadline and fails open, a bound on the driver, never on the human.
@task_item n=4 part=touches
The absence of a time limit on the user: the new reply wait is a bound on the hook process, not on the user; no timeout-extension component is added.
@task_item n=5 part=touches
No harsh timeouts without warning: a hook past its deadline now fails open silently with the hook-decision detail deadline in diagnostics, nothing printed to the human.
@task_item n=6 part=touches
Run diagnostics never reach the terminal, and zero viola bytes on the terminal: the new channel-response diagnostics line and the deadline hook-decision line go to the diagnostics files only.
@task_item n=7 part=touches
The claude agents read fails open: any a11y-plan row naming the hook's fail-open words (channel-unreachable, deadline) now has the spine path also writing deadline, and channel-unreachable also on a fault or malformed reply.
@task_item n=8 part=touches
Zero flakiness, no retries: the intermittent red of the every-registered-event hook test stays open and unmeasured, carried rather than retried or closed by a green.
@task_item n=9 part=touches
Peer replies screened to code words: the hook now reads the wrapper's reply, only as closed values through the channel's sanitised fault and a result member check; nothing of the reply reaches a line.
@task_item n=10 part=touches
Human keystrokes never blocked and human key takes the wheel: the spine hooks the CLI awaits now wait on the wrapper's append, but the hook runs off the human's terminal and is bounded; no human input path is reached.
@task_item n=1 part=untouched
The viola list board, its caption, colour, SGR, dim and NAME truncation rows: no board output changed.
@task_item n=2 part=untouched
CLI refusal layout, unable and hint lines, reason codes, exit codes and --json failure documents: no refusal, code word or exit code was added or changed.
@task_item n=3 part=untouched
The viola run TUI passthrough rows (entry, vendor content, focus, mouse and resize sequences, feed panic): the PTY path is unchanged.
@task_item n=4 part=untouched
viola revive, link, unlink, switch, up, verify, wait and plugin install output contracts: none of those verbs changed.
@task_item n=5 part=untouched
viola --help rows, fixed CLI strings and copy from design: no help text or fixed string changed.
@task_item n=6 part=untouched
Screen-reader targets and manual Orca and keyboard passes, and the absences of a web or graphical frontend, touch surface and internationalization.
@task_item n=7 part=untouched
CI integration and gate decisions (a11y cases inside the coverage suite, gate breach fails the build, no own artifact): no gate or harness surface changed.
@task_item n=8 part=untouched
The fleet console rows (editing line, gutter mark, key labels, no key trap): the console is not reached.
