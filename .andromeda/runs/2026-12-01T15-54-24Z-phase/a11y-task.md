@task_prose part=chunk
Admits the diagnostics vocabulary the adapter seam needs: a new process role beside run, hook, mcp, cli and console; a child subject beside claude-child for an adapter child that is not Claude; emitted-kind words; and parser words of the parse-rejected parser enum.
The words enter through Decisions Log entries of the masters that own them and through the diag-line schema, and the diag-detail schema where it carries the same enum.
It adds a test that holds the code's event-kind enum equal to the schema's event enum. It adds no emitter and no new runtime path.
It also reads back the intermittent CI red in the wait/last human-lines case, which timed out waiting for the session-start record. It names a cause with a mend and a case that fails for that cause, or it leaves a residual that says what a later reading must capture.
@task_file n=1 path=schemas/diag-line.v1.json mark=edits
what: the diag-line schema, the closed word sets of the run diagnostics line (process role, subject, event kinds, parse-rejected parser) — edits: the process enum, the subject enum, the event enum, the parser enum
@task_file n=2 path=schemas/diag-detail.v1.json mark=edits
what: the diag-detail schema, the detail shape of a diagnostics line that carries the same enum — edits: the enum it shares with the diag-line schema
@task_file n=3 path=tests/cli_wait_last.rs mark=re-reads
what: the wait/last human-output case wait_human_lines_are_linear, the check that the wait and last human lines are linear static output
@task_file n=4 path=tests/support/watch.rs mark=re-reads
what: the test watch helper that waits for the session-start record and reports the events it saw before it timed out
@task_item n=1 part=needs
The log identity process tag: a new process role joins run, hook, mcp, cli and console as a value the process identity of a diagnostics line may carry.
@task_item n=2 part=needs
Run diagnostics never reach the terminal: the new subject, process role and kind words name diagnostics lines, which stay off the terminal and outside the TUI passthrough's own bytes.
@task_item n=3 part=needs
TUI passthrough run diagnostics: an adapter child that is not Claude, named by the new child subject, is still a child whose diagnostics go to the log and never to the human's terminal.
@task_item n=4 part=needs
The single vendor-content boundary: no Claude shape leaves the adapter crate, and the new words name an adapter child without carrying vendor content into the schema.
@task_item n=5 part=needs
The new equality test, which holds the code's event-kind enum equal to the schema's event enum, runs as a plain assertion in the existing test suites under nextest.
@task_item n=6 part=needs
The critical path of the CLI board, wait/last and verify output: the failing case reads the wait/last human lines, and its red is read back against that path's linear static output without changing what the human sees.
@task_item n=7 part=needs
Zero flakiness and no retries: the intermittent red is never re-run for green. Either a cause is named with a mend and a case that fails for that cause on today's tree, or the item stays an open residual.
@task_item n=8 part=needs
A gate breach fails the build: the case that fails for the named cause keeps a failed home until it is mended, and nothing is skipped to turn CI green.
@task_item n=9 part=needs
Time bounds fall on the driver only: the case's wait for the session-start record is a bound on the test driver. A mend that only lengthens that wait is a fork for the overseer, shown with its measurement.
@task_item n=10 part=needs
Boundary tests sequenced on records: the case waits on the session-start record, which the SessionStart hook delivers. The reading checks whether that hook's fail-open detail, a deadline or a late append left only three events.
@task_item n=11 part=needs
Live readings never gate: research uses no real claude, agy, pi or hermes, no live arm of any script, no window and no mutation run. A cause that only a live or loaded run could reach stays a residual.
@task_standing n=1
convention: every new test is an assertion inside the existing test suites, with no separate a11y driver or suite of its own
home: bootstrap-phases-derive-for-route-setup-project
@task_standing n=2
convention: a new test's failure is a nextest failure under the push/PR workflow's coverage suite, and no case is skipped
home: 9-ci-integration
@task_standing n=3
convention: every new test is deterministic, with no retry and no soft threshold, and a failing case fails the build
home: 10-slo-invariants-a11y-budgets
@task_standing n=4
convention: a new log line stays off the terminal and carries only the fields the default-deny rule admits
home: a11y-scope-summary
@task_item n=1 part=not_needed
CLI refusal formats, unable/hint pairs, reason codes, fault bodies and --json failure documents: the chunk adds no refusal and changes no error text.
@task_item n=2 part=not_needed
CLI exit codes and the per-verb contracts of link, unlink, plugin install, revive, switch, up and verify output: no verb's output or exit changes.
@task_item n=3 part=not_needed
Colour and SGR rules, NAME bold, DIALOG amber, stale-row dim, truncation and board captions: no terminal styling is touched.
@task_item n=4 part=not_needed
Keyboard navigation, the console editing line, human keystrokes taking the wheel and the stdin non-editing list: the chunk adds no input path.
@task_item n=5 part=not_needed
Screen-reader targets and the manual Orca and keyboard passes: no human-facing surface is added for them to cover.
@task_item n=6 part=not_needed
Web or graphical frontend, touch surface, contrast, focus management, WCAG mapping and internationalization: there is none in viola.
@task_item n=7 part=not_needed
Frame-verb, hook-call and MCP frame-tool refusals over socket-directory, strict-modes and server-verify failures: no IPC refusal path is touched.
@task_item n=8 part=not_needed
Fixed wait bounds for open, the window step, the respawn reap and compositor reads, and the config dialog hold: none of these bounds is added or changed.
