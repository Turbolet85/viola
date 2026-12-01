@task_prose part=chunk
First, the carry: the hook's frame write to the wrapper's channel becomes bounded by 500 ms in TOTAL from the write's start, written whole or cut and read send-deadline, whatever the reader's pace; today the bound is a per-send socket timeout that a slow but steady reader outlasts.
A witness case: a slow steady reader that takes a few bytes at a time and never stalls 500 ms, red on today's tree for that cause, deterministic by a bounded reading, never a sleep-timed race.
Then the entry's line: the test harness's boot takes the agent choice (--agent), and boot's readiness wait and status's document read per the booted adapter's kind; only the claude adapter exists in code today.
Unstamped sessions: a booted session whose adapter takes no viola verify stamp, read by some other reading in place of the stamp.
A fake stand-in program put first on a test PATH so no test reaches a real agent CLI through PATH; no real claude, agy, pi or hermes is started, no live rig, no window.
@task_file n=1 path=crates/viola-channel/src/client.rs mark=edits
what: the viola-channel client, the hook's side of the local socket: the frame write's send bound (SEND_DEADLINE, 500 ms) and the socket send timeout it sets — edits: the SEND_DEADLINE constant and the send-timeout setting on the connected socket
@task_file n=2 path=crates/viola-e2e/src/harness/boot.rs mark=edits
what: viola-harness boot: starts a wrapped session for a test and waits for its readiness — edits: the boot's agent choice and its readiness wait per adapter kind
@task_file n=3 path=crates/viola-e2e/src/harness/status.rs mark=edits
what: viola-harness status: the JSON status document of a booted session (state, last_error) — edits: the status read per adapter kind
@task_file n=4 path=crates/viola-e2e/src/harness/cleanup.rs mark=edits
what: viola-harness cleanup: tears down a booted session and its JSON
@task_file n=5 path=crates/viola-e2e/src/bin/viola-harness.rs mark=edits
what: the viola-harness command line: its boot, status and cleanup verbs and their flags — edits: the --agent flag on boot
@task_file n=6 path=scripts/agent-run.sh
what: the agent-run thin shim over the harness, its contract unchanged
@task_item n=1 part=needs
The hook frame write's total bound: from its start the write ends within 500 ms, written whole or cut; a cut reads as the hook-decision detail send-deadline, distinct from the deadline and channel-unreachable details.
@task_item n=2 part=needs
A hook whose frame write is cut still fails open: exit 0, nothing on stderr, stdout carrying only the decision body, and the fail-open logged as its hook-decision line in the hook file.
@task_item n=3 part=needs
The hook latency budgets the new bound must stay inside: the spine hook budget and its perf gate on the maximum sample, and the hook observability overhead budget.
@task_item n=4 part=needs
The slow-steady-reader witness is deterministic: it waits on a bounded reading, never on a sleep or a timed race, and asserts the cut's outcome by exit code and the logged detail word.
@task_item n=5 part=needs
The hook-decision and hook-invoked lines' fields on a cut write: duration_ms, deadline_hit, the detail word and corr, held to the closed enums the build emits.
@task_item n=6 part=needs
The harness boot's agent choice: --agent on boot, the adapter kinds it accepts now, and the refusal for a kind no code holds yet.
@task_item n=7 part=needs
The harness readiness wait per adapter kind: what boot waits on before it reports a session ready, against the readiness gate the claude adapter has today.
@task_item n=8 part=needs
The harness status document per adapter kind: agent-run status state, last_error and the degraded state, and the liveness it reads from the heartbeat file and its stale threshold.
@task_item n=9 part=needs
Unstamped sessions: verify is the only stamps writer, an unreadable or absent capability ledger means an unverified CLI, and the run log line's cli_verified and cli_version carry that; the harness reads some other reading in place of the stamp and its status promises only what that reading shows.
@task_item n=10 part=needs
The fake stand-in program on a test PATH: CI verifies against the fake agent only and a real-CLI verify never runs in CI; recorded fixtures and fake output are no telemetry source.
@task_item n=11 part=needs
The child launched through the fake stand-in still gets the CLAUDE environment strip and identity floor, and stripped values are never logged — only names and counts on the claude-child process-start line.
@task_item n=12 part=needs
The diag-line subject enum and its claude-child subject: a booted adapter of another kind adds no subject or detail word the build cannot emit.
@task_item n=13 part=needs
The agent-run shim and the harness logs command keep their contracts: filters, merged sources, torn-line handling and the record envelope are unchanged by the boot changes.
@task_item n=14 part=needs
Harness test homes: each booted session lives under the one integration-test home root, kept until the gates run.
@task_item n=15 part=needs
The send bound stays in the synchronous viola-channel crate: no Tokio, no retry policy, no retry-once on a cut write.
@task_standing n=1
convention: each new integration or E2E test runs its homes under the one scanned test-home root and keeps them until the gate steps run
home: 9-ci-integration · ci-integration
@task_standing n=2
convention: each new test that drives a process has its emitted diagnostic lines schema-checked and counted by the zero-panics gate
home: ci-integration
@task_standing n=3
convention: each new test waits on logs or state by a bounded reading, never by a sleep
home: 10-slo-invariants-telemetry-budgets
@task_standing n=4
convention: each new log line goes through the one obs_event macro with a closed event value, an allow-listed field set and no content, paths or pids
home: 11-obs-anti-patterns-never-do-these
@task_standing n=5
convention: each new fixture or fake program's output is synthetic and is no telemetry source
home: pii-scrubbing-compliance
@task_item n=1 part=not_needed
The viola-mcp stdio server: its tools, frames, stdin bound and refusal results; the chunk changes no MCP surface.
@task_item n=2 part=not_needed
The wheel, pause and release path and its human-typing refusal; no wheel behaviour changes.
@task_item n=3 part=not_needed
The dialog raise and answer path, dialog hold and expiry, and their log fields beyond the hook-decision line.
@task_item n=4 part=not_needed
The CLI verbs revive, adopt, link, unlink, focus, up, open and switch, their exit-1 detail codes and process-log files.
@task_item n=5 part=not_needed
State recovery and snapshot replay: state-recovered lines, torn-line healing and replayed snapshots.
@task_item n=6 part=not_needed
The console and its action, frame and key diag fields, and terminal rendering.
@task_item n=7 part=not_needed
Window and hyprctl probe lines, the window view restore and the run start's window step; no window is opened.
@task_item n=8 part=not_needed
The absences and future-reporter rows: OTel exporters, Sentry, network egress, hosted deployment, a database, gRPC.
@task_item n=9 part=not_needed
The send path's confirm window, paste cut and send-refused detail words on the wrapper side.
