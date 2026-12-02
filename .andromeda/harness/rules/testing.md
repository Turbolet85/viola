---
paths:
  - "tests/**"
  - "crates/*/tests/**"
  - "crates/viola-e2e/tests/**"
  - "fixtures/**"
  - "fuzz/**"
  - "**/proptest-regressions/**"
  - ".config/nextest.toml"
  - "src/**/test_*.rs"
  - "crates/*/src/**/test_*.rs"
---
# Testing Rules

> Full migrated v3 rule archived in `.andromeda/harness/docs/rule-archive-testing.md` and `.andromeda/harness/docs/tests-summary.md`.

Path-scoped rules for test authoring (assertions, fixtures, coverage). Authoritative source: `.andromeda/test-plan.md` (tier Comprehensive). Harness driver rules live in `verification-harness.md`.

## Framework
- **Unit & doctests:** inline `#[cfg(test)] mod tests` in every crate + `src/` (split oversized modules into sibling path files keeping module path). Doctests via `cargo test --workspace --doc` (nextest skips them); use `no_run`/`text`, never `ignore`.
- **Integration:** crate `tests/<topic>.rs` and root `tests/{cli,hook,tui,channel,chaos,contract,security_negatives}_<topic>.rs` (sync, tokio-free; shared helpers in `tests/support/`).
- **E2E:** `crates/viola-e2e/tests/{path<N>,mcp,cross}_<topic>.rs` (rmcp client; Path binaries `path<N>_<topic>.rs`; never boot an untied harness session — tie supervisor to test thread).

## Naming
- Test names `<subject>_<condition>_<expected>`; critical paths `path<N>_<slug>`; readable rstest labels (`#[case::esc_refused]`; `viola-e2e` has no `[dev-dependencies]`, uses labelled `(label, …)` tables).
- Fixtures `fixtures/claude/<cli-version>/<Event>.<variant>.json` (PascalCase CLI hook event name, e.g. `PreToolUse.ask.json`; no mapping table; StopFailure registered without recorded payload, ledger row, or verify probe).

## Determinism (zero-flake budget)
- NEVER `sleep` for synchronization — wait on `events.ndjson` byte offset, `viola wait --after`, or status field; post-resize keys wait until child reports new size (only live rig `KR` arm exempt).
- Time only through injected `viola_core::Clock` (no `mock_instant`, no paused Tokio clock; `viola-mcp` `MCP_CALL_DEADLINE` via injected signal-driven deadline provider).
- NEVER `std::env::set_var` (unsafe in edition 2024) — use `Command::env` per child (`.env_clear()` must re-add `LLVM_PROFILE_FILE`). Commit `proptest-regressions/`; chaos faults only via explicit process/file ops or mockall seams.

## Test data
- Fresh home per test: non-existent `home` inside `tempdir_in("<workspace>/target/e2e-home")` (if pre-created, use `viola_state::fs::create_private_dir`). Census `every_test_verify_runs_under_a_test_home` ties every test `viola verify` to a test home.
- Fixtures use synthetic probe text or test-only recorder captures (`viola-mcp-tap`, `viola-hypr-tap`) only; fake-agent fixtures for post-first-turn sends start as a copy of the recorded fixture set.

## What to assert
- Never parse rendered child screen; assert hook events, `events.ndjson`, channel payloads, fake-agent receipt, and exit codes (console: `console.ndjson`, line mode, recorded output). Use literal oracles — never import `IDENTITY_FLOOR` (except ledger relied-row count).
- Multi-surface paths assert every listed surface; lower-layer cases belong in unit tests, not E2E. Kill witnesses for tied stamping verify (`killed_test_leaves_no_stamping_verify`) wait on process exit.
- No test auto-approves dialogs (only live rig passes a read trust dialog under key grant in rehearsals/live starts); any decision body without a verify stamp and wheel `driver` fails the test.

## Running tests
- Run via `scripts/agent-run.sh run`: `--all`, `--unit`, `--integration [--filter 'test(/.../)']`, `--e2e`, `--coverage` (85% lines / 95% functions / 80% regions on `ubuntu-latest`), `--mutants` (0 missed beyond host-excluded).

## Session Additions
- When asserting post-event snapshot fields (e.g. wheel flip after human input), poll snapshot.json for the updated state rather than reading immediately after events.ndjson appends, because snapshot flush trails the event write.
