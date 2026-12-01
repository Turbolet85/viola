@task_prose part=chunk
First, the carry: the hook's frame write to the wrapper channel gets a TOTAL bound, ending written whole or cut (read send-deadline) within 500 ms of the write's start, whatever the reader's pace, replacing today's per-blocked-send socket timeout.
A slow steady reader case witnesses it: red on today's tree, deterministic by a bounded reading, never by a sleep-timed race.
Then the entry's line: the test harness boot takes an agent choice (--agent), and boot's readiness wait and status's document read go by the booted adapter's kind.
Sessions whose adapter takes no viola verify stamp boot unstamped, and a test-only fake stand-in program sits first on a test PATH so no test reaches a real agent CLI through PATH.
At the wrap the hook deadline rows (the viola hook deadline contract, the hook deadline timing decision) are amended again on a new card.
@task_file n=1 path=crates/viola-channel/src/client.rs mark=edits
what: the sync wrapper channel client, the hook's frame write to the wrapper and its send bound — edits: SEND_DEADLINE, the socket send timeout set on the connection, the frame write
@task_file n=2 path=crates/viola-e2e/src/harness/boot.rs mark=edits
what: the test harness boot command — makes the home, stamps it by verify, starts the wrappers and waits on boot readiness — edits: the agent choice on boot, the readiness wait per adapter kind, the stamp step for an unstamped session
@task_file n=3 path=crates/viola-e2e/src/harness/status.rs mark=edits
what: the test harness status command and the agent-run status document it reads — edits: the status document read per adapter kind
@task_file n=4 path=crates/viola-e2e/src/harness/cleanup.rs mark=edits
what: the test harness cleanup command, its stop of the session's agents and its cleanup document
@task_file n=5 path=crates/viola-e2e/src/bin/viola-harness.rs mark=edits
what: the viola-harness binary, the harness CLI and its argument surface — edits: the boot arguments (--agent)
@task_file n=6 path=crates/viola-e2e/src/harness/session.rs
what: the harness session record (session.json) a boot writes and status and cleanup read
@task_file n=7 path=scripts/agent-run.sh
what: the agent-run shim over viola-harness, its contract unchanged
@task_item n=1 part=needs
The hook frame write deadline: a hook's frame write ends within 500 ms in total from its start, written whole or cut, whatever the reader's pace — the viola hook deadline contract and the hook deadline timing rows, with the spine deadline taken from the product constant and the connect deadline staying below it.
@task_item n=2 part=needs
A cut frame write fails open: the hook exits as a fail-open hook, its hook-decision record reads the send-deadline detail from the emitted diag-line literals, and the human is never blocked.
@task_item n=3 part=needs
The slow steady reader witness: an endpoint taking a few bytes at a time and never stalling 500 ms, red on today's tree for that cause; held deterministic by a bounded reading or an injected clock, never by a sleep, a retry or a timed race, and asserted at unit speed where the hook deadline rows say so.
@task_item n=4 part=needs
The hook-side bounded readers and writers keep their frame cap and bounds: every external reader is bounded, and the new total bound adds no unbounded wait on the hook path.
@task_item n=5 part=needs
Harness boot takes an agent choice (--agent): the harness CLI arguments, the boot instance and agents-mode options beside it, and the usage error with its detail for an unknown or unbuilt adapter kind (an unbuilt harness surface is a usage error).
@task_item n=6 part=needs
Boot readiness per adapter kind: the file-state readiness probe (snapshot, events, heartbeat, process-start), its per-name missing codes, the readiness-timeout and run-exited refusal reasons and the boot timeout, chosen by the booted adapter's kind.
@task_item n=7 part=needs
Harness status per adapter kind: the agent-run status document, its polled fields (cli_verified, liveness, wrapped, wheel, dialog_pending, status, skipped), its ready, degraded and down states and its last_error, read by the booted adapter's kind; status reads a bounded stdout and strips the bridge env.
@task_item n=8 part=needs
Unstamped sessions: a booted session whose adapter takes no viola verify stamp; boot's stamp step (verify the only stamp writer, one stamp per build, fake-agent replay for stamps, the verify-failed reason) is skipped for it, and the reading that replaces the stamp and what status then promises are named.
@task_item n=9 part=needs
The fake stand-in program on a test PATH: a test-only stub executable put first on the harness-scoped or test-scoped PATH so no test reaches a real agent CLI through PATH; the fake agent on a test-scoped PATH, real stub executables for external processes, and the census of inherited-PATH reads bind it.
@task_item n=10 part=needs
The harness session record carries what boot chose: its fields (v, session, home, agents_mode, instances, supervisor pid and start) and the session.json lifecycle; harness records tolerate missing and unknown fields.
@task_item n=11 part=needs
Harness commands always give one JSON stdout document and an exit code: the harness exit codes, the harness boot exit codes 0 and 1, and the harness stdout document shape stay held for every adapter kind.
@task_item n=12 part=needs
Boot-spawned wrappers and children per adapter: the supervisor stays an ordinary child spawned only by boot, its wrapper spawn strips the bridge env, and harness wrappers run under the session's test-owned user home.
@task_item n=13 part=needs
Cleanup across adapter kinds: the session's agents stopped by a repeated Ctrl-C, a kill only after pid and start time are verified, idempotent cleanup, the endpoint-gone check and the home, record and supervisor removed with the owner record last.
@task_item n=14 part=needs
No real agent CLI is started: no real claude, agy, pi or hermes in any test or CI run; real claude stays local-only, and no live arm and no window are touched.
@task_item n=15 part=needs
The agent-run shim stays a thin shim over viola-harness with its contract unchanged; harness logic lives once, in Rust.
@task_standing n=1
convention: every new test function follows the test function naming rule
home: 2-test-strategy
@task_standing n=2
convention: every new test creates its own fresh private home under the e2e home root and seeds its own data
home: 7-test-data-fixtures · test-data-fixtures
@task_standing n=3
convention: every new test that boots a harness session or spawns viola is tied to a drop guard and drops inherited session variables
home: integration-test-strategy
@task_standing n=4
convention: every new test asserts by literal oracles on the contract, never by sleep, retry, Debug string or fixture internals
home: 11-test-anti-patterns-never-do-these
@task_standing n=5
convention: every new log line is a structured JSON line carrying codes only, with its detail apart and corr where the schema requires it
home: log-format
@task_item n=1 part=not_needed
MCP tool surfaces: tools/list, MCP tool results, invalid-params fields and the MCP reply screen; the chunk adds and changes no MCP tool.
@task_item n=2 part=not_needed
The driver verbs viola send, wait, answer, release and last, send confirmation and the wheel records; the chunk changes none of them.
@task_item n=3 part=not_needed
viola revive, its preflight order, refusal codes, exit codes and documents; the chunk does not touch revive.
@task_item n=4 part=not_needed
The live rig, real window placement, raise and re-open readings and the console proven-live readings; no window and no live arm is reached.
@task_item n=5 part=not_needed
Fuzz targets, fuzz corpora and property generators of parser surfaces; the chunk adds no parser.
@task_item n=6 part=not_needed
viola list board rendering and human-mode output escaping of list rows; the chunk changes no list output.
@task_item n=7 part=not_needed
Dialog decision bodies, their insta snapshots and the dialog answer mapping; the frame write bound changes no decision body.
@task_item n=8 part=not_needed
Recording of hook payload and MCP fixtures by live verify and the MCP tap scrub refusals; no fixture is recorded live.
