@task_prose part=session
viola hook now waits for the wrapper's append of a hook event inside its one deadline: a Spine- or SessionEnd-tier hook sends hook.event as a JSON-RPC request with an integer id and reads the wrapper's existing null reply, written after the append, bounded by the hook's 750 ms deadline (the connect's).
An Activity-tier hook (Notification, PostToolUse, PostToolUseFailure) keeps the id-less unanswered notification, as before; the split reads the agent contract's hook tier, with no second word list. Wrapper, server, params shape and protocol version are unchanged; the server still accepts an id-less hook.event.
A spine or SessionEnd hook whose request went out and got no reply by the deadline fails open with hook-decision detail deadline (the word the dialog tier already uses); a fault reply, a reply of another shape or a failed read after the frame fails open channel-unreachable; neither writes the SessionEnd direct append, which now follows only a frame never sent.
A delivered spine or SessionEnd hook writes one more line to its hook diagnostics file: the client's channel-response, its corr the request id, beside its channel-request, which now carries corr too; an Activity-tier hook's lines are unchanged.
Measured: the perf session-start hook mean moved 2.11 to 13.2 ms, max 2.39 to 23.0 ms (the wrapper's snapshot write now inside the hook's wait); every max stays below the spine deadline and every budget; the other hooks stay near 2.3 ms. No schema word, dependency, crate or capability added or retired; the channel client's notification call is kept.
@task_file n=1 path=src/cmd/hook.rs
what: the viola hook command: the hook role that delivers each hook event to the wrapper over the channel, chooses notification or request by hook tier, waits for the reply under the hook deadline, and fails open with its hook-decision detail (deadline, channel-unreachable) and the SessionEnd direct append
@task_file n=2 path=tests/cli_open.rs
what: the integration tests of the viola open verb; their events read now waits for the start's window line in the event stream before reading, no assertion moved
@task_file n=3 path=tests/hook_agent_kind.rs
what: the integration tests of the hook's agent word; the outside-the-set case now waits for the boot hook's session-start hook-decision line before its baseline, no assertion moved
@task_item n=1 part=touches
contract/corr-by-event/channel is stale: a spine or SessionEnd hook's hook.event channel-request and its new client channel-response carry the request id as corr; an Activity-tier hook's hook.event lines carry none.
@task_item n=2 part=touches
contract/diagnostics-line/corr-on-channel-lines is stale the same way: corr now set on a spine or SessionEnd hook's hook.event channel lines, absent on the Activity tier's.
@task_item n=3 part=touches
contract/process-log-corr/channel-request and contract/process-log-corr/channel-response: the per-event corr rule for channel lines now covers the hook's hook.event request and its reply line, by tier.
@task_item n=4 part=touches
contract/diag-line-fields/channel-request, contract/diag-line-fields/channel-response and contract/channel-lines/fields: the hook role now writes a client channel-response line for a spine or SessionEnd hook.event; check what the rows say of which roles and methods write the pair.
@task_item n=5 part=touches
decision/channel-response-always-logged: the hook's hook.event, previously unanswered, now has a reply and so a channel-response line on the spine and SessionEnd tiers; the Activity tier still has none.
@task_item n=6 part=touches
contract/hook-decision-detail/fail-open-codes: the deadline detail, until now the dialog tier's, is also written by a spine or SessionEnd hook whose request got no reply by its deadline.
@task_item n=7 part=touches
contract/hook-decision-detail/channel-unreachable and contract/hook-decision/channel-unreachable: channel-unreachable is now also written for a fault reply, a reply of another shape, or a failed read after the frame; a row beside them for the spine deadline detail is owed.
@task_item n=8 part=touches
contract/hook-decision/deadline-hit: the dialog hook-decision deadline row; the same deadline word now reaches spine and SessionEnd hook-decision lines; check whether the row confines it to the dialog tier.
@task_item n=9 part=touches
decision/hook-fail-open-logged-to-hook-file, decision/hook-fail-open-silent and contract/hook-fail-open/exit: two new fail-open paths (no reply by the deadline, a bad reply) still exit 0 silently with one hook-decision line in the hook file; check the rows' lists of fail-open causes.
@task_item n=10 part=touches
contract/diagnostics-files/hook and decision/hook-lines-required: a delivered spine or SessionEnd hook's hook file now holds one more line (the client channel-response) beside hook-invoked, channel-request and hook-decision.
@task_item n=11 part=touches
decision/channel-json-rpc-over-ndjson and contract/json-rpc-frame/id: hook.event is now a request with an integer id (1 on each hook's fresh connection) on the spine and SessionEnd tiers, and stays an id-less notification on the Activity tier.
@task_item n=12 part=touches
decision/hook-correlation-by-fields, contract/corr-by-event/hook and decision/channel-join-key-conn-corr: the hook's channel lines now join to the wrapper's by the request id as corr where they did not before; indirect, through the hook role's delivery.
@task_item n=13 part=touches
decision/peer-replies-screened-as-code-words, decision/single-sanitising-fault-reader and decision/clients-screen-peer-replies-to-code-words: the hook is a new reader of a peer reply, which it reads only as closed values through the one sanitising fault reader and a result member check.
@task_item n=14 part=touches
decision/deterministic-event-emission and decision/deterministic-emission: the CLI's sequential spine hooks now land in the event stream in order, since each waits for the wrapper's append; the Activity tier's lines and an append held past the deadline are not ordered (the residual stays open, narrowed).
@task_item n=15 part=touches
decision/hook-latency-budget, decision/spine-hook-budget, decision/session-end-hook-budget and decision/hook-obs-overhead-budget: the hook now waits for the wrapper's reply inside these budgets; the 1.0 s and session-end bounds are unchanged and every measured max (session-start 23.0 ms) stays inside them.
@task_item n=16 part=touches
decision/spine-hook-perf-gate, decision/session-end-perf-gate, decision/hook-perf-budgets-timed and decision/perf-gate-max-sample: the perf gate read breaches none with the session-start max at 23.0 ms; no row states a per-hook figure, so only the bounds are read against it.
@task_item n=17 part=touches
decision/no-sleep-based-log-waits: two integration tests now wait for a named log or event line through the test support's waiters before reading, in line with the rule; indirect, through the tests changed.
@task_fact n=1 slug=log-coverage
fact: The hook-decision detail deadline is written by a spine or SessionEnd hook whose hook.event request went out and got no reply by the hook's 750 ms deadline; the hook fails open and writes no SessionEnd direct append.
@task_fact n=2 slug=log-coverage
fact: A spine or SessionEnd hook that gets a fault reply, a reply of another shape, or a failed read after its frame fails open with channel-unreachable and writes no SessionEnd direct append; the SessionEnd direct append follows only a frame never sent.
@task_fact n=3 slug=trace-context-propagation
fact: Only the hooks the CLI waits on (Spine and SessionEnd tiers) send hook.event as a request and wait for the wrapper's reply written after the append; the Activity tier keeps the id-less unanswered notification, the split read from the agent contract's hook tier with no second word list.
@task_item n=1 part=untouched
The diagnostic line schema and its additive-only rules: no schema word was added or changed; the deadline detail word already stood in the enum.
@task_item n=2 part=untouched
PII, scrubbing and NEVER-log rows: nothing of the wrapper's reply reaches a line, and hook params and the transcript field are unchanged in shape.
@task_item n=3 part=untouched
The MCP server, its tools, stdin and call-deadline rows: the MCP role was not changed.
@task_item n=4 part=untouched
The send, wait, last, wheel, link and dialog paths, their spans and log fields: none changed; the dialog hook tier keeps its own deadline behaviour.
@task_item n=5 part=untouched
The run start, its spans, its process-exit detail codes and the wrapper's server side: the wrapper still replies null after its append and still accepts an id-less hook.event.
@task_item n=6 part=untouched
Panic capture, error reporting, exporters, OTel and the absences of network egress and telemetry receivers: no change reaches them.
@task_item n=7 part=untouched
Obs dependencies, banned crates, CI jobs, secret scan and artifact upload rows: no dependency, crate, job or gate surface was added or changed.
@task_item n=8 part=untouched
Service identity, config.json keys, home resolution, strict-modes and socket-directory refusal rows: untouched.
