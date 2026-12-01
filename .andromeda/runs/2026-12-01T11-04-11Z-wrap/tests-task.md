@task_prose part=session
viola hook now sends hook.event as a request with an integer id for the Spine and SessionEnd tiers and waits for the wrapper's null reply, written after its append, inside the hook's one 750 ms deadline (the connect's); two sequential spine hooks now land in order.
The Activity tier (Notification, PostToolUse, PostToolUseFailure) keeps the id-less, unanswered notification; the wrapper, the server, the params and the protocol version are unchanged, and the server still accepts an id-less hook.event.
A spine or SessionEnd hook whose request went out and got no reply by its deadline fails open with the hook-decision detail deadline (a word already in the diagnostics schema); a fault reply, a reply of another shape or a failed read fails open channel-unreachable; neither makes the SessionEnd direct append, which now runs only when the frame was never sent.
A delivered spine or SessionEnd hook writes one more line, the client's channel-response, and its channel-request now carries the request id as corr; measured perf session-start moved mean 2.11 to 13.2 ms, max 2.39 to 23.0 ms, every hook still below the spine deadline (breaches none).
Two integration tests gained waits on logged lines (no assertion moved); the retirement of the channel client's notify call was withdrawn and nothing was retired; the intermittent red of the every-registered-event hook test stays open and unmeasured, carried.
@task_file n=1 path=src/cmd/hook.rs
what: the viola hook exec-form entry point — hook.event delivery to the wrapper channel by tier, the hook's connect and reply deadline, its fail-open hook-decision details, the SessionEnd direct append fallback, and its inline unit tests with stub wrappers on the channel dispatch seam
@task_file n=2 path=tests/cli_open.rs
what: the root integration test binary of viola open; its events read now waits for the start's window line before reading, a race fixed with no assertion moved
@task_file n=3 path=tests/hook_agent_kind.rs
what: the root integration test binary of the hook's agent kind word; its outside-the-set case now waits for the boot hook's hook-decision line before taking its baseline
@task_item n=1 part=touches
decision/hook-connect-deadline: the 750 ms deadline below the spine deadline now bounds the connect and, for a spine or SessionEnd hook's request, the wrapper's reply too.
@task_item n=2 part=touches
contract/log-event-corr/channel-request: a spine or SessionEnd hook's hook.event channel-request line now carries its request id as corr (1 on each hook's fresh connection); an async-tier hook's carries none.
@task_item n=3 part=touches
contract/log-event-corr/channel-response: a delivered spine or SessionEnd hook now writes a client channel-response line for hook.event, its corr the request id.
@task_item n=4 part=touches
decision/session-end-direct-append: the SessionEnd direct append now runs only when the frame was never sent; a sent request past its deadline or answered by a fault makes no direct append.
@task_item n=5 part=touches
decision/hooks-fail-open and decision/hook-fails-open: new fail-open paths on the spine and SessionEnd tiers — deadline for a sent and unanswered request, channel-unreachable for a fault reply, a reply of another shape or a failed read after the frame.
@task_item n=6 part=touches
contract/viola-hook/deadline and decision/hook-deadline-driver: the hook's one Instant deadline now also bounds the wait for the wrapper's reply.
@task_item n=7 part=touches
decision/fail-open-spine-bound-at-unit-speed and decision/hook-deadlines-asserted-at-unit-speed: new unit tests assert the past-deadline fail-open and the fault-reply fail-open with held and late stub wrappers.
@task_item n=8 part=touches
decision/perf-gate-spine-deadline, contract/perf-budgets/spine-hooks and decision/hyperfine-max-perf-gate: measured session-start max moved 2.39 to 23.0 ms (mean 2.11 to 13.2 ms) because the wrapper's snapshot write and rename now fall inside the hook's wait; still below the 1.0 s budget, gate breaches none; no row states a per-hook figure.
@task_item n=9 part=touches
decision/diag-line-schema-requires-corr: the schema still does not require corr on a hook.event channel-request line though spine and SessionEnd requests now carry it; the row stays true, the schema untouched.
@task_item n=10 part=touches
decision/mocks-only-at-product-seams and decision/mockall-on-seam-traits-only: the new hook unit tests use hand-written stub wrappers on the channel's dispatch seam (held-first, late, faulted, held-ids).
@task_item n=11 part=touches
decision/waits-key-on-events, decision/no-sleep-synchronization and decision/no-test-retries-or-sleeps: two integration cases now wait on a logged line (the start's window line, the boot hook's hook-decision line) before reading, a conforming fix of two races.
@task_item n=12 part=touches
decision/zero-flakiness: the intermittent red of the every-registered-event hook integration test stays open and unmeasured, never closed by a green, carried to a later route entry.
@task_item n=13 part=touches
decision/hook-exec-against-live-wrapper and decision/hook-tests-real-binary: the hook's integration cases against a live wrapper now see the spine hooks wait for the append, so their lines land in order.
@task_item n=14 part=touches
contract/hook-decision/server-verify-failed and contract/hook-decision/socket-dir-refused: the hook-decision record gains the spine-path detail deadline beside them and a wider channel-unreachable.
@task_fact n=1 slug=unit-test-strategy
fact: Spine hook delivery order is witnessed at the unit tier by a stub wrapper holding the first hook's reply: two sequential spine hooks land in the order sent; the tier split is witnessed by an Activity-tier hook sending one id-less frame and awaiting no reply.
@task_fact n=2 slug=unit-test-strategy
fact: A spine or SessionEnd hook whose hook.event request went out and got no reply by its deadline fails open with hook-decision detail deadline and makes no SessionEnd direct append; a fault reply, a reply of another shape or a failed read after the frame fails open channel-unreachable, likewise with no direct append.
@task_fact n=3 slug=log-format
fact: A delivered spine or SessionEnd hook writes a client channel-response line beside its channel-request for hook.event, both carrying the request id as corr; an Activity-tier hook writes the channel-request alone with no corr.
@task_fact n=4 slug=10-quality-gates-coverage-targets
fact: A spine or SessionEnd hook's 750 ms deadline bounds both the connect and the wait for the wrapper's reply written after its append; the Activity tier awaits no reply.
@task_item n=1 part=untouched
MCP surfaces — tools list, tool arguments, invalid-params fields, reply screen, frame tools and their unreachable details: no MCP code or contract moved.
@task_item n=2 part=untouched
viola run, revive and verify start refusals, exit codes and preflight orders: no start path changed and no boot-path member was touched.
@task_item n=3 part=untouched
send, answer, wait, last, release and the wheel rules: no driver verb or wheel record changed.
@task_item n=4 part=untouched
The wrapper channel server, its JSON-RPC error codes, fault screen, MAX_FRAME, link and unlink methods: the wrapper and server are unchanged and still accept an id-less hook.event.
@task_item n=5 part=untouched
CI integration, supply-chain, coverage floors, mutation gates and artifacts: no workflow, gate threshold or tool pin moved; CI ran green 7 of 7.
@task_item n=6 part=untouched
The fake agent command line, its receipts, recorded fixtures and fixture hygiene: no fixture or fake-agent behaviour changed.
@task_item n=7 part=untouched
The test harness contract — agent-run boot, status, cleanup, gate, pre-push, secret scan and their exit codes and documents: untouched.
@task_item n=8 part=untouched
The diagnostics schema and its closed detail words: the deadline word was reused, no enum changed.
@task_item n=9 part=untouched
Absences (database, outbound HTTP, browser suite, deploy stage, Windows and macOS): no capability added or removed.
