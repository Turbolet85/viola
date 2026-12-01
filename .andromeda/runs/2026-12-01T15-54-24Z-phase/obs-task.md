@task_prose part=chunk
Admits the diagnostics vocabulary the adapter seam needs through Decisions Log entries of the masters that own it: a new process role beside run, hook, mcp, cli and console; a child subject in the closed diag-line subject enum beside claude-child for an adapter's child that is not Claude; emitted-kind words and parser words of the parse-rejected parser enum.
Writes those words into the diag-line v1 schema, and into the detail-line schema where it carries the same enum, and adds a test holding the code's event-kind enum equal to the schema's event enum.
Adds no emitter and no runtime path: research says which words this entry can add and witness now with only the claude adapter, and which name a kind no code emits yet.
Re-measures the intermittent CI red of the wait human-lines case (timed out waiting for the session-start record, three events seen) by reading what the case waits for, what writes the missing record and what the failed run's log names; a cause with a mend and a failing case, or an open residual naming what a later reading must capture.
@task_file n=1 path=schemas/diag-line.v1.json mark=edits
what: the diag-line v1 schema, the closed enums every diagnostics line is checked against — edits: the process enum, the subject enum, the event enum, the parse-rejected parser enum
@task_file n=2 path=schemas/diag-detail.v1.json mark=edits
what: the self-contained detail-line schema, where it carries the same enum — edits: the process and event enums it shares with the diag-line schema
@task_file n=3 path=tests/support/watch.rs mark=re-reads
what: the test-support watcher that waits for the session-start record and reports the events it saw, the home of the timeout the failing wait human-lines case panicked on
@task_item n=1 part=needs
The process role on every diagnostics line and process log line: a new closed role word beside run, hook, mcp, cli and console, the role the hidden emit verb writes under, with its own diagnostics file per role.
@task_item n=2 part=needs
The diag-line subject enum of child and shell spawn lines: a child subject for an adapter's child that is not Claude, beside or in place of claude-child, and the claude-child process-start and process-exit lines that name it.
@task_item n=3 part=needs
The parse-rejected diagnostic line's parser enum and its detail words: parser words for an adapter's emitter output, closed like the existing parser words.
@task_item n=4 part=needs
The closed event enum every line carries: emitted-kind words an adapter's emitter reports, each added to the event values without loosening the closed set.
@task_item n=5 part=needs
The rule that schema words no build can emit are removed with their emitter, against adding a word ahead of the code that emits it; which words may enter now is settled by that rule.
@task_item n=6 part=needs
The rule that the diagnostic line schema matches the event enum: the code's event-kind enum and the schema's event enum kept equal, held by a test.
@task_item n=7 part=needs
The diag-line schema stays additive only: required fields only added to, field names frozen, new words added without renaming or removing a word a build still emits.
@task_item n=8 part=needs
The default-deny schema and field allow-list: top-level unevaluatedProperties stays, the allow-list is not widened, and no new field enters a line for the new words.
@task_item n=9 part=needs
The NEVER-log floor stands: no Claude shape, CLAUDE values, prompt or assistant content reaches a line through the new role, subject or kind words.
@task_item n=10 part=needs
The detail-line schema is separate and self-contained: where it carries the same enum the new words enter it too, and its process and event fields match the diag-line schema.
@task_item n=11 part=needs
The schema conformance gate over every emitted line, run on real process output in integration and E2E tests, must still pass with the widened enums.
@task_item n=12 part=needs
Metrics grouped by closed enums only: the new role, subject and parser words become grouping values of derived counters such as per-parser parse-failure counts.
@task_item n=13 part=needs
The session-start record's delivery as the wait human-lines case reads it: the SessionStart hook waiting for the wrapper's reply, the hook's fail-open detail and deadline on the hook-decision line, and the run start events order in the events log.
@task_item n=14 part=needs
Re-run is no substitute for diagnostics: the red case is never re-run for green; a mend that only lengthens a wait is shown with its measurement, and no sleep-based log wait is added.
@task_item n=15 part=needs
The failing job's diagnostics kept and test homes kept until the gates run: the reading of the failed run reads the kept home and its role files.
@task_item n=16 part=needs
CI verify against the fake agent only and real-CLI verify never in CI: the equality test and any case for the flake run with no real claude or other agent.
@task_standing n=1
convention: each new test checks emitted lines by the schema conformance rules and its home lives under the integration-test home root that the gates scan
home: ci-integration · 9-ci-integration
@task_standing n=2
convention: each new test waits on a log line by reading for it, never by a sleep, and asserts its verdict by exit code
home: 10-slo-invariants-telemetry-budgets
@task_standing n=3
convention: each new closed word of the diagnostics vocabulary is entered through a Decisions Log entry and keeps the schema additive only
home: 1-obs-scope-summary · obs-scope-summary
@task_item n=1 part=not_needed
Span and trace coverage rows — span chains, span attributes, span kinds and span naming — since the chunk declares no span and adds no runtime path.
@task_item n=2 part=not_needed
MCP tool contracts and MCP frame refusal rows, since the chunk changes no MCP tool or frame.
@task_item n=3 part=not_needed
Exit-1 and exit-21 detail codes, cli --json refusal documents and stderr refusal pairs, since no verb's exit or refusal changes.
@task_item n=4 part=not_needed
Future error reporter, Sentry, OTel exporter and network egress rows, since nothing is exported or reported.
@task_item n=5 part=not_needed
Heartbeat liveness, staleness and list liveness rows, since the chunk touches no liveness signal.
@task_item n=6 part=not_needed
Panic capture and panic outcome by role rows, since the chunk changes no catch site or panic line.
@task_item n=7 part=not_needed
Secret-scan hit report fields and artifact retention rows, since the chunk adds no upload and changes no scan.
