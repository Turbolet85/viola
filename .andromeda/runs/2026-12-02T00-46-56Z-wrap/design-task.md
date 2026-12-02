@task_prose part=session
The session proved the claude adapter's default behaviour unchanged across the adapter seam, and every change was to test-only code. No product file, CLI verb, output line, exit code, colour or glyph changed.
In the test-only live rig, each arm that wraps a child under viola run now passes the launch pair (--model haiku) before the -- separator. Before this, the pair came after the dashes, which viola run refuses with a usage exit 2. A new rig label R3WB runs the R3 arm as a base start and seeds the kept wake stamp into its own scratch home.
Measured: the claude tests, the 29 ledger ids and the fixtures are byte-equal. The live verify of claude 2.1.333 read 28 pass and 1 absent (the browser-tools-prompt row), counted 29 of 29. One live wrapped drive on haiku (R3WB) read the same as the pre-seam drive. CI was green 7 of 7.
Also measured: viola verify's typed child runs pass --model haiku with no effort, and the fake agent's start receipt records the parsed --model and --effort words.
The rig's summary print gained the closed words handed-model (haiku or none) and handed-effort (none). Nothing was retired.
@task_file n=1 path=crates/viola-e2e/src/bin/viola-live-rig.rs
what: the test-only live rig binary that drives real claude sessions wrapped under viola run and prints a closed-word summary; its usage lists the live labels, now including R3WB
@task_file n=2 path=crates/viola-e2e/src/rig/mod.rs
what: the test-only rig library: its arms, the argv each wrapped arm passes to viola run (the launch pair now before the dashes), the kept-stamp seeding labels and the summary words handed-model and handed-effort
@task_file n=3 path=crates/viola-e2e/tests/rig_rehearsal.rs
what: the rig rehearsal integration tests, which replay the rig's arms against the fake agent and assert the receipt's handed model and effort words
@task_item n=1 part=touches
The usage form of viola run (name/command/run): the session's rig now passes the launch pair before the -- separator and relies on the product refusing the pair after the dashes. The usage form is confirmed, not changed.
@task_item n=2 part=touches
CLI exit code 2, the usage refusal (contract/cli-exit-codes/2): the pair-after-dashes refusal with exit 2 was reproduced as the rig's red and is now respected. No change to the code.
@task_item n=3 part=touches
viola verify output, the browser-tools line and the summary (contract/viola-verify-output/browser-tools-line, contract/viola-verify-output/summary, contract/viola-verify-output/summary-line): the live verify read 28 pass and 1 absent, counted 29 of 29. Any row that holds that count or the absent browser-tools-prompt row should be checked against this reading.
@task_item n=4 part=touches
CLI verification state, verified (contract/cli-verification/verified): one live stamp of the tree's build was written by viola verify for claude 2.1.333. The rig seeded a kept wake stamp into its own scratch home. The real stamps file stayed byte-equal.
@task_item n=5 part=touches
viola run is silent while wrapped, and its child-started output (decision/run-prints-nothing-while-wrapped, contract/viola-run-output/child-started): the R3WB wrapped drive went through viola run with the pair before the dashes, and its sends and replies read the same as the pre-seam drive. Confirmed, not changed.
@task_item n=6 part=touches
The automatic-verify line of viola run (contract/auto-verify-line/line-form and its variants): the wrapped live drive ran under a fresh stamp. Any row stating which model or effort verify's children are given would be stale. verify passes --model haiku with no effort.
@task_fact n=1 slug=new
fact: viola verify's typed child runs pass the agent --model haiku with no effort word.
@task_item n=1 part=untouched
Colour palette, colour tokens, colour depth and colour decision order: no colour, SGR or NO_COLOR behaviour moved.
@task_item n=2 part=untouched
Typography, spacing, iconography, glyphs and separators: no output character, column or separator changed.
@task_item n=3 part=untouched
The viola list board and table, the fleet console keys and view, and the console refusals: none was reached.
@task_item n=4 part=untouched
Brand identity, the flight-progress strip, the readback box and the send readback mirror: no strip, readback or send wording changed.
@task_item n=5 part=untouched
Refusal hints, the exit-21 causes, revive and up output, link and unlink output, and the wrapper fault details: no refusal word, hint or JSON code changed.
@task_item n=6 part=untouched
The anti-patterns and self-validation protocol decisions: no human-facing output was added.
