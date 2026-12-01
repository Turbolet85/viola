# P5 controls — 2026-11-30-agent-adapter-seam

Entry 18 (the preservation guard, `git diff --name-only 9cebcc926864… -- tests fuzz crates/viola-e2e
crates/viola-agent-claude/src/snapshots | paste -sd,`), fired as the entry through `gate.py run --docs-root . --entry 18
--project-root $TMPDIR/{scratchpad}/clone18`, the clone a `git clone --shared` of the project at HEAD 9cebcc926864e2d4a078d8606d80b33d102c1a09:

- clone, unmodified: red — last line '' (the same reading as the real tree's baseline).
- clone, one comment line appended to `tests/contract_error_bodies.rs` and to `tests/contract_bounded_readers.rs`
  (the input the chunk builds): green — exit 0, last line `tests/contract_bounded_readers.rs,tests/contract_error_bodies.rs`
  (the must-pass reading).
- clone, the same plus one comment line appended to `tests/cli_list.rs` (a stray test edit): red — last line
  `tests/cli_list.rs,tests/contract_bounded_readers.rs,…` (the must-fail reading).

Entries 9 and 15 assert `grep -c` over two files joined by `paste -sd,`; their literals are spelt from the run's own
output form, read in their baseline logs (`crates/viola-agent-claude/src/hook.rs:1,crates/viola-agent-claude/src/dialog.rs:1`,
`tests/contract_error_bodies.rs:0,tests/contract_bounded_readers.rs:0`).
