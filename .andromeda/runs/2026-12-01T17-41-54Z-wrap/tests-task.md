@task_prose part=session
Once connected, a spine hook now always writes its channel frame, even when its 750 ms budget ran out before the request; the connect deadline bounds only the reply wait, so the hook-decision detail deadline now means sent, no reply.
A new channel send bound SEND_DEADLINE (500 ms) is the stream's send timeout: each blocked send that moves no byte is cut at 500 ms; it is not a total bound on the write (a slow steady reader can hold it longer), and the total bound is owed, not built.
A write cut at the send bound fails open with a new hook-decision detail word send-deadline (spine and dialog arms) and makes no direct append; a SessionEnd's frame is tiny, so it reaches deadline or channel-unreachable, never send-deadline.
The diagnostics line schema's closed enums now equal the product's literals: the parse-rejected parser enum went 11 to 9 words (prompt-submitted and paste-text retired, no emitter), the hook-decision detail enum 8 to 7 words (strict-modes-failed and unverified-cli retired, send-deadline added), and the process enum is held equal to a five-role literal.
The folded CI red of the wait human-lines case (a spine hook that wrote no frame) is met by its measured cause; CI green, checks 7 of 7.
@task_file n=1 path=crates/viola-channel/src/client.rs
what: the wrapper channel sync client: its request with a deadline, which now writes the frame on the calling thread under the send bound and waits for the reply bounded by the deadline, logging channel-request and channel-response; plus the channel unit tests against a real endpoint that never reads
@task_file n=2 path=crates/viola-channel/src/lib.rs
what: the viola-channel crate's public surface: the channel error enum (a new SendDeadline variant whose thiserror message interpolates nothing) and the re-exported SEND_DEADLINE constant
@task_file n=3 path=src/cmd/hook.rs
what: viola hook, the exec-form hook entry points: the spine, SessionEnd and dialog arms, their fail-open paths and hook-decision detail words, the SessionEnd direct append, and the hook unit tests
@task_file n=4 path=schemas/diag-line.v1.json
what: the diagnostics line JSON schema the jsonschema conformance check validates every diagnostics line against: its process, parse-rejected parser and hook-decision detail closed enums
@task_file n=5 path=tests/contract_diag_schema.rs
what: the diagnostics schema contract census suite: schema enums held equal to the product literals and a source-tree census of emitted parser words
@task_item n=1 part=touches
decision/hook-connect-deadline: the 750 ms connect deadline now bounds only the reply wait; once connected the frame is always written, and the write has its own 500 ms per-blocked-send bound below the spine deadline.
@task_item n=2 part=touches
decision/hook-deadline-timing: the hook deadline assertions gain the write-first case (budget spent before the request still sends its frame and fails open with deadline) and the send-bound case (a wrapper that never reads fails open with send-deadline).
@task_item n=3 part=touches
contract/viola-hook/deadline: the deadline outcome now means sent, no reply; a write cut at the send bound is a separate outcome, send-deadline.
@task_item n=4 part=touches
decision/session-end-direct-append: a SessionEnd reaches deadline (no direct append) and channel-unreachable (its direct append), never send-deadline; send-deadline makes no direct append, by construction.
@task_item n=5 part=touches
decision/hooks-fail-open and decision/hook-fails-open: a new fail-open path, a write cut at the send bound, failing open with hook-decision detail send-deadline.
@task_item n=6 part=touches
decision/fail-open-spine-bound-at-unit-speed and decision/hook-deadlines-asserted-at-unit-speed: the send bound is asserted at unit speed (a stalled wrapper cut at 500 ms, SEND_DEADLINE below the spine deadline).
@task_item n=7 part=touches
decision/diagnostics-schema-conformance, decision/diagnostics-schema-validation and decision/jsonschema-validator: the diagnostics line schema they validate against changed its parser and hook-decision detail enums.
@task_item n=8 part=touches
decision/closed-enums-need-decisions-log: three closed enums changed or were pinned (parser 11 to 9, hook-decision detail 8 to 7, process held to five roles), each by a Decisions Log entry.
@task_item n=9 part=touches
contract/log-event-corr/hook-decision and contract/log-event-corr/hook-invoked: the hook-decision detail word set is now seven words, send-deadline in, strict-modes-failed and unverified-cli out.
@task_item n=10 part=touches
contract/log-event-corr/parse-rejected: the parse-rejected parser word set is now nine words; prompt-submitted and paste-text left the schema.
@task_item n=11 part=touches
contract/log-line/process and contract/process-start/claude-child: the process enum is now held equal to a five-role product literal by the schema contract suite (unchanged at five).
@task_item n=12 part=touches
contract/log-event-corr/channel-request and contract/log-event-corr/channel-response: the channel request line is now logged on the calling thread before the write, and a failed write logs its channel-response line at once.
@task_item n=13 part=touches
contract/hook-decision/server-verify-failed and contract/hook-decision/socket-dir-refused: their hook-decision record word family gains send-deadline and loses strict-modes-failed and unverified-cli.
@task_item n=14 part=touches
contract/strict-modes-refusal/hook, decision/unverified-cli-gate and contract/hook-dialog/unverified-null: strict-modes-failed and unverified-cli are no longer hook-decision detail words (no hook arm writes them); they stand in process-exit, parse-rejected and trust-record.
@task_item n=15 part=touches
decision/thiserror-messages-interpolate-nothing and decision/error-writers-each-named: a new channel error variant SendDeadline with a fixed message interpolating nothing.
@task_item n=16 part=touches
decision/channel-tests-real-endpoint and decision/wrapper-channel-integration-driver: new channel and hook cases drive a real endpoint whose wrapper never reads.
@task_item n=17 part=touches
decision/paste-control-characters-rejected and contract/wrapper-channel/control-character: paste-text is no longer a parse-rejected parser word in the diagnostics schema (it was never emitted); the paste-text verb itself is unchanged.
@task_item n=18 part=touches
decision/perf-gate-spine-deadline and decision/spine-deadline-single-source: the hook write path changed under the spine deadline; perf max stayed below it (session-start 12.9 ms).
@task_fact n=1 slug=10-quality-gates-coverage-targets
fact: Once connected, a spine hook always writes its frame even past its 750 ms budget; the connect deadline bounds only the reply wait, and deadline means sent, no reply.
@task_fact n=2 slug=10-quality-gates-coverage-targets
fact: The channel write is bounded by SEND_DEADLINE (500 ms) per blocked send that moves no byte, below the spine deadline; it is not a total bound on the write.
@task_fact n=3 slug=unit-test-strategy
fact: A hook write cut at the send bound fails open with hook-decision detail send-deadline and makes no direct append; a SessionEnd never reaches send-deadline.
@task_fact n=4 slug=6-e2e-test-strategy
fact: The diagnostics schema's process, parse-rejected parser and hook-decision detail enums are each held equal to a product literal (5, 9 and 7 words), and every listed parser word is emitted and every emitted one listed.
@task_fact n=5 slug=log-format
fact: The parser words prompt-submitted and paste-text and the hook-decision detail words strict-modes-failed and unverified-cli are retired from the diagnostics line schema.
@task_fact n=6 slug=log-format
fact: The channel-request line is logged on the calling thread before the frame is written, and a failed write logs its channel-response line at once.
@task_item n=1 part=untouched
CI workflows, CI artifacts, the harness gate and supply-chain gates: no workflow, artifact, gate or dependency changed.
@task_item n=2 part=untouched
Coverage floors, mutation gates and their thresholds: no threshold or floor moved.
@task_item n=3 part=untouched
The fake agent, its command line, receipts, scripts and recorded fixtures: none changed.
@task_item n=4 part=untouched
The test harness commands (boot, run, status, cleanup, pre-push, secret-scan, schema-check) and their documents and exit codes.
@task_item n=5 part=untouched
MCP tools and the CLI verbs send, answer, wait, last, list, release, revive and run start, their exit codes, refusals and JSON documents.
@task_item n=6 part=untouched
PTY passthrough, the wheel, send confirmation and the live rig.
@task_item n=7 part=untouched
Test homes, their bootstrap, retention and private modes.
