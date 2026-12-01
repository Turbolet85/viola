@task_prose part=session
The session changed how a spine or SessionEnd hook sends to its wrapper: once connected, the hook always writes its frame, even when its 750 ms budget ran out before the request went out; only the reply wait stays bounded by that deadline, so the deadline word now means sent, no reply.
It added a send bound on that write: a 500 ms send timeout (SEND_DEADLINE, below the 1 s spine deadline) cuts each blocked send that moves no byte; a cut write fails open under a new hook-decision detail word send-deadline, with no direct append. Measured: the bound is per blocked send, not 500 ms in total; a slowly but steadily reading wrapper can hold the write longer.
Measured too: a SessionEnd frame is tiny (its data is empty), so a SessionEnd reaches deadline and channel-unreachable, never send-deadline.
It added a new channel error variant for a write not done in time, whose message interpolates nothing.
In the diagnostics line schema it retired the parser words prompt-submitted and paste-text (11 to 9, none emitted them) and the hook-decision detail words strict-modes-failed and unverified-cli (no hook arm writes them; they still stand on other lines), and added send-deadline (8 to 7); contract tests now hold the process, parser and hook-decision detail enums equal to the literals the code emits.
No new process role, child subject or emitted-kind word was admitted to the schema; those are carried to later chunks.
@task_file n=1 path=crates/viola-channel/src/client.rs
what: the wrapper channel's frame-writing client in viola-channel: the request with a deadline that hooks use to deliver hook.event and hook.dialog frames, now writing the frame first under a send bound and mapping a timed-out write to its own error
@task_file n=2 path=crates/viola-channel/src/lib.rs
what: the viola-channel crate root: its one thiserror error enum (gaining the send-deadline variant) and the crate's public exports (the send bound constant)
@task_file n=3 path=src/cmd/hook.rs
what: the viola hook command in the root bin: the hook that fails open, its tiers (ordering spine, SessionEnd, sync with a decision), its delivery to the wrapper and its dialog ask, and the hook-decision detail words it writes to diagnostics
@task_file n=4 path=schemas/diag-line.v1.json
what: the diagnostics line schema: the home-level process-log line format with its closed enums for process role, parse-rejected parser and hook-decision detail
@task_file n=5 path=tests/contract_diag_schema.rs
what: the contract check that the diagnostics schemas equal what the code emits: the event enum, the process roles, the parser words and the hook-decision detail words
@task_item n=1 part=touches
decision/hook-connect-deadline: the 750 ms now bounds only the reply wait once connected; the frame is written whatever the deadline left, and a 500 ms send bound per blocked send is added beside it.
@task_item n=2 part=touches
decision/spine-hook-loses-event-not-turn: narrowed; once connected a spine hook always writes its frame, so a budget spent before the request no longer loses the event, while a write cut at the send bound still fails open.
@task_item n=3 part=touches
decision/sync-hooks-wait-for-the-append: the frame is written before the bounded wait; a write cut at the send bound fails open with send-deadline and makes no direct append.
@task_item n=4 part=touches
contract/hook-tiers/ordering-spine: its except for a start whose checks or write run past the deadline moves: the write now goes out and only the reply wait is cut.
@task_item n=5 part=touches
contract/hook-tiers/session-end and decision/session-end-budget-never-raised: a SessionEnd reaches deadline (sent, no reply, no direct append) and channel-unreachable (its direct append), never send-deadline; its budget is unchanged.
@task_item n=6 part=touches
decision/spine-deadline: every ordering-spine hook finishing within 1 s now rests on a send bound per blocked send, not a total bound on the write; a slowly reading wrapper can hold the write past 500 ms.
@task_item n=7 part=touches
decision/hooks-fail-open and decision/hook-fails-open: a new fail-open cause, the write cut at the send bound, read under the new detail word send-deadline.
@task_item n=8 part=touches
contract/hook-decision-detail/socket-dir-refused and its family: the hook-decision detail enum becomes the closed seven written words, gaining send-deadline and losing strict-modes-failed and unverified-cli.
@task_item n=9 part=touches
contract/diag-line/format and contract/diagnostics-lines/process-log-line: the line schema's parser enum loses prompt-submitted and paste-text (11 to 9) and its hook-decision detail enum changes as above; the process enum stays at five roles.
@task_item n=10 part=touches
decision/thiserror-messages-interpolate-nothing and decision/one-error-enum-per-crate: viola-channel's error enum gains a variant for a frame not written in time, its message interpolating nothing.
@task_item n=11 part=touches
decision/refusal-details-closed-set and decision/wire-enum-values-kebab-case: a new closed kebab-case word send-deadline joins the hook-decision details.
@task_item n=12 part=touches
decision/channel-blocks-never-polls and decision/interprocess-local-socket-channel: the client now sets a send timeout on the local socket stream and writes on the calling thread, reading the reply on a helper thread bounded by the deadline.
@task_item n=13 part=touches
decision/codes-only-process-logs and decision/hook-never-writes-stderr: the hook logs send-deadline as a code only to diagnostics; the channel client logs its channel-request on the calling thread and a channel-response on a failed write.
@task_item n=14 part=touches
decision/lost-endpoint-loses-event and decision/connect-failure-dead-closed-stream-lost: read beside the new cause, a connected stream whose write is cut, which reads send-deadline rather than an unreachable endpoint.
@task_fact n=1 slug=established-decisions
fact: Once connected, a spine or SessionEnd hook always writes its frame; only the reply wait is bounded by the hook deadline, and the deadline word means sent, no reply.
@task_fact n=2 slug=established-decisions
fact: The hook's write to its wrapper is bounded by a 500 ms send timeout that cuts each blocked send moving no byte, not the write in total; a cut write fails open with send-deadline and no direct append.
@task_fact n=3 slug=established-decisions
fact: A SessionEnd frame never blocks on a never-read wrapper, so a SessionEnd reaches deadline or channel-unreachable, never send-deadline.
@task_fact n=4 slug=occupied-resources
fact: hook-decision detail send-deadline: the hook's frame write to its wrapper was cut at the send bound; the hook failed open.
@task_fact n=5 slug=occupied-resources
fact: The diagnostics line schema's process, parser and hook-decision detail enums are kept equal to the literals the code emits: five process roles, nine parser words, seven hook-decision details; strict-modes-failed and unverified-cli are no hook-decision detail.
@task_item n=1 part=untouched
The wheel, its claims, release and human takes: no wheel rule moved.
@task_item n=2 part=untouched
The send path to the child: paste bound, bracketed paste, send confirmation and refusals; the paste-text rows stand, only a diagnostics parser word of that name left the schema.
@task_item n=3 part=untouched
CLI verbs, CLI exit codes and the --json documents, MCP tools and their results: no verb, code or document changed.
@task_item n=4 part=untouched
State on disk: events log, instance snapshot, ledger stamps, config.json keys and the replay: none changed.
@task_item n=5 part=untouched
verify, the capability ledger and its probes, the pinned copy, plugin install and Hyprland window features: not reached.
@task_item n=6 part=untouched
Build system, CI/CD, dependency policy and crate dependency direction: no dependency, crate, feature or gate added.
@task_item n=7 part=untouched
Names: no binary, crate, command or environment variable name taken or freed.
