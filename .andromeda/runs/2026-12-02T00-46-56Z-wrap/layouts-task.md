@task_prose part=session
The session proved the claude default unchanged over the seam: every claude test, the 29 ledger ids and the recorded fixtures byte-equal, suites and CI green.
It changed only the test-only live rig of the viola-e2e crate; no product file, verb, output, exit code, refusal, flag or schema moved.
The rig's wrapped arms now hand viola run the launch pair (--model haiku) before the dashes, through one shared run_pair, instead of after them where viola run refuses it.
It added a live label R3WB (a base start of the R3 arm seeding the kept wake stamp into its own scratch home) and two summary words of the rig, handed-model and handed-effort.
One live wrapped drive on haiku (R3WB) read green, matching the pre-seam R3W; it measured that viola verify hands its typed children --model haiku with no effort.
@task_file n=1 path=crates/viola-e2e/src/bin/viola-live-rig.rs
what: the live rig binary, the test-only harness that drives a real claude through viola run and prints a closed-word summary; edited to build each plan's run pair and print handed-model and handed-effort, its usage listing R3WB
@task_file n=2 path=crates/viola-e2e/src/rig/mod.rs
what: the live rig's arms, plans and stamp shapes, the test-only code that builds the wrapped viola run argv for each arm; edited so the wrapped arms hand the launch pair before the dashes, with the R3WB label added
@task_file n=3 path=crates/viola-e2e/tests/rig_rehearsal.rs
what: the rig rehearsal integration tests, which run the rig against the fake agent; edited to assert the handed launch words read back from the fake agent's start receipt
@task_item n=1 part=touches
The viola run and viola revive usage refusal for a launch pair after the dashes: the rig now respects it, putting the pair before the dashes; the refusal itself is unchanged and true.
@task_item n=2 part=touches
The viola run verb form (viola run <name> -- claude) with a launch pair: the rig's wrapped argv is now --home <home> run --model haiku <name> -- <program> <args>, the pair between run and the name.
@task_item n=3 part=touches
The --home global flag: the rig passes it before the run verb on every wrapped arm; its form is unchanged.
@task_item n=4 part=touches
viola verify's typed runs: measured to hand their children --model haiku with no effort; any row saying verify hands its children no model would read stale.
@task_item n=5 part=touches
The model and effort words of a launch (as in viola switch --model and --effort): the rig hands a model and no effort; the accepted words are unchanged.
@task_item n=6 part=touches
The viola verify output and its 29-row count (28 pass and 1 absent counted 29 of 29 on claude 2.1.333): read again, unchanged; a row holding that count stays true.
@task_item n=1 part=untouched
The board, the BAY line, viola list styling and columns, token rendering and colour: no output surface moved.
@task_item n=2 part=untouched
The CLI exit codes, refusal lines, hints and the --json documents of every verb: none changed.
@task_item n=3 part=untouched
viola send, wait, last, answer, link, switch output and the readback mirror and vocabulary: untouched.
@task_item n=4 part=untouched
The viola mcp tools and their results, viola plugin install, viola open and viola revive outputs and refusals: untouched.
@task_item n=5 part=untouched
The console surface (frame floor, key line, redraw) and the absent web surface: untouched.
