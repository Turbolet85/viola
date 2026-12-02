---
paths:
  - "scripts/agent-run.*"
  - "crates/viola-e2e/src/**"
  - "crates/viola-e2e/Cargo.toml"
  - "tests/support/**"
  - "src/bin/viola-fake-agent.rs"
  - "fixtures/fake-scripts/**"
---
# Verification Harness Rules

> Full migrated v3 rule archived in `.andromeda/harness/docs/rule-archive-verification-harness.md` and `.andromeda/harness/docs/tests-summary.md`.

Path-scoped rules for `scripts/agent-run.*`, `viola-harness`, fixture chains, fake agent, and `viola-live-rig`. Keep test-plan §3 and obs-plan §3 in sync; a log-format break is a harness break.

## Authoritative sources (bound)
- `.andromeda/test-plan.md` §3 — 5-command contract, status shape, log format, session record, test data bootstrap.
- `.andromeda/obs-plan.md` §3 — log sinks, `event` enum, `corr`/`conn`, null-as-absence.

## Shims
- `scripts/agent-run.sh` (POSIX) is the sole thin shim (`cargo run -q -p viola-e2e --bin viola-harness -- <cmd>`), forwarding exit/stdout unchanged; agent verbs: `boot · run · status · cleanup · logs` (`supervise`, `gate`, `schema-check`, `secret-scan`, `pre-push` internal).
- `pre-push` (Linux only; exit 2 `pre-push-linux-only` elsewhere) runs natively in working tree (no clone), every child under `/usr/bin/env -i HOME=<home> PATH=<home>/.cargo/bin:/usr/local/bin:/usr/bin:/bin <argv>`.
- Every command except `logs` (streams ndjson) and `supervise` (silent) prints one JSON doc `{"v":1,"cmd":"<command>","ok":<bool>,…}` on stdout; exit 0 ok, 1 failure, 2 usage.

## boot, status, cleanup & logs
- `--agent`: closed adapter (`claude` default, `generic` stamp-free; both boot, unknown exits 2 before build/session dir). Readiness polls 100 ms up to 20 s/instance (`process-start` `self`+`claude-child`/`generic-child` live; `generic` skips `session-start`).
- No nested `cargo run` inside nextest: tests call `viola_e2e::harness::session::harness_session(test, label, opts) -> HarnessSession` (plain function + drop guard, never rstest fixture).
- `status`: runs `<bin dir>/viola --home <home> list --json` alone (from `supervise.json`, `VIOLA_NAME`/`VIOLA_DIR`/`VIOLA_BIN` removed, stdout via `take(MAX_FRAME+1)`).
- `cleanup`: `stop.request` -> Ctrl-C every 500 ms into outer PTY until exit -> `child.wait()` 10 s -> `kill()`; `processes_gone` proves supervisor, wrappers, and children exited.
- `logs`: merges `events.ndjson` (`src:"events"`, byte `offset`), home `diagnostics/*.ndjson`, and `instances/*/diagnostics/detail-*.ndjson`; torn lines emit `{"torn":true}`, never dropped; supports `--instance`/`--kind` filters.

## Fake agent & runners
- `viola-fake-agent` (`fake-agent`) answers `--version`, acts as `hyprctl`/`foot` by argv0 in test bin dir, runs `--control` scripted turns (`schemas/fake-script.v1.json`), and writes receipt ndjson `"v":1` (`start` logs model/effort only; check other argv via `/proc`).
- Modes (`--suppress-prompt-submit`, `--local-command-mode`, `--inject-harness-turn`, `--exit-no-eof`, `--hold-stdout-internal`) & `tests/support/` (`home`->`fake_agent_path`->copied `stamped_home`) must match `verify` fixtures (`paste-*`, `compact-*`, `clear-*`, `resume-1`).
- `run --mutants` diffs against `AGENT_RUN_CHUNK_BASE` or derived flip base; `run --coverage` (`cargo llvm-cov nextest` + doctest) and `run --fuzz-replay` (Linux only) use the `run_with` runner seam for self-testing.

## Host pressure & exemptions
- Host pressure record is read via external overseer `hostwatch.py read --trail <gate trail>` (not vendored; exact path in `rule-archive-verification-harness.md`).
- Exemptions: `viola-harness` and fake agent print by design (`viola-e2e` omits `[lints] workspace = true` and drops `print_stdout`/`print_stderr`; fake agent is a root `[[bin]]`).

## Session Additions
- Non-Claude harness boots (generic, future agy) must keep a claude stand-in planted beside the adapter stand-in in session_bin so viola-harness status (viola list --json) never reads host claude sessions.
