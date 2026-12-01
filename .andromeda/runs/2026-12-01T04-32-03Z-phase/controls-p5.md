# P5 controls — 2026-12-01-agent-selection-and-kind

Each entry fired as itself through `gate.py run --chunk 2026-12-01-agent-selection-and-kind --docs-root . --entry {n}
--project-root $TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/6638f69e-d908-4a2e-b913-575239c7f4f9/scratchpad/ctl-clone`,
the clone a `git clone --shared` of the project at HEAD 1d5522876, reset between controls; the inputs made by
`$TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/6638f69e-d908-4a2e-b913-575239c7f4f9/scratchpad/controls_p5.py`
(and `controls_p5_13.py`, the one re-fire). Read 2026-12-01 (P5).

| entry | input | reading |
|---|---|---|
| 10 | unmodified | red — exit 1, last line 0 (as on the tree) |
| 10 | must-pass: E1-E9 edited one line each, one construction line appended | green — last line 9 |
| 10 | must-fail: E1-E9 and one more line of tests/cli_revive.rs edited | red — last line 10 |
| 11 | unmodified | red — exit 1, last line 0 (as on the tree) |
| 11 | must-pass: the Launch data keys and E10 edited | green — last line 2 |
| 11 | must-fail: a third line of crates/viola-core/src/lib.rs edited | red — last line 3 |
| 12 | unmodified | green — last line 1 (as on the tree) |
| 12 | must-fail: the list's length read 12 | red — exit 1 |
| 13 | unmodified | red — last line empty (as on the tree) |
| 13 | must-pass: the five named files modified | green (the first firing read red: the control's census-doc edit was placed on line 2, where the phrase is not, so that file stayed unmodified; re-fired with the edit on line 3, green) |
| 13 | must-fail: tests/hook_events.rs modified too | red |
| 14 | unmodified | red — last line empty (as on the tree) |
| 14 | must-pass: the two new test files untracked | green |
| 14 | must-fail: a third new test file untracked | red |
| 14 | must-fail: a tracked test file deleted | red |
| 15 | unmodified | green — no output (as on the tree) |
| 15 | must-fail: plugin/hooks/hooks.json modified | red |
| 15 | must-fail: an untracked file under crates/viola-mcp | red |
