# P5 controls — 2026-12-01-hook-and-readiness-seam (validation.md check 4 (9))

Each control fired AS the entry, `gate.py run --chunk 2026-12-01-hook-and-readiness-seam --docs-root . --entry {n}
--project-root {clone}`, over a scratch clone (`git clone --shared` of the project at HEAD
fd5feb0598e6dd6863d9b0b208319408c7bffcea) in the session scratchpad, `$TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/0a89f0c5-2b41-4ddc-8e86-5f9101a4c840/scratchpad/clone.*/viola`.
Each entry fired unmodified first and read what it read on the tree.

| entry | input | reading |
|---|---|---|
| 11 | unmodified | red · exit 0, the 11 files listed (as on the tree) |
| 11 | must-pass: every line naming the adapter deleted from the 11 files | green · exit 1, no output |
| 12 | unmodified | green · last line 1 |
| 12 | must-fail: deliver's notify respelt as a request | red · exit 1 |
| 13 | unmodified | green · exit 1, last line 0 |
| 13 | must-fail: a tracing line appended to crates/viola-agent/Cargo.toml | red · exit 0 |
| 14 | unmodified | red · last line empty |
| 14 | must-pass: tests/contract_agent_seam.rs and tests/contract_bounded_readers.rs modified | green · last line the two files |
| 14 | must-fail: tests/hook_events.rs modified too | red · last line three files |
| 15 (plan rev 1 form) | must-fail: a test file added, untracked | GREEN — the form missed it; re-spelt with `git ls-files --others --exclude-standard` (plan rev 2) |
| 15 (plan rev 1 form) | must-fail: a test file added, staged | red |
| 15 (rev 2 form) | unmodified | green · no output |
| 15 (rev 2 form) | must-fail: a test file added, untracked | red · 23 B |
| 15 (rev 2 form) | must-fail: a test file added, staged | red · 23 B |
| 16 (rev 2 form) | unmodified | green · no output |
| 16 (rev 2 form) | must-fail: a file added under crates/viola-mcp, untracked | red · 38 B |
| 16 (rev 2 form) | must-fail: src/cmd/revive.rs modified | red · 18 B |

Entries 5 and 10 (suites this chunk extends) read green on the tree: 5 selects the literal case as it stands (1 run,
764 skipped), its new case not yet written — the red-before-green is implement's, held by the `hook-tier` and
`live-status` controls; 10 ran 7 cases, 1 skipped (the OF-4 case).
