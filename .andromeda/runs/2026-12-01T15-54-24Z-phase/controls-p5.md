# P5 controls — 2026-12-01-diagnostics-schema-for-adapters

Clone: `git clone --shared` of the project at HEAD `e5f2f66833b4f8a31659fd74a983f4cb8fc7ac82` into
`$TMPDIR/{scratchpad}/guard-clone`; each firing `gate.py run --chunk 2026-12-01-diagnostics-schema-for-adapters
--docs-root . --entry 9 --project-root $TMPDIR/{scratchpad}/guard-clone`, no `--run-dir`.

## Entry 9 — the preservation guard (`gate.py guard`, allow the four touchpoints)
- clone unmodified: green — `guard: allowed 0 · companions excluded 0 · changed 0 · excluded 0` / `guard: clean` (as on the tree)
- must-pass, `crates/viola-channel/src/client.rs` and `src/cmd/hook.rs` each given one appended comment line: green —
  `guard: allowed 2 — crates/viola-channel/src/client.rs, src/cmd/hook.rs · companions excluded 0 · changed 2 · excluded 0` / `guard: clean`
- must-fail, the two above plus `src/cmd/run.rs` appended and an untracked `tests/control_new_case.rs`: red —
  `outside src/cmd/run.rs` · `outside tests/control_new_case.rs` / `guard: outside 2 files`

## Entries whose cases this chunk writes
- Entries 4 and 7 run suites holding the chunk's new cases (steps 2 and 7): green on the untouched tree over the
  existing cases (172 and 127 tests), not vacuous; the new cases' controls are implement's red-before-green runs and
  the `write-first` · `parser-census` · `process-literal` one-shot `gate.py control` runs the plan's table names.
