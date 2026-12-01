# P5 control readings — 2026-12-01-launch-profile-per-adapter

Scratch clone: `git clone --shared` of the project at HEAD 73919844b9c708545a201218cc5f1fbb5e501974, at
`$TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/c666618c-799d-4f54-a97e-64f81103d376/scratchpad/clone-p5`;
each entry fired as itself through `gate.py run --chunk 2026-12-01-launch-profile-per-adapter --docs-root . --entry {n}
--project-root {the clone}`, no `--run-dir`. Entry numbers are the plan's rev 4 fence (the state crate entry, 5,
was added at P5 and moved the guards to 11 and 12).

## Entry 11 — the --diff-filter=M preservation guard
- unmodified clone: red — last line '' (as on the tree: nothing changed yet)
- must-pass, the five named files each given one appended line (crates/viola-state/src/board.rs,
  schemas/config.v1.json, tests/cli_controls_not_disableable.rs, tests/cli_open.rs, tests/path1_run_start.rs):
  green — exit 0, its last line the named five
- must-fail, tests/hook_events.rs modified too: red — the last line holds a sixth path
- (the first firing, at rev 3 with four named files, read the same three sides; superseded by the five-file reading)

## Entry 12 — the added/untracked companion guard
- unmodified clone: green — exit 0, no output (as on the tree)
- must-fail, an untracked tests/stray_case.rs: red — 20 B of output, the stray path
