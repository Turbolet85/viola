@task_prose part=chunk
After a host reboot, one unnamed `viola up` re-opens every instance live at the shutdown, parents first, and still leaves out one its human ended on purpose in the session.
The wrapper writes ONE new product event to `events.ndjson` (a new wrapper-written kind, closed data, one cause) only when its child exits cleanly by itself while the wrapper lives and is not ending it (no kill, no switch, no respawn); an end with no such record is taken by the unnamed `up`, and so is an end the log cannot tell apart.
The PTY seam's exit is changed so a signal death is told apart from a clean exit; the one gone reader in the state crate reads the new record, the unused replay helper is retired onto it, and `up`'s unnamed selection rule reads that one reader.
The fake agent gains an option to fire its recorded SessionEnd on SIGTERM, and the R4b rehearsal ends its fleet the way a shutdown does (wrapper gone first with no line, then the stand-in's SessionEnd by the hook's direct append), its fail side measured first: the old rule over the new ending reads red.
No signal handler in `viola run`, no hook-path change, the CLI's SessionEnd reason stays dropped at the parse, and the named form of `up` stays as it is.
@task_file n=1 path=src/cmd/up.rs mark=edits
what: the viola up verb, its unnamed gone-instance selection rule over the gone reader, in lineage order parents first — edits: the function `pick` (the unnamed arm; the named arm stands)
@task_file n=2 path=crates/viola-state/src/board.rs mark=edits
what: the state crate's one gone-instance reader, read by up and the console alike — edits: the log pass `log_pass`, the gone record's `ended` field on `GoneInstance`, the function `gone_instances`
@task_file n=3 path=crates/viola-core/src/lib.rs mark=edits
what: the core crate's event kinds of the events.ndjson product event stream — edits: the `EventKind` enum (one new wrapper-written kind), its data keys and its pinned kind lists
@task_file n=4 path=src/cmd/run.rs mark=edits
what: the viola run wrapper, its PTY pump and the child-exit handling at the pump's end — edits: the write of the new event after the child's own clean exit, at the pump's end
@task_file n=5 path=crates/viola-pty/src/lib.rs mark=edits
what: the PTY seam, the child process handle's wait and exit code — edits: the seam's exit (`try_wait` to `exit_code()`), so a signal death is no longer read as code 1
@task_file n=6 path=crates/viola-state/src/replay.rs mark=edits
what: the state crate's replay of the events log — edits: the function `ended_after_last_start`, retired onto the one gone reader
@task_file n=7 path=tests/contract_bounded_readers.rs mark=edits
what: the bounded-readers contract test, the census of the events-log readers — edits: the census witness of the retired replay helper
@task_file n=8 path=tests/cli_up.rs mark=edits
what: the viola up integration tests over fake agents in a test-owned home — edits: the test `up_unnamed_leaves_out_ended_or_this_boot_and_named_takes_them` (the shutdown shape now taken, the clean in-session exit with its record left out)
@task_file n=9 path=src/bin/viola-fake-agent.rs mark=edits
what: the fake agent, the test stand-in for the claude CLI that replays recorded hook payloads — edits: a new option under which its recorded SessionEnd fires on SIGTERM
@task_file n=10 path=scripts/r4-up.sh mark=edits
what: the R4b reboot rehearsal script for up over a fake fleet — edits: `end_wrapper` and `end_pid`, the rehearsal's fleet ending order and its measured fail side
@task_item n=1 part=needs
The events.ndjson product event stream gains one new kind written by the wrapper: its event line keeps the event line's shape, its data is closed with one cause only, and no hook-payload field crosses into it (no boundary widening).
@task_item n=2 part=needs
Event emission stays deterministic: the wrapper writes the new record exactly once, only after its child's own clean exit while the wrapper lives and is not ending it, and writes none on a kill, a switch, a respawn, a signal death or a non-zero exit.
@task_item n=3 part=needs
Event payloads stay out of the process logs: the new event's data is never copied into the run process log or any diagnostics line.
@task_item n=4 part=needs
Child exit is read from the process handle: the PTY seam's exit now tells a signal death from a clean exit, and the run process log's claude-child process-exit line (child_exit_status, exit_code) and the process-exit self line must carry the value the handle reports, not a lost signal read as code 1.
@task_item n=5 part=needs
The PTY seam's own log events (spawn, kill-fallback) stand while its exit reading changes; the kill path the wrapper itself takes writes no new event.
@task_item n=6 part=needs
viola run stays silent on the terminal and gains no signal handler; its write of the new event happens inside the run's existing panic containment at the pump's end.
@task_item n=7 part=needs
One gone reader: the board's log pass is the only reader of whether a gone instance ended on purpose, read by up and the console alike; product readers read the log through it, and the retired replay helper leaves no second reader behind (the bounded-readers census follows).
@task_item n=8 part=needs
up's unnamed selection changes: an unnamed gone instance with a beat before the boot is taken unless the new record stands after its newest start; a session-end with no record (today's shutdown shape) is taken with no new outcome word; the named form is unchanged.
@task_item n=9 part=needs
The heartbeat file stays the liveness signal: up's beat-before-the-boot reading stands, and the rehearsal sets the beats before the boot.
@task_item n=10 part=needs
The viola up CLI process log and its exit-1 process-exit detail words stand as they are; the selection change adds no detail word and no new process log event.
@task_item n=11 part=needs
The other session-end readers are not moved by the new kind: wait still wakes by its kind alone, and the wrapper's turn state and the switch's late-end screen do not read the new kind as a session-end.
@task_item n=12 part=needs
The hook path is unchanged: the Claude adapter's parse keeps dropping the SessionEnd reason, and the hook's decision line in the rehearsal carries the channel-unreachable detail on the direct append, which the rehearsal reads to prove its measured order.
@task_item n=13 part=needs
Recorded claude fixtures are no telemetry source and claude internals are no contract: the fake agent replays a recorded SessionEnd payload as-is, and no capture of a real CLI payload is taken.
@task_item n=14 part=needs
The R4b rehearsal and every new test run against the fake agent only, under a test-owned home and the test-scoped PATH; no real claude, no live arm of a rehearsal script, nothing read from the operator's real home in CI or tests.
@task_item n=15 part=needs
The new event kind joins the core's pinned kind lists, and every list or schema that enumerates event kinds must take it so the schema conformance gate still passes over real process output.
@task_standing n=1
convention: each new integration test runs under a test-owned home under the one integration-test root, kept until the gate steps run
home: ci-integration · 9-ci-integration
@task_standing n=2
convention: lines emitted by each new integration or E2E test are schema-checked by the schema conformance gate, which fails closed and runs even after failed tests
home: ci-integration · 9-ci-integration
@task_standing n=3
convention: each new test home is read by the zero-panics gate; any panic line fails the build
home: 10-slo-invariants-telemetry-budgets · slo-invariants-telemetry-budgets
@task_standing n=4
convention: each new test waits on a log or event line without sleeps and with no retry-once policy
home: 10-slo-invariants-telemetry-budgets
@task_standing n=5
convention: each new test drives the fake agent only; a real-CLI verify never runs in CI
home: 4-span-trace-coverage · span-trace-coverage
@task_standing n=6
convention: each new log line goes through the one obs_event macro with a closed event value, no raw tracing or print macros, no paths or pids in detail codes
home: 11-obs-anti-patterns-never-do-these
@task_standing n=7
convention: each new or replayed claude fixture is scrub-required and is no telemetry source
home: 1-obs-scope-summary · obs-scope-summary
@task_item n=1 part=not_needed
The MCP stdio server: its stdout frames, tool refusals, isError results and MAX_FRAME rules; the chunk changes no MCP tool.
@task_item n=2 part=not_needed
The send, dialog, answer and wheel paths: their log fields, span chains, span attributes and refusal detail words; no send, dialog or wheel code changes.
@task_item n=3 part=not_needed
The channel's JSON-RPC lines, params, error codes and peer-credential checks; the chunk adds no channel method and no channel line.
@task_item n=4 part=not_needed
viola verify, plugin install, revive, adopt, link, unlink, focus, open and switch: their CLI log files, exit codes and refusal documents; none of those verbs change.
@task_item n=5 part=not_needed
The console's key, frame and action diagnostic fields; no console code changes (it only reads the same gone reader).
@task_item n=6 part=not_needed
The future error reporter, Sentry, OTel SDK or exporter, OTLP receivers and network egress absences; the chunk adds no exporter and no dependency.
@task_item n=7 part=not_needed
Derived metrics, gauges, histograms and quantile reporting; the chunk adds no metric.
@task_item n=8 part=not_needed
Hook output streams, hidden capture arms, hook fail-open and hook latency budgets; the hook path is not changed.
@task_item n=9 part=not_needed
config.json keys, diagnostics level and home resolution; the chunk adds no configuration.
@task_item n=10 part=not_needed
Detail-file line fields, panic backtraces in detail files, and artifact upload and secret-scan hit-report shapes; the chunk writes no content-bearing record.
