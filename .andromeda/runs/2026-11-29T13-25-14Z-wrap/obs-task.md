@task_prose part=session
The session added a new normalised event kind, child-exited (data empty, source wrapper), that the wrapper appends to events.ndjson once after its child's process-exit, only when the child exited by itself with code 0 on its own process-handle wait.
A non-zero exit, a signal, the wrapper's kill, a run worker panic and a terminated wrapper append none; the line opens no span, writes no process-log line and prints nothing on the terminal.
The board's one gone reader now decides on a child-exited line after the newest session-start (field exited replaces ended); a session-end line decides no gone reading any more, and an unnamed viola up takes a gone instance whose heartbeat predates this boot and whose child did not exit by itself.
The replay reader of the events log's end after its last start was retired with its bounded-reader census row; the event kind set grew 18 to 19 and the wait wake set stays 6.
The fake agent gained a test-only option to fire its recorded SessionEnd on SIGTERM, and the R4b rehearsal now ends its fleet as a shutdown does; a hook.event of kind child-exited is refused, the five hook kinds unchanged.
After implement only a test changed: the session-end-on-term case waits for the killed wrapper's endpoint to be gone, since a killed wrapper's listener can still accept and make the hook decide server-verify-failed in place of channel-unreachable while still appending its session-end directly.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: viola-core, the shared types crate that emits no telemetry, holding the closed normalised event kind list and the wait wake kinds
@task_file n=2 path=crates/viola-state/src/board.rs
what: the state crate's fleet board, the one gone-instance reader over each instance's events log
@task_file n=3 path=crates/viola-state/src/replay.rs
what: the state crate's replay of the events log that rebuilds a snapshot and its readers
@task_file n=4 path=crates/viola-state/tests/state_events.rs
what: the state crate's events-log tests, a row per event kind
@task_file n=5 path=src/cmd/run.rs
what: viola run, the wrapper that spawns the claude child, observes its exit on the process handle and appends the wrapper's event lines
@task_file n=6 path=src/cmd/run/test_cases.rs
what: viola run unit cases, including the hook.event kind check and the child's own clean exit reading
@task_file n=7 path=src/cmd/up.rs
what: viola up, the verb that reopens gone instances after a boot, its pick rule for named and unnamed up
@task_file n=8 path=src/bin/viola-fake-agent.rs
what: the fake agent, the test stand-in for the claude CLI that CI verifies against
@task_file n=9 path=src/bin/viola-fake-agent/test_cases_opts.rs
what: the fake agent's argv option parsing cases
@task_file n=10 path=scripts/r4-up.sh
what: the R4 up rehearsal script, the e2e check of up after a shutdown and of window placement
@task_file n=11 path=tests/cli_up.rs
what: the viola up integration tests over the fakes
@task_file n=12 path=tests/run_cli.rs
what: the viola run integration tests, reading the events log and the hook log after a run's end
@task_file n=13 path=tests/contract_bounded_readers.rs
what: the bounded-readers census check, a Boundary row per reader of a state file
@task_file n=14 path=src/human/fleet.rs
what: the human fleet rendering that reads the board's gone instances
@task_file n=15 path=src/console/mod.rs
what: the console, the interactive terminal over the fleet, reading the board
@task_file n=16 path=tests/hook_events.rs
what: the hook events integration tests, counting the events log lines after a stopped wrapper
@task_item n=1 part=touches
A new product event line, child-exited, enters the events log: rows on the events.ndjson event line and the event stream line shape gain a kind whose data is empty and whose source is the wrapper.
@task_item n=2 part=touches
The rows that say the child's exit is read from the process handle wait now have a consumer beyond the process-exit line: only a code 0 exit whose source is the handle wait produces the child-exited line.
@task_item n=3 part=touches
The run process log's claude-child lines and the child lifecycle row: the child-exited event line is appended after the claude-child process-exit is logged, and adds no process-log line of its own.
@task_item n=4 part=touches
The untraced product-line convention (the lineage, window and launch lines have no trace of their own) gains a sibling: the child-exited line opens no span.
@task_item n=5 part=touches
The rule that event payloads stay out of process logs and process logs carry codes only holds for the new line: its write logs nothing to the run process log.
@task_item n=6 part=touches
viola run stays silent on the terminal: the new write prints nothing.
@task_item n=7 part=touches
A run worker panic and a wrapper ended by a signal or its kill append no child-exited line: rows on a run worker panic ending the session and on the panic outcome for run sit beside this.
@task_item n=8 part=touches
The product order read from the events log and the replay-only snapshot reading: the replay reader of the log's end after its last start is retired, and the board's log pass is the one gone reader through the events reader.
@task_item n=9 part=touches
The tests event list adopted and deterministic event emission: the closed event kind set grew 18 to 19; the wait wake set stays 6, so child-exited wakes no wait.
@task_item n=10 part=touches
The hook-decision details channel-unreachable and server-verify-failed: a SessionEnd hook that reaches a killed wrapper whose listener still accepts decides server-verify-failed instead of channel-unreachable and still appends its session-end directly; no product line changed for it.
@task_item n=11 part=touches
A session-end line no longer decides whether a gone instance reads as ended on purpose; rows that read the session-end hook as the record of an instance's end, if any, are stale.
@task_item n=12 part=touches
The viola up process log and exit-1 detail rows: up's pick rule changed (unnamed up takes a gone instance with a pre-boot heartbeat and no child-exited), while its log lines and detail codes did not.
@task_item n=13 part=touches
CI verifies against the fake agent only: the fake agent gained the test-only argv option session-end-on-term with a 12 second bound on an ended input.
@task_fact n=1 slug=span-trace-coverage
fact: The wrapper's child-exited events-log line, appended once after the claude child's own clean exit read on its process handle, has no trace of its own: it opens no span, writes no process-log line and prints nothing, like the lineage line.
@task_item n=1 part=untouched
The diagnostics line schema, its field names, its additive fields and its closed event enum: no diagnostics event word or field was added.
@task_item n=2 part=untouched
Panic capture and the panic line, the error reporter decisions and the detail-file line: no change.
@task_item n=3 part=untouched
CI gates, the secret scan, artifact uploads and the perf budgets and their thresholds, including the hook and session-end budgets: no gate or budget moved.
@task_item n=4 part=untouched
The MCP server, its tools and refusals, and the channel request and response lines: no change.
@task_item n=5 part=untouched
Send, dialog, wait and wheel paths, their spans and log fields: no change.
@task_item n=6 part=untouched
PII scrubbing, redaction, the NEVER-log floor and the absences of exporters, OTel, receivers, databases and network egress: no change.
@task_item n=7 part=untouched
Heartbeat liveness and its staleness threshold, and the config.json keys: unchanged.
