@task_prose part=chunk
A proof, not a feature: with the default claude adapter behind the agent adapter seam, every existing claude behaviour reads as it did before the seam (capability v3-03).
It re-reads four clauses against a recorded reading of before the seam: the pre-existing claude test suite green, every relied capability-ledger row and the claude fixture set the fake agent replays green, the viola verify stamp the version gate reads green, and one live wrapped claude drive at the operator's live cap.
New tests and gates are only those a comparison needs (a census or a parity check between the pre-seam and the current reading); no product behaviour changes, and whether any product code changes at all is left to P3.
Nothing live starts in this phase: the live drive is one operator question at P3, and implement rehearses every rig under the fake agent and stops at the first live step.
@task_file n=1 path=fixtures/claude mark=re-reads
what: the recorded claude fixture sets per CLI version that the fake agent replays, read back as the relied capability-ledger rows of the default adapter
@task_item n=1 part=needs
The default adapter's surfaces as they stand — run, hook, revive, up, adopt, verify and the MCP server — each re-read for unchanged behaviour over the seam; any difference from the pre-seam reading is a finding, not a change to make.
@task_item n=2 part=needs
viola verify and the capability ledger: the relied ledger rows and the stamp the version gate reads for the CLI version a drive runs on; verify is the only stamps writer, and an unreadable ledger reads as an unverified CLI.
@task_item n=3 part=needs
The version gate and the automatic verify in run: a live drive on a claude version with no stamp in the ledger needs a verify first, which costs live starts; the run process log's version-probe and auto-verify lines are what that path writes.
@task_item n=4 part=needs
CI runs verify against the fake agent only, and a real-CLI verify never runs in CI: every new comparison check that runs in CI reaches claude through the fake agent and the recorded fixtures.
@task_item n=5 part=needs
Fixtures are no telemetry source and claude fixtures are scrub-required: a census or parity check over the fixture sets reads them as recorded inputs and never copies their content into a diagnostics line or an uploaded artifact.
@task_item n=6 part=needs
The claude child's process-start and process-exit lines in the run process log (subject claude-child, env_kept and the stripped-env count, exit read from the process handle) are part of what a live drive or its rehearsal reads to call the drive green.
@task_item n=7 part=needs
The CLAUDE environment strip and the identity floor: stripped CLAUDE values are never logged, only names and counts; a parity check or rehearsal that reads the strip compares names and counts, never values.
@task_item n=8 part=needs
Green for the live drive and its rehearsals is read by named events from the diagnostics files and the events log (process-start, process-exit, hook-invoked, hook-decision, send and dialog lines), never from screen content or the pty byte stream.
@task_item n=9 part=needs
A rehearsal run under the fake agent writes diagnostics like any test run: its home stands under the integration-test home root, is kept until the gate steps run, and passes the zero-panics and schema-conformance gates.
@task_item n=10 part=needs
Typed keys and sent text never reach telemetry: any key a rig types into a pty during a rehearsed or live drive, and any text sent, stay out of every log line.
@task_item n=11 part=needs
The live rig's claude arms are rehearsed up to their capped step under the fake agent; the live step is a named operator step with its running count, and a live drive drives the tree's own build, never the pinned product release.
@task_item n=12 part=needs
Each clause compared against a named pre-seam reading (a commit's test list, a ledger file, a fixture set, an earlier live drive's record); a clause with no recorded before reading is reported as such, never claimed green.
@task_item n=13 part=needs
Obs code is mutation-tested like product code and gates fail closed: a new census or parity check added in obs or CI must itself fail closed on a missing or unreadable input rather than pass vacuously.
@task_standing n=1
convention: each new integration or E2E test's emitted diagnostics lines are schema-checked against the diagnostics line schema, and its test home lives under the scanned root and is kept until the gates run
home: ci-integration · 9-ci-integration
@task_standing n=2
convention: each new CI job or step that uploads artifacts uploads only after a passing secret scan, with SHA-pinned actions and seven-day retention, and its gates fail closed
home: 9-ci-integration · ci-integration
@task_standing n=3
convention: each new check counts panic lines as zero-tolerance and fails the chunk on any nonzero count
home: 10-slo-invariants-telemetry-budgets · slo-invariants-telemetry-budgets
@task_item n=1 part=not_needed
The generic and agy adapters and their launch profiles, readiness and stand-ins: out of this chunk; it proves only the default claude adapter.
@task_item n=2 part=not_needed
A future error reporter, OTel exporter, Sentry or any network egress: the chunk adds no exporter and no reporter.
@task_item n=3 part=not_needed
Span declarations, span attributes and span chains of run, send, wait, wheel and dialog paths: spans are not serialized in v1 and the chunk adds no span.
@task_item n=4 part=not_needed
Hook and session-end performance budgets and the hyperfine perf job: the chunk measures parity of behaviour, not hook latency.
@task_item n=5 part=not_needed
Panic outcome by role, the panic hook and the detail-file error line shape: the chunk changes no error capture.
@task_item n=6 part=not_needed
The console, focus, open, switch, link and unlink verbs and their log lines: not among the default adapter surfaces the scope names.
@task_item n=7 part=not_needed
Heartbeat liveness, list liveness and the stale threshold: no clause of the proof reads them.
@task_item n=8 part=not_needed
Config.json known keys, diagnostics level and the home resolution order: the chunk adds no configuration.
