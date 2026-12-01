@task_prose part=session
The hook's frame write over the channel moved from a bound per blocked send (500 ms each, which a steady reader could hold open) to a TOTAL bound: it ends by the earlier of write start plus 500 ms and hook start plus the spine deadline, and past that cap it makes one attempt that does not wait.
The bound now covers the async-tier notify too, which had no bound before: a cut on any tier (spine, dialog or async) writes hook-decision detail send-deadline, and every other async notify error still writes channel-unreachable.
Measured: a single send timeout bounds no large write to a steady reader on Linux, so each waiting attempt hands the socket at most 16 KiB (the mechanism). The withdrawn spine-deadline exception means the spine deadline once again applies to every tier. Perf maxima stay below the spine deadline (session-start 12.7 ms, others about 2.5 ms).
Folded in from a pre-push red: the client's request reply thread now writes its channel-response line BEFORE it hands the reply back, so a hook's later hook-decision line never comes before that channel-response line. Fields, levels and details of channel-response are unchanged.
Harness: viola-harness boot takes --agent (closed set, default claude, other words a usage error with exit 2). Readiness, status derivation and the planted stand-in program names are now chosen per adapter kind, and the harness session and supervise records gain an agent member. The status document is unchanged.
Retired: a private one-shot send-timeout error mapping in the channel client. No new event, detail word, field or log line was added.
@task_file n=1 path=crates/viola-channel/src/frame.rs
what: the viola-channel ndjson frame writer: the bounded frame write with its total deadline and its 16 KiB attempt cap, mapping a cut to send-deadline
@task_file n=2 path=crates/viola-channel/src/client.rs
what: the viola-channel sync client (request, request_until, notify) and its channel-request and channel-response lines, now with the write cap and the order of the response line before the reply
@task_file n=3 path=src/cmd/hook.rs
what: the viola hook command: the spine, dialog and async-tier delivery, its spine-deadline cap and its hook-decision detail mapping (send-deadline, channel-unreachable)
@task_file n=4 path=crates/viola-e2e/Cargo.toml
what: the verification harness crate's manifest (gains the workspace viola-agent dependency)
@task_file n=5 path=Cargo.lock
what: the workspace lockfile (one added edge line)
@task_file n=6 path=crates/viola-e2e/src/bin/viola-harness.rs
what: the viola-harness command line (boot, status, cleanup, logs), which gains boot --agent
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the harness boot: stand-in programs on the session PATH, stamps, readiness wait, now per adapter kind
@task_file n=8 path=crates/viola-e2e/src/harness/supervise.rs
what: the harness supervisor that spawns each wrapper and the fake agent stand-in; supervise.json record
@task_file n=9 path=crates/viola-e2e/src/harness/status.rs
what: the harness status command deriving each session's state (ready, degraded) per adapter kind
@task_file n=10 path=crates/viola-e2e/src/harness/mod.rs
what: the harness session record (session.json), which gains the agent member
@task_file n=11 path=crates/viola-e2e/src/harness/session.rs
what: the harness test-session options used by integration tests (agent kind, default claude)
@task_file n=12 path=crates/viola-e2e/tests/cli.rs
what: the harness CLI integration tests (boot usage errors)
@task_file n=13 path=crates/viola-e2e/tests/harness_lifecycle.rs
what: the harness boot, status and cleanup lifecycle integration tests
@task_file n=14 path=crates/viola-e2e/src/harness/cleanup.rs
what: the harness cleanup of session processes, endpoints and the test home (unit cases only)
@task_file n=15 path=crates/viola-e2e/tests/harness_tied.rs
what: the harness tied-session integration tests
@task_file n=16 path=crates/viola-e2e/src/harness/run/perf.rs
what: the harness perf run that times the hook benchmarks against a booted session
@task_file n=17 path=tests/security_negatives_socket_dir.rs
what: the socket-directory security negative tests (a hook fails open on a refused socket directory), which now wait on the boot hook's hook-decision before counting lines
@task_item n=1 part=touches
contract/hook-decision-detail/send-deadline: the writers are now spine, dialog AND async-tier hooks. The cut is the total bound (the earlier of 500 ms from write start and the spine deadline from hook start), and the wording each blocked send that moves no byte no longer holds.
@task_item n=2 part=touches
contract/hook-decision-detail/channel-unreachable and contract/hook-decision/channel-unreachable: an async-tier notify cut now reads send-deadline, not channel-unreachable. Every other async notify error stays channel-unreachable.
@task_item n=3 part=touches
contract/hook-decision-detail/fail-open-codes and contract/hook-decision-detail/deadline: check that the code list and the deadline wording still describe the write cap and the async tier's new send-deadline word. The set of words is unchanged.
@task_item n=4 part=touches
The spine deadline rows (decision/spine-hook-budget, decision/spine-hook-perf-gate, decision/hook-latency-budget, decision/hook-obs-overhead-budget, decision/hook-perf-budgets-timed): the spine deadline exception is withdrawn, and the frame write's cap is now the spine deadline measured from hook start on every tier. Any row whose cell holds a send bound of 500 ms per send, or an untimed or unbounded async tier, is stale.
@task_item n=5 part=touches
decision/channel-response-always-logged, contract/process-log-corr/channel-response, contract/corr-by-event/channel, contract/channel-lines/fields and contract/diag-line-fields/channel-response: the client's channel-response line is now written before the request's reply goes back to its caller. Fields, levels and details are unchanged.
@task_item n=6 part=touches
Hook line order rows (decision/dialog-hook-invoked-after-response, contract/dialog-path-log-events/event-order, contract/dialog-log-fields/hook-lines, contract/diag-line-fields/hook-events, contract/corr-by-event/hook): a hook's own channel-response line now always comes before its hook-decision line. No standing row states that order.
@task_item n=7 part=touches
contract/log-levels/warn and decision/boundary-errors-end-in-logged-line: they list channel-response and hook-decision together with no order. Check them against the new order.
@task_item n=8 part=touches
Hook fail-open rows (decision/hook-fail-open-silent, decision/hook-fail-open-logged-to-hook-file, contract/hook-fail-open/exit, decision/hook-always-exits-zero): a slow but steady reader, or a hook past its spine deadline, now fails open with send-deadline within the bound. It is no longer held for seconds. The exit code and stdout are unchanged.
@task_item n=9 part=touches
Retry rows (decision/no-retry-policies, decision/no-retry-once): the bounded write loops over attempts of at most 16 KiB within ONE total deadline, and past its cap makes one attempt that does not wait. Check that this is not read as a retry policy.
@task_item n=10 part=touches
Channel sync instrumentation rows (decision/channel-sync-instrumentation, decision/ipc-crate-sync-instrumentation, decision/sync-instrumentation-no-tokio): the frame write and the client changed inside the sync channel crate under the system clock. No line or span was added.
@task_item n=11 part=touches
Harness status and readiness rows (contract/agent-run-status/state, contract/agent-run-status/state-degraded, contract/agent-run-status/state-last-error, decision/gauges-from-harness-snapshots): status and readiness are now derived per adapter kind (only claude today). The status document is unchanged.
@task_item n=12 part=touches
decision/ci-verify-fake-agent-only and decision/real-cli-verify-never-in-ci: the harness now plants the fake agent stand-in for each program name of the booted adapter kind ahead of the inherited PATH. An unstamped claude session reads ready with cli_verified false.
@task_item n=13 part=touches
decision/no-sleep-based-log-waits and decision/hook-benchmark-on-passing-instance: a socket-directory negative test now waits on the boot hook's hook-decision line before it counts lines, and the perf session's boot names its agent kind.
@task_item n=14 part=touches
decision/test-homes-under-e2e-home, decision/homes-kept-until-gates-run and decision/test-homes-kept-until-gates: kept test homes under the e2e home root were left standing by this session's runs.
@task_item n=15 part=touches
contract/harness-logs/filters, contract/harness-logs/merge and contract/harness-logs/output: the harness command line gained boot --agent, and harness records gained an agent member. The logs command itself did not change.
@task_fact n=1 slug=span-trace-coverage
fact: A hook's channel-response line (written by the client's request thread) is always written before the reply returns to the hook, so it comes before that hook's hook-decision line in the hook role file.
@task_fact n=2 slug=log-coverage
fact: hook-decision detail send-deadline is written by an async-tier hook too. Its notify write is now bounded, and a cut there reads send-deadline, while any other notify failure reads channel-unreachable.
@task_item n=1 part=untouched
MCP server rows (stdio frames, tool refusals, MAX_FRAME, the mcp log sink): the session changed no MCP path.
@task_item n=2 part=untouched
Panic capture and reporting rows (panic line, catch sites, backtraces, the reporter decisions, the panic gates): no panic path changed.
@task_item n=3 part=untouched
PII, redaction, secret scan and upload rows: no logged field, detail file or upload changed, and no content entered any line.
@task_item n=4 part=untouched
The viola run, send, wait, wheel, verify, revive and state-recovered span and log contracts: none of those commands or their lines changed.
@task_item n=5 part=untouched
Telemetry absences and exporter rows (OTLP, OTel SDK, Sentry, network egress, in-process metrics): nothing was added or exported.
@task_item n=6 part=untouched
config.json keys, service identity, home resolution, diagnostics file modes and paths: unchanged. No product schema, config key or env var changed.
@task_item n=7 part=untouched
CLAUDE environment strip and identity floor rows: the launch environment and its strip did not change in this session.
@task_item n=8 part=untouched
The diag-line schema and event enum rows (closed events, detail words, subject enum): no event, detail word, field or subject was added or removed.
