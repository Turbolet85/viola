@task_prose part=session
viola hook now waits for the wrapper's append of hook.event inside its one deadline (start + 750 ms, the connect's) for the Spine and SessionEnd tiers: it sends hook.event as a JSON-RPC request with an integer id and reads the wrapper's existing null reply, written after the append.
Activity-tier hooks (Notification, PostToolUse, PostToolUseFailure) keep the id-less, unanswered notification; the split reads the contract's closed hook-tier enum, no second word list.
A request sent and unanswered by the deadline fails open with the hook-decision detail deadline (a word already in the diagnostics schema, the dialog tier's); a fault reply, a reply of another shape or a failed read after the frame fails open channel-unreachable; in both a SessionEnd hook makes no direct append, which it now makes only when the frame was never sent.
The params (ts, event, the session-start-only transcript) and the protocol v are unchanged; the wrapper and the server are unchanged and still accept an id-less hook.event; no crate, dependency, schema or config moved, and the channel client's notify call was kept, its retirement withdrawn.
Measured: a delivered spine hook writes one more diagnostics line (the client's channel-response, corr the request id); the perf session-start mean moved 2.11 to 13.2 ms (max 23.0 ms), every hook still below the spine deadline; no capability is claimed.
@task_file n=1 path=src/cmd/hook.rs
what: edited — viola hook, the Claude Code hook entry point: its fail-open delivery of hook.event over the wrapper channel, its hook-decision diagnostics detail, the SessionEnd direct append, and its unit tests
@task_file n=2 path=tests/cli_open.rs
what: edited — the integration test of viola open, its events read now waits for the start's window line; no assertion moved
@task_file n=3 path=tests/hook_agent_kind.rs
what: edited — the integration test of the hook's recorded agent kind, its outside-word case now waits for the boot hook's hook-decision line; no assertion moved
@task_item n=1 part=touches
contract/wrapper-channel-methods/hook-event is stale: a Spine or SessionEnd hook's hook.event is now a request with an id, answered null after the wrapper's append, while an Activity-tier hook's stays the id-less notification; params and v unchanged.
@task_item n=2 part=touches
contract/hook-decision-detail/channel-unreachable gains causes: a fault reply, a reply of another shape, or a failed read after the frame now write it too, and a new deadline detail row belongs beside it.
@task_item n=3 part=touches
decision/client-verifies-server-before-frame: its why says hook.event notifications carry prompt text, now true of the Activity tier only; its rule is unchanged and the word may be tightened.
@task_item n=4 part=touches
decision/new-listener-needs-log-entry and decision/switch-method-behind-ipc-controls: the request form of hook.event is a changed channel method use owed a Security Decisions Log entry mapping it to the IPC controls.
@task_item n=5 part=touches
decision/hook-fails-open, decision/hooks-fail-open and decision/refusals-never-block-human: the hook now also fails open on a request unanswered by its 750 ms deadline, so a wait on the wrapper's append never blocks the human past that bound.
@task_item n=6 part=touches
decision/hook-silent-exit-zero and decision/hook-silent-and-exit-zero: the new deadline and fault paths still write no stderr and exit zero; rows over the hook's exit behaviour may be checked against them.
@task_item n=7 part=touches
decision/client-reads-closed-values-only, decision/client-reply-code-words-only and decision/channel-faults-sanitised: the hook now reads a reply to hook.event, only as closed values through the sanitised fault check and a result member check; nothing of the reply reaches a line.
@task_item n=8 part=touches
contract/channel-fault/-32603 and contract/channel-errors/-32603: a fault reply to a spine or SessionEnd hook.event request now fails the hook open as channel-unreachable.
@task_item n=9 part=touches
contract/channel-frames/hook-event-revalidation and decision/invalid-hook-frames-dropped: a hook.event frame may now carry an id; the wrapper's re-validation and the id-less acceptance are unchanged.
@task_item n=10 part=touches
decision/hook-dialog-reply-read-bound, decision/max-frame-shared-cap and decision/reads-capped-at-max-frame: the spine hook now reads a reply like the dialog tier does, bounded by the same deadline and the client's shared frame cap.
@task_item n=11 part=touches
contract/server-verify-refusal/hook, contract/socket-dir-refusal/hook and decision/hook-refusals-write-no-frame: these refusals are the not-sent case, the only case in which a SessionEnd hook still makes its direct append.
@task_item n=12 part=touches
decision/checks-at-seams-not-channel-client, decision/client-seam-check-order and decision/frame-connect-check-order: the hook's delivery now goes through the client's request-with-deadline call; its checks before the frame stay in their order.
@task_item n=13 part=touches
decision/hook-payload-is-content and decision/transcript-path-redacted: the hook.event params, prompt text and the session-start transcript among them, are unchanged in shape; the diagnostics pair now adds a channel-response line carrying only corr.
@task_item n=14 part=touches
decision/hook-strict-check-first, decision/hook-instance-check-first and decision/hook-strict-modes-first: rules over the hook component this session edited; their order before any read is unchanged.
@task_fact n=1 slug=error-handling
fact: The hook-decision detail deadline is also written by a Spine or SessionEnd hook whose hook.event request went out and got no reply by its 750 ms deadline; the hook fails open and a SessionEnd hook makes no direct append.
@task_fact n=2 slug=error-handling
fact: Once a hook.event frame is sent, a SessionEnd hook makes no direct append of its own whatever the outcome; the direct append is made only when the frame was never sent.
@task_fact n=3 slug=threat-model-summary
fact: The request form of hook.event (Spine and SessionEnd tiers, answered null after the wrapper's append) sits behind the same IPC controls as the notification: server verified before the frame, peer euid, frame cap, wrapper re-validation; the Activity tier keeps the id-less notification, which the server still accepts.
@task_fact n=4 slug=input-validation
fact: Which hooks wait for the append is read from the contract's closed hook-tier enum only (Spine and SessionEnd wait, Activity does not), with no second list of event words.
@task_item n=1 part=untouched
Dependency security, toolchain pins, CI workflow, cargo-deny, zizmor and release rows: no dependency, tool, workflow or release step moved.
@task_item n=2 part=untouched
Secret management and credential stripping of the claude child: no environment, credential or child launch rule changed.
@task_item n=3 part=untouched
MCP tools, the MCP stdin cap and MCP error rows, and the rmcp feature rows: the MCP server is unchanged.
@task_item n=4 part=untouched
Send, answer, paste text, release, pause, link, unlink, switch, wait and last methods and their refusals: no other channel method changed.
@task_item n=5 part=untouched
Wrapper-side rows: the wrapper and the channel server are unchanged, still append before replying and still accept an id-less hook.event; the socket directory, bind, chmod and peer-euid checks are unchanged.
@task_item n=6 part=untouched
Data protection rows on pinned copies, plugin files, fixtures, verify probes, event log rotation and state file modes: nothing stored or written there changed; the diagnostics schema is untouched.
@task_item n=7 part=untouched
Absence rows (network, hosting, secrets, accounts, database, webhook): no capability was added or removed.
@task_item n=8 part=untouched
The hook's connect deadline and spine budgets as values: 750 ms and 1.0 s stand unchanged; no row states a per-hook or session-start time.
