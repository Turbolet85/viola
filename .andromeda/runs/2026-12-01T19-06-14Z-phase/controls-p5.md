# P5 controls — 2026-12-01-harness-boot-per-adapter

Entry 11 (the preservation guard), fired as the entry through
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/gate.py run --chunk 2026-12-01-harness-boot-per-adapter --docs-root . --entry 11 --project-root $TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/a9865c86-e1d9-412c-be43-cf474b3b9a7b/scratchpad/guard-clone`
over a `git clone --shared` of the project at HEAD `a1e980808d5c3113c2c9b0ca94b5f5ea70b05a3f`:

- unmodified clone: `11 probe green · exit 0` — the guard reads clean, as on the tree.
- must-pass (input: `crates/viola-channel/src/client.rs` and `crates/viola-e2e/src/harness/boot.rs` each modified, uncommitted):
  `11 probe green · exit 0`, its log `guard: allowed 2 — crates/viola-channel/src/client.rs, crates/viola-e2e/src/harness/boot.rs · companions excluded 0 · changed 2 · excluded 0` then `guard: clean`.
- must-fail (input: the two above plus `src/cmd/run.rs` modified and an untracked `tests/control_new_case.rs`):
  `11 probe red · last line 'guard: clean' ✗ (last: 'guard: outside 2 files') · exit 0`.
