@task_prose part=chunk
Below the console's 80x24 frame floor the console acts only on q, Ctrl-C and a resize; every other key is read and dropped, and an open prompt (a confirm, the answer prompt, the editing line with its text) is kept and drawn again once the frame fits.
A named viola up takes any gone instance whatever its heartbeat; the unnamed viola up after a reboot stays as it is, and a name the scan does not hold still reads not-taken.
So the console's v on a gone row ended this boot revives it; the PTY revive case drops its back-dated heartbeat and a case pins the unnamed up leaving out an instance ended this boot.
R4b's live after arm already runs one dry run after its grant refusal; no code is built for it, the arm stays unfired and its rehearsal and grant-refusal probe are re-run green.
Claims no capability; no live start, no real terminal, no real claude, no live script arm.
@task_file n=1 path=src/console/mod.rs mark=edits
what: the fleet console's loop and key dispatch, its mode kept across a resize — edits: State::press_read and press (the key dispatch below the floor), the size read ahead of the press in run
@task_file n=2 path=src/cmd/up.rs mark=edits
what: the viola up verb's selection of gone instances to take — edits: pick (its named arm), as called by select
@task_file n=3 path=tests/tui_console.rs mark=edits
what: the console's PTY integration tests over fake agents — edits: console_revive_reaches_an_ended_instance, console_scroll_follows_the_selection, the new floor-key cases
@task_file n=4 path=tests/cli_up.rs mark=edits
what: the viola up CLI integration tests — edits: up_leaves_out_an_instance_ended_on_purpose_or_this_boot (its named half and the unnamed half pinning the unnamed rule)
@task_file n=5 path=scripts/r4-up.sh mark=re-reads
what: R4b's after-arm script check — its rehearsal and its grant-refusal probe, re-run green with the live arm built and not fired
@task_item n=1 part=needs
The console's key handling below the frame floor: keys other than q, Ctrl-C and a resize are read and dropped; any console-key diagnostic field the console writes for a key stays within its closed key classes and never carries the typed key itself.
@task_item n=2 part=needs
The console's frame state below and back above the 80x24 floor, and the console-frame diagnostic field it carries; the kept prompt is redrawn from the kept mode, never from screen content, and no telemetry is taken from screen content.
@task_item n=3 part=needs
The editing line's text kept across the stretch below the floor is typed content: it is never logged, in a console line or any home-level diagnostics file.
@task_item n=4 part=needs
viola up's selection rule changes for a named up: any gone instance is taken whatever its heartbeat; the unnamed up's heartbeat-before-boot rule and the heartbeat staleness reading it relies on stay as they are.
@task_item n=5 part=needs
viola up's outcome for a name the scan does not hold stays not-taken; the up verb's CLI process-log file and its exit-1 process-exit detail codes stay closed codes with no path or pid.
@task_item n=6 part=needs
The console's v action runs viola up with a name and --json; console actions keep no span of their own and the console-action diagnostic field stays as it is.
@task_item n=7 part=needs
viola up's process log is written only under a parsed instance name, its corr, instance and event passed explicitly through the one obs event macro, never by raw tracing macros or print macros in product code.
@task_item n=8 part=needs
The heartbeat file stays touched, not logged: the named rule reads it, writes no log line per tick, and liveness transitions stay unlogged.
@task_item n=9 part=needs
Every test start runs under a test-owned home under the integration-test root and the test-scoped PATH, against the fake agent only; nothing is read of the operator's real homes and no real CLI verify runs.
@task_item n=10 part=needs
The tests' waits on the console and on log lines are event-driven, never sleep-based, and their verdicts are machine-asserted.
@task_item n=11 part=needs
The pre-push coverage merge's watch over a truncated fake-agent profile is read at this chunk's pre-push.
@task_standing n=1
convention: each new integration test runs under a test-owned home under the one scanned test-home root, against the fake agent only, its home kept until the gates run
home: ci-integration · 9-ci-integration
@task_standing n=2
convention: each line a new or changed test makes a process emit is schema-checked, and the zero-panics gate holds over its home
home: ci-integration · 9-ci-integration
@task_standing n=3
convention: each new test waits on an event, never a sleep, and its verdict is machine-asserted by exit code
home: 10-slo-invariants-telemetry-budgets · slo-invariants-telemetry-budgets
@task_item n=1 part=not_needed
The MCP server's stdio frames, tools and refusals: the chunk touches no MCP surface.
@task_item n=2 part=not_needed
The hook's invocation, decision, fail-open and latency rows: no hook path changes.
@task_item n=3 part=not_needed
The channel, send, wait, dialog and wheel lines and their spans: no message or dialog path changes.
@task_item n=4 part=not_needed
The run start's span attributes, version gate, pinned copy, trust record and the claude child's env strip: no start path is built or changed.
@task_item n=5 part=not_needed
viola verify's steps, stamps and capability ledger, and plugin install: untouched.
@task_item n=6 part=not_needed
Error reporters, OTel, exporters, network egress and their absences: nothing of them is added.
@task_item n=7 part=not_needed
Panic capture by role and the detail file's line schema: no panic or detail-line path changes.
@task_item n=8 part=not_needed
Metric coverage and derived counters, gauges and histograms: no metric is added.
@task_item n=9 part=not_needed
The link and unlink verbs, events-log link records and lineage: untouched.
@task_item n=10 part=not_needed
State recovery, snapshot replay and torn-line healing: no state reader or appender changes.
@task_item n=11 part=not_needed
Secret-scan hit reports, mutation outputs, fuzz artifacts and CI artifact retention: no CI job or upload is added.
@task_item n=12 part=not_needed
Hook and session-end perf budgets and their hyperfine gates: no hook timing changes.
