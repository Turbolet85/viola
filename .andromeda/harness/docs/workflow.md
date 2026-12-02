# Development Workflow

_Extracted from architecture.md and project conventions by `/andromeda-setup-project`. Reference for how to actually work on this project day-to-day._

## Git workflow
- **Branching:** one long-lived build branch per version — `build/viola-0.1.0` for this version, then `build/viola-X.Y.Z`. Chunks commit on it; no per-chunk feature branches.
- **Commit format:** conventional commits (`feat:`, `fix:`, `chore:`, `refactor:`, `docs:`, `test:`, `perf:`, `build:`, `ci:`); wrap commits each chunk.
- **Main branch:** `main`
- **Never force push** to main; the version branch is pushed at every wrap commit (the remote matches local HEAD on exit).
- **PRs:** CI runs on push and PR (`ci.yml`; `nightly.yml` runs the weekly advisory check — `cargo deny` over the root and fuzz lockfiles — and the 120 s-per-target fuzz time-box on `schedule` / `workflow_dispatch` from the default branch). The `test` job (on `ubuntu-latest`) gates `coverage,doctest`. No push or PR run carries a mutation job (since 2026-09-28): mutation testing runs at the epoch boundary through `/andromeda-code-audit`, and on demand through `agent-run run --mutants`; the audit has no Windows leg: `windows-mutants.yml` left with the Windows code, recoverable at the tag `multi-os-final`. CI passes no `github.event` value. No workflow has a `concurrency:` block, so no push's run is cancelled.
- **Before the push:** the operator pass runs, in order: `bash scripts/agent-run.sh pre-push` on the uncommitted tree (the ubuntu `test` job's `run --coverage` and `gate --require coverage,doctest`, natively on the Linux dev host in the working tree; no mutation stage; off Linux it refuses `pre-push-linux-only`) → the pre-CI commit → the guarded push → the CI reads. A red `pre-push` stops the pass; CI's run on the pushed sha stays the verdict of record.

## Andromeda workflow

This project uses the Andromeda pipeline for architecture, planning, and implementation.

**Initial planning (done once, in fixed order):**
1. `/andromeda-arch` — architecture (creates `.andromeda/architecture.md` + `project.yaml`)
2. `/andromeda-security` → `/andromeda-design` → `/andromeda-tests` → `/andromeda-obs` → `/andromeda-a11y` — the specialist plans
3. `/andromeda-route` — break the project into versions and an ordered build route
4. `/andromeda-setup-project` — populate `AGENTS.md` and `.andromeda/harness/` from the plans

**Per chunk (main development loop):**
1. `/andromeda-new-session` — load context, run the health check, propose the next action
2. `/andromeda-phase` — promote and plan the next chunk from the working route
3. `/andromeda-implement` — execute the plan (writes code and tests, runs the gates green; it never commits)
4. `/andromeda-wrap-session` — reconcile, capture learnings, commit, push
5. Repeat per chunk; when the version's verification matrix is complete, `/andromeda-route` starts the next version

**The first consumer is the build itself:** viola's own loop is driven overseer → builder, first by hand, then through the prototype, and — once the Epoch-3 live test passes — through viola.

## Daily session lifecycle

**At the start of a session:**
- Read `.andromeda/handoff.md`; `/andromeda-new-session` shows the dashboard, runs the health check and proposes the next action.

**During work:**
- Follow the current chunk's plan; drive verification through `scripts/agent-run.*` (never a manual smoke step).
- When the agent makes a mistake, correct it — `/andromeda-wrap-session` will capture the correction as a learning later.

**At the end of a session (or mid-session after a milestone):**
- `/andromeda-wrap-session` — commits work, updates `.andromeda/handoff.md`, analyzes the session for learnings and curates them into the right tier (`AGENTS.md`, `.andromeda/harness/rules/*`, or `.andromeda/harness/docs/session-learnings.md`).

**Don't skip session boundaries.** They keep `AGENTS.md` and project knowledge fresh over time.

## Verification discipline
- Every gate is agent-runnable with a machine-readable verdict: nextest JUnit, `mutants.out/outcomes.json` (from `run --mutants`, each run's copy archived in `target/run-archive/`), hyperfine JSON, llvm-cov JSON, one harness JSON document per command, and `viola-harness gate` as the one verdict per CI job.
- The product builds and is tested on Linux only (CI on `ubuntu-latest`); CI's run on the pushed sha stays the verdict of record. Every test held off a runner by an OS gate names its reason: a new OS gate lands with its `GATES` row (`Gate { file, test, gate, reason }`) in the E2E contract binary `tests/contract_os_gated_tests.rs` (run under `run --e2e`), or its census goes red; a gate whose predicate names `windows` or `target_os = "macos"` reads as a fault (`another OS: …`) even when a row names it.
- The real `claude` CLI runs only locally (`agent-run run --local-live`, `viola verify` / `verify --record` against it, and the test-only `viola-mcp-tap`, started live by the standing rig under its private CLI config, recording a live CLI's MCP exchange for the `Mcp.` fixtures); CI uses the fake agent (including `viola verify` against its `-p/--print` mode and its interactive `--screens --turn-stop --trusted-root --dialogs --framing --transcript` modes: all six interactive runs and the relied ledger rows (`LedgerRow::relied()`: every relied row on every build, the trust-record row (Run F) among them)) and recorded fixtures. Changed real-CLI behaviour means a local fixture refresh + the contract suite.
- Zero flakes: a flaky test keeps the chunk red until the root cause is fixed in that chunk.

## Code review

- **Locally:** the **code-reviewer** agent is installed at `.andromeda/harness/prompts/code-reviewer.md` — invoke via trigger phrases like "review this" or "does this make sense?"
- **Architecture review:** for significant changes, read `doc:architecture` Established Decisions to check alignment; an amendment rides the implementing chunk's wrap reconcile.

## Release process
v1 has no release stage: `cargo install --path .` locally. v1.x adds a dist 0.33.0 release workflow with cargo-auditable, signing and self_update (with `signatures`) — never with `rust-cache`.

## Troubleshooting workflow
- Tests failing? `scripts/agent-run.sh logs` for the merged event + diagnostics stream; check `.andromeda/harness/rules/testing.md`
- Guards not running? Check the pre-commit guard (`.andromeda/harness/adapters/` and `guard_core.py`) and `.andromeda/harness/project.toml`
- `AGENTS.md` looks stale? Run `/andromeda-new-session` to see the health check, possibly re-run `/andromeda-setup-project`

## Philosophy

This project uses a **reference-based** `AGENTS.md` architecture — a thin `AGENTS.md` index with deeper content in `.andromeda/harness/docs/` (on-demand) and `.andromeda/harness/rules/` (path-scoped). See `section-markers.md` in the Andromeda skills for the ownership convention between generated and user-curated sections.
