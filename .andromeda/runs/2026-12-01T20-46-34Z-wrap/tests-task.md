@task_prose part=session
The hook's frame write is now bounded in total: every write by request_until and notify ends at whichever comes first, 500 ms from the write's start or the spine deadline from the hook's start. Past that cap the hook makes one attempt that does not wait, and each waiting attempt hands the socket at most 16 KiB.
The async tier's notify was unbounded before. It is now bounded and writes hook-decision detail send-deadline on a cut. The spine-deadline exception is withdrawn, so the hook deadline rows stand true again.
Measured: on Linux one large write under a send timeout does not bound the write against a steady reader (it ran past 3 s), while 16 KiB attempts end in 0.51 s. The plan's one-write-per-attempt claim is disproved.
The client's reply thread now writes its channel-response line before it hands the reply back, so a hook's later hook-decision line never comes before it. This fixed the one pre-push red.
viola-harness boot takes --agent (a closed word, default claude). Readiness, status, stamping and the stand-in programs planted on the session PATH now follow the adapter kind. supervise.json and session.json carry agent, and the wrapper argv passes --agent before --.
Retired: the client's private one-shot send-timeout error mapping. CI was green 7 of 7 on the pushed commit.
@task_file n=1 path=crates/viola-channel/src/frame.rs
what: the wrapper channel frame writer, which does the framed write of a channel request or notice; it now also holds the bounded write that cuts at its deadline and maps a cut to send-deadline
@task_file n=2 path=crates/viola-channel/src/client.rs
what: the sync channel client (request, request under a deadline, notify), its send bound SEND_DEADLINE and the channel-response log line its reply thread writes
@task_file n=3 path=src/cmd/hook.rs
what: the viola hook exec-form entry points: the hook's connect and connect deadline, frame delivery for each tier under the spine deadline, fail-open behaviour and the hook-decision detail words
@task_file n=4 path=crates/viola-e2e/Cargo.toml
what: the manifest of the test-only E2E crate, its dependencies
@task_file n=5 path=Cargo.lock
what: the workspace lockfile, the supply-chain graph that cargo deny checks
@task_file n=6 path=crates/viola-e2e/src/bin/viola-harness.rs
what: the viola-harness command line: boot, status, cleanup and run with their flags, and the harness usage error with detail arguments
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: harness boot: makes the session home, stamps it, starts the wrappers, runs the boot readiness file-state probe and plants the stand-ins on the harness-scoped PATH
@task_file n=8 path=crates/viola-e2e/src/harness/supervise.rs
what: the harness supervisor, which spawns each wrapper from the supervise spec
@task_file n=9 path=crates/viola-e2e/src/harness/status.rs
what: harness status: the agent-run status document and how its state (ready, degraded, down) is derived
@task_file n=10 path=crates/viola-e2e/src/harness/mod.rs
what: the harness session record (session.json) and its fields
@task_file n=11 path=crates/viola-e2e/src/harness/session.rs
what: the harness session that viola-e2e tests boot tied, and its session options
@task_file n=12 path=crates/viola-e2e/tests/cli.rs
what: the harness CLI integration cases: usage errors and their exit 2 documents
@task_file n=13 path=crates/viola-e2e/tests/harness_lifecycle.rs
what: the harness lifecycle integration cases: boot, status and cleanup of a session
@task_file n=14 path=crates/viola-e2e/src/harness/cleanup.rs
what: harness cleanup, which removes the home, the session record and the supervisor; its unit cases
@task_file n=15 path=crates/viola-e2e/tests/harness_tied.rs
what: the tied harness session cases, where no viola-e2e test boots a harness session untied
@task_file n=16 path=crates/viola-e2e/src/harness/run/perf.rs
what: the perf suite of harness run, which boots its own session and times the hooks through the real path
@task_file n=17 path=tests/security_negatives_socket_dir.rs
what: the security negative cases for the socket directory refusal, including a hook that fails open on a loosened socket directory
@task_item n=1 part=touches
contract/viola-hook/deadline and decision/hook-deadline-timing hold true again with no change of text, because the frame write now ends within the spine deadline on every tier (confirm only).
@task_item n=2 part=touches
The hook deadline rows (decision/hook-connect-deadline, decision/spine-deadline-single-source, decision/hook-deadlines-asserted-at-unit-speed, decision/fail-open-spine-bound-at-unit-speed): the write cap is the connect deadline plus the gap from the connect deadline to the spine deadline. New unit cases assert that a hook started past the spine deadline cuts a blocking write at once.
@task_item n=3 part=touches
A row's 500 ms send bound changes from per blocked send to a total bound: 500 ms from the write's start or the spine deadline from the hook's start, whichever comes first. Name any row whose cell holds the per-send bound.
@task_item n=4 part=touches
The fail-open rows (decision/hooks-fail-open, decision/hook-fails-open) and any row listing who writes hook-decision detail send-deadline: an async-tier hook now writes send-deadline on a cut. Before, it was unbounded and only spine and dialog hooks wrote it.
@task_item n=5 part=touches
decision/harness-boot-creates-stamps-and-starts changes: the stamp step belongs to the booted adapter. A kind that stamps is stamped by verify, and an unstamped claude session reads ready with cli_verified false.
@task_item n=6 part=touches
contract/test-harness/boot and the harness boot rows (contract/harness-boot/agents-mode, contract/harness-boot/default-instances, contract/harness-boot/timeout): boot gains --agent, a closed word with default claude.
@task_item n=7 part=touches
contract/harness-usage-detail/arguments and decision/unbuilt-surface-is-usage-error: an agent word outside the built set (generic, agy) is a usage error with exit 2 and detail arguments, raised before any build and leaving no session dir.
@task_item n=8 part=touches
The harness session record rows (contract/harness-session-record/*, contract/session-json/*): session.json gains the agent member.
@task_item n=9 part=touches
decision/harness-records-tolerate-unknown-fields: a missing agent reads claude, but an agent word outside the set fails the record's parse. Name this as an exception to tolerance.
@task_item n=10 part=touches
decision/harness-scoped-path, decision/fake-agent-on-test-path and decision/inherited-path-reads-census: the stand-ins are planted for each program name of the kind and resolve before the inherited PATH. The session PATH keeps its single inherited-PATH read.
@task_item n=11 part=touches
decision/boot-readiness-file-probe and the contract/boot-readiness/* rows: readiness is now read per adapter kind (today the claude arm, same rule).
@task_item n=12 part=touches
The status rows (contract/status-state/*, contract/status-document/*, decision/status-shape-ownership): status is derived per adapter kind, with the kind read from the supervise spec or else the session record. The document is unchanged.
@task_item n=13 part=touches
decision/supervisor-spawned-only-by-boot, decision/supervisor-spawn-strips-bridge-env and decision/supervisor-ordinary-child: the wrapper argv gains --agent before --, and the child is named as the session bin's stand-in for the kind's first program name.
@task_item n=14 part=touches
decision/fake-agent-as-claude and decision/fake-agent-and-verify-fixtures-are-contract: the fake agent stands in for the claude kind's program name claude, planted through the stand-in list for each kind.
@task_item n=15 part=touches
decision/no-untied-harness-boot: tied sessions now carry the agent kind in their options.
@task_item n=16 part=touches
decision/single-test-only-crate, decision/test-only-e2e-crate and the dependency gates (decision/cargo-deny-gate, decision/cargo-deny-supply-chain-gate): the E2E crate gains a workspace path dependency on viola-agent. No external crate was added and cargo deny is green.
@task_item n=17 part=touches
The injected-clock rows (decision/time-faked-through-seams, decision/test-clocks-behind-clock-seam, decision/injected-clock, decision/time-as-argument): the bounded frame write takes a clock, and its unit cases run over an injected clock and a paced test writer.
@task_item n=18 part=touches
decision/mocks-only-at-product-seams and decision/mockall-on-seam-traits-only: a crate-private write-attempts trait is the seam the frame write's unit cases replace with a test writer.
@task_item n=19 part=touches
decision/channel-tests-real-endpoint and decision/ipc-tested-on-real-endpoint: the steady-reader cases for the client and the hook run against a real socket.
@task_item n=20 part=touches
The channel-response log rows (contract/log-event-corr/channel-response, contract/channel-response-line/detail, decision/diag-line-schema-requires-corr): the client's channel-response line is now written before the reply returns to its caller. None of its fields change.
@task_item n=21 part=touches
decision/waits-key-on-events and decision/no-test-retries-or-sleeps: a socket-directory fail-open negative now waits on the boot hook's hook-decision event before it counts the hook's lines.
@task_item n=22 part=touches
decision/scoped-capture-pinned-dispatch: a test capture layer now tells the client's channel-response line from the server's by the thread name channel-request.
@task_item n=23 part=touches
The perf rows (contract/perf-budgets/*, decision/perf-gate-spine-deadline, decision/perf-real-hook-path): the perf session's boot options take the agent kind. The budgets and the gate are unchanged and the maxima stay far below the spine deadline (confirm only).
@task_fact n=1 slug=5-command-implementation
fact: viola-harness boot --agent takes a word from the closed adapter set, defaulting to claude. Only claude boots today; generic and agy are a usage error (exit 2, detail arguments) before any build, with no session dir.
@task_fact n=2 slug=pid-file
fact: The harness session.json and supervise.json carry agent as the kind's word. A missing agent reads claude, and a word outside the set fails the record's parse.
@task_fact n=3 slug=5-command-implementation
fact: The harness supervisor passes --agent with the kind's word before -- to each wrapper and spawns the child as the session bin's stand-in for the kind's first program name.
@task_fact n=4 slug=test-data-bootstrap
fact: A stand-in census covers the closed adapter set: every program name of every kind resolves to its stand-in in the session bin before the inherited PATH.
@task_fact n=5 slug=5-command-implementation
fact: Harness readiness and status are derived per adapter kind, with status reading the kind from the supervise spec or else the session record. The status document is the same for every kind.
@task_fact n=6 slug=10-quality-gates-coverage-targets
fact: The hook frame write's total bound is asserted two ways: against a slow steady reader on a real socket (send-deadline within 1.5 s, for both request and notify), and by unit cases over an injected clock (a cut inside the bound, and one non-waiting attempt past the cap).
@task_fact n=7 slug=log-format
fact: A hook's client channel-response line is written before the reply returns to the hook, so it comes before the hook's hook-decision line in the role file.
@task_item n=1 part=untouched
The MCP tool, MCP reply and MCP stdin rows: no MCP surface, tool set or result body moved.
@task_item n=2 part=untouched
viola send, confirmation, wheel, release and wait rows: no send, wheel or wait behaviour changed.
@task_item n=3 part=untouched
viola run and viola revive start rows, refusal codes, exit codes and the instance snapshot: no start path changed.
@task_item n=4 part=untouched
The fake agent command line, receipt, script and screen contracts: no fake-agent option or receipt changed.
@task_item n=5 part=untouched
viola verify output, exit details, fixture recording and the rows saying verify is the only stamp writer: verify itself is unchanged.
@task_item n=6 part=untouched
Coverage floors, mutation gate rows, fuzz rows and CI workflow artifact rows: no threshold, job or artifact moved.
@task_item n=7 part=untouched
Secret scan, schema-check, pre-push and gate breach contracts: those tools ran but none of their contracts changed.
@task_item n=8 part=untouched
Live rig, window, console and compositor stand-in rows: no live reading or rig changed.
@task_item n=9 part=untouched
Absence rows (browser suite, database, outbound HTTP, deploy stage, Windows and macOS): no capability was added.
@task_item n=10 part=untouched
Strict-modes, socket-directory check and server identity rows: the hook's check order before any frame is unchanged.
