@task_prose part=session
The session proved the claude default unchanged over the adapter seam: every claude test, the 29 ledger ids in order and the claude fixtures byte-equal, the unit, integration and e2e suites and CI all green, the seam census at gone 0.
It changed only the test-only live rig and its rehearsal: one shared launch-pair builder now hands viola run the model pair before the dashes for every wrapped rig arm, where before the live branch alone built it after the dashes, the form viola run refuses with exit 2.
It added a rig label R3WB, a base start of the R3 arm seeding the kept wake stamp into its own scratch home, and the rig summary gains the closed words handed-model and handed-effort.
It measured one live wrapped drive on claude 2.1.333 with the haiku model (R3WB), reading the same as the pre-seam drive; the live reading gated nothing and no product file, CLI string, refusal, exit code or terminal byte changed.
It disproved two premises by measurement: viola verify hands its typed children the haiku model with no effort, and the fake agent's start receipt records the parsed model and effort words.
@task_file n=1 path=crates/viola-e2e/src/bin/viola-live-rig.rs
what: the live rig's command line, a test-only driver of real claude sessions whose readings are recorded and never gate; edited: its usage lists the R3WB label and its summary prints handed-model and handed-effort
@task_file n=2 path=crates/viola-e2e/src/rig/mod.rs
what: the live rig's arms, labels and launch argv, a test-only harness that starts wrapped and unwrapped sessions in scratch homes; edited: one shared launch-pair builder for the wrapped arms, placed before the dashes, and the R3WB label seeding the kept wake stamp
@task_file n=3 path=crates/viola-e2e/tests/rig_rehearsal.rs
what: the rig rehearsal integration suite, run under nextest in the existing test suites, which drives the rig against the fake agent; edited: a case asserting the handed model and effort words read from the fake agent's start receipt
@task_item n=1 part=touches
decision/live-readings-never-gate: the session took one live reading (R3WB) and recorded it beside the pre-seam reading; it gated nothing, which the row already says — confirm, no change.
@task_item n=2 part=touches
decision/boundary-check-never-inspects-claude-content: the live rig reads its own closed summary words and the fake agent's receipt, never claude's screen content — confirm the rule still holds over the rig's new handed-model and handed-effort words.
@task_item n=3 part=touches
decision/no-screen-content-parsing and decision/compiled-shapes-over-signatures: the rig's new witness reads the parsed model and effort words from the fake agent's start receipt, not from the screen — confirm, no change.
@task_item n=4 part=touches
contract/cli-usage-error/exit-2 and contract/cli-exit-codes/2: viola run's refusal of a launch pair after the dashes (exit 2) is unchanged; the rig now respects it rather than tripping it — a true claim, no change.
@task_item n=5 part=touches
decision/a11y-failures-are-nextest-failures, decision/a11y-runs-in-existing-test-suites and decision/a11y-cases-inside-coverage-suite: the new rehearsal case runs under nextest inside the integration suite and coverage, no separate driver — confirm, no change.
@task_item n=6 part=touches
decision/ci-test-gate-no-skips, decision/zero-flakiness and decision/a11y-gate-breach-fails-build: CI ran 7 of 7 checks green with no skip and no retry; the rehearsal was red by design before green, never re-run for green — confirm, no change.
@task_item n=7 part=touches
decision/boundary-tests-sequenced-on-records: the rehearsal's new case sequences on the fake agent's receipt records — confirm it reads as the row says.
@task_item n=8 part=touches
decision/zero-viola-bytes-on-the-terminal and contract/tui-passthrough/viola-terminal-bytes: the live R3WB drive read keys none and the claude default unchanged over the seam; no viola byte added to the terminal — confirm, no change.
@task_item n=1 part=untouched
The CLI output discipline rows — control-character escaping, SGR and colour, the word beside every SGR span, the viola list board, captions and NAME truncation — no product output changed.
@task_item n=2 part=untouched
The refusal, fault and hint rows — unable and hint lines, code words, the --json failure and refusal documents, the instance-unreachable details and every exit code other than the confirmed exit 2 — no refusal text or code moved.
@task_item n=3 part=untouched
The time-bound rows — dialog hold, open's live wait, reap, window and compositor read bounds, the MCP wait timeout — no bound moved.
@task_item n=4 part=untouched
The screen-reader targets and manual Orca and keyboard passes, the console's key labels, editing line and key trap — no manual pass was run or changed.
@task_item n=5 part=untouched
The absences and the no-frontend rows — no web, graphical, touch or rendered-page surface, no i18n, no compliance or WCAG claim — nothing added.
@task_item n=6 part=untouched
The help, link, plugin install, revive, switch, up, verify step and wait output contracts — none of those verbs' output changed.
