@task_prose part=chunk
Admits the diagnostics vocabulary the adapter seam needs through Decisions Log entries and the diag-line schema: a new process role beside run, hook, mcp, cli and console; a child subject beside claude-child for a non-Claude adapter child; emitted-kind words; and new parser words of the parse-rejected parser enum.
Adds a test holding the code's event-kind enum and the diag-line schema's event enum equal; adds no emitter and no new runtime path.
Which words may enter now, with only the claude adapter built and no build yet emitting them, is closed at P3 against the rule that an unemittable closed schema word leaves the schema.
Folds in the intermittent CI red: the cli_wait_last case wait_human_lines_are_linear timing out waiting for the session-start record; research reads what the wait waits for, which events stood and what writes the missing record, and names a cause with a mend and a case failing for it, or keeps it as an open residual.
@task_file n=1 path=schemas/diag-line.v1.json mark=edits
what: the diag-line schema of every process log line, its closed enums — edits: the process role enum, the closed subject enum, the event enum, the parse-rejected parser enum
@task_file n=2 path=schemas/diag-detail.v1.json mark=edits
what: the diag-detail schema of detail lines, where it carries the same closed enums — edits: the enum entries it shares with the diag-line schema
@task_file n=3 path=tests/support/watch.rs
what: the shared test wait helper that waits on logged events with a bound and panics on timeout, where the session-start record wait timed out
@task_file n=4 path=tests/cli_wait_last.rs
what: the CLI wait and last integration suite, holding the human-lines linear case that went red intermittently
@task_item n=1 part=needs
Closed enums of the diagnostics schema change only through a Decisions Log entry: each new process role, subject, emitted-kind and parser word enters by its own decision.
@task_item n=2 part=needs
The process log line's process field: a new process role beside run, hook, mcp, cli and console, admitted to the closed enum.
@task_item n=3 part=needs
The closed subject enum of process-start records: a child subject for an adapter's non-Claude child, beside or in place of claude-child.
@task_item n=4 part=needs
The parse-rejected line's parser field: new parser words in its closed enum.
@task_item n=5 part=needs
The event kinds of the diag-line: the code's event-kind enum and the schema's event enum held equal by a test, which fails when a word is in one and not the other.
@task_item n=6 part=needs
Diagnostics schema conformance: every logged diag and detail line still validates against the changed schemas under the jsonschema validator, with the schema-check gate's failure and reason codes unchanged.
@task_item n=7 part=needs
A closed schema word no build can emit leaves the schema with its emitter: a word with no emitter yet is either kept out or admitted only by a closing decision at P3.
@task_item n=8 part=needs
Default-deny log fields, the NEVER-log floor and no secrets in logs or diagnostics stand: the new vocabulary adds no field and no logged value beyond words.
@task_item n=9 part=needs
Codes-only role logs: the new words are codes, never free text, and the log event corr rule for process-start and parse-rejected lines is kept.
@task_item n=10 part=needs
Forward-compatible log reading: readers that skip unknown event kinds and lines keep counting, never failing, on the widened enums.
@task_item n=11 part=needs
The session-start record and its delivery through the SessionStart spine hook, which waits for the wrapper's append reply: what writes it, by when, and whether a hook fail-open detail, a deadline or a late append stood in the failed run.
@task_item n=12 part=needs
Test waits key on logged events under a bounded wait below the kill lines; a mend that only lengthens a wait is no mend but a fork shown with its measurement.
@task_item n=13 part=needs
Zero flakiness: no retry and no re-run for green; the red is read from the failed run's log and report, and a case that fails for the named cause on today's tree proves the mend.
@task_item n=14 part=needs
CI keeps every test home until the gates ran, and a failed test home is kept, so the failed run's role files and diag lines are the reading's source.
@task_item n=15 part=needs
Host bound: no real claude or other agent CLI, no live rig arm, no window, no mutation run; every new case runs over the fake agent.
@task_standing n=1
convention: each new test function is named by the test naming rule, sits in the integration binary its surface prefix names, and uses the shared test helpers, never a copy
home: 2-test-strategy · test-strategy
@task_standing n=2
convention: each new test creates its own private home, makes its state by real viola runs, runs in parallel and synchronises on logged events, never sleeps or retries
home: 7-test-data-fixtures · test-data-fixtures
@task_standing n=3
convention: each new assertion is a literal oracle on the contract, never a Debug string or fixture internals
home: 11-test-anti-patterns-never-do-these
@task_standing n=4
convention: each new test passes the CI quality gate over the test outputs: no failure, no skip, no ignore parking, coverage floors kept
home: 10-quality-gates-coverage-targets · quality-gates-coverage-targets
@task_item n=1 part=not_needed
MCP tool contracts, tools list, invalid-params fields and MCP reply screens: the chunk changes no MCP surface.
@task_item n=2 part=not_needed
Wrapper channel JSON-RPC errors, link and unlink methods and their event data: no channel method or frame changes.
@task_item n=3 part=not_needed
viola send, answer, release and wheel contracts, send confirmation and dialog decision bodies: no driver verb behaviour changes.
@task_item n=4 part=not_needed
revive, run and start refusal codes and exit causes, strict-modes refusals and socket-directory checks: no start or refusal path changes.
@task_item n=5 part=not_needed
viola list board, human output layouts, SGR and control-character escaping: no human rendering changes.
@task_item n=6 part=not_needed
Fake agent command line, screens, receipts and turn scripts: no fake agent option or behaviour is added.
@task_item n=7 part=not_needed
Live rig readings, window placement, raise and console proven-live rows: the chunk runs nothing live.
@task_item n=8 part=not_needed
Mutation testing, its verdicts, kill lines and harness run documents: no mutation run is made here.
@task_item n=9 part=not_needed
Supply-chain gates, SHA-pinned actions, zizmor, cargo-deny bans and toolchain pins: no dependency or workflow changes.
@task_item n=10 part=not_needed
Harness boot, cleanup, status, supervise and pre-push command contracts: no harness command changes.
