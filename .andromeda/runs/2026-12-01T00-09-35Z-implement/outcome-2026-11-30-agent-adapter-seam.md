# Outcome — 2026-11-30-agent-adapter-seam (implement run 2026-12-01T00-09-35Z-implement)

**Outcome: green** — all 27 non-operator gate entries green on the first block firing, the host read recorded; both
remove-the-guard controls hold; the P3 smoke (operator entries 29-31, fake agent) green. No capability claimed (the
plan claims none; `coverage` holds no row of this chunk). Next → the OPERATOR PASS (entries 32 pre-push, 33 hygiene,
34 push, 35 `ci.py conclusion`), then `/andromeda-wrap-session`.

## Files changed
- New: `crates/viola-agent/Cargo.toml`, `crates/viola-agent/src/lib.rs`, `crates/viola-agent-claude/src/adapter.rs`,
  `src/agent.rs`, `tests/contract_agent_seam.rs`, `tests/contract_mcp_deadline.rs`
- Modified: `Cargo.toml`, `Cargo.lock`, `scripts/sync-crates.txt`, `crates/viola-agent-claude/{Cargo.toml, src/lib.rs,
  src/dialog.rs, src/hook.rs}`, `crates/viola-mcp/{Cargo.toml, src/tools.rs}`, `src/main.rs`, `src/run/{mod.rs,
  launch.rs, switch.rs, window.rs}`, `src/cmd/{run.rs, revive.rs, adopt.rs, up.rs, open.rs, focus.rs, answer.rs,
  send.rs}`, `src/console/action.rs`, `tests/contract_error_bodies.rs`, `tests/contract_bounded_readers.rs`,
  `crates/viola-state/src/stamps.rs` (scope record, companion)
- Listed, unchanged: `src/cmd/run/test_cases.rs` (it takes `StripPlan` through `use super::*`, so no line moved)

## Deviations (with justification)
1. `Permit` and `Verdict` moved into `viola-agent` with `Response` (re-exported from `viola_agent_claude::dialog`):
   plan step 2 keeps `Verdict` in the Claude crate, but `Response::Plan` holds a `Verdict` and `Response::Permission`
   a `Permit`, so `Response` cannot move without them; step 2's own rule («every item their definitions reach that
   names no `HookEvent`») covers both. Every old path still compiles.
2. `viola-agent` is NOT in `[workspace.dependencies]`: the root manifest holds no viola crate there; each crate takes
   viola crates by `path` (research's «Cargo.toml:152-159» is the root bin's `[dependencies]`). It is a path
   dependency of the root bin, `viola-agent-claude` and `viola-mcp`, as `viola-core` is.
3. `CLAUDE_ADAPTER_NAMERS` holds 21 entries, as measured: the plan's predicted `src/cmd/revive.rs` and `src/cmd/up.rs`
   name the adapter no more after step 7 (revive's refusal words and up's session-id check go through the adapter;
   their agents rows come through `crate::run::agents`), so they were removed as the plan directs.
4. `crates/viola-state/src/stamps.rs`'s module doc named `viola-agent-claude`, a namer outside both classes; reworded
   to «the Claude adapter crate» (the plan: a namer outside the classes is fixed, never listed). Scope record:
   `crates/viola-state/src/stamps.rs` · companion · serves step 10 · self.
5. `switch.rs` and `revive.rs` hold two private wrappers `is_effort_level` / `is_session_id` over the adapter, so
   their existing call sites (and `half("effort", is_effort_level)`'s `fn` pointer) stay unchanged.
6. The adapter's literal-oracle case also asserts `strip`, `plugin_files`' three paths and `resolve_program`, beyond
   the plan's list — each contract method has a literal reading.
7. The `seam-allow` control's edit also moves the array length 21 → 20, so the removed tree compiles and the case
   fails on its own assertion (a removed line alone is a compile error, which reads no case).
- Scope: `scope: clean — changed 32 · listed 31 · recorded 1 (companion 1 · mechanical 0 · in-intent 0 · widening 0) · absorbed 0 · excluded 253`
- Guard entries: none in the block (no `gate.py guard` entry).

## Surfaced / stuck
none

## Process hygiene
| process | started by | final state |
|---|---|---|
| `seam-smoke` supervisor + wrapper `builder` + fake agent | this run (operator entry 29) | terminated — entry 31 `cleaned ["seam-smoke"]`, processes_gone, endpoint_gone, home_removed, killed [] |
| gate entries' cargo / nextest trees | this run | terminated — census after the run: none of this repo's `target/debug/viola` |
| `~/.viola/bin/0.1.0-fca8b516cd3f298c/viola mcp` | NOT DERIVED — not this run (the pinned product's MCP server) | left running: not ours — its owner session |
| `~/.local/viola-product/bin/viola wait viola-builder …` | NOT DERIVED — not this run (the overseer's wait) | left running: not ours — the overseer |

## Decisions & corrections
- Guard refusals, each re-issued once in the passing form: a `cd` into another dir (bash-guard: «moves the session
  cwd») ×2, a heredoc to a file (bash-guard: «a cat/tee heredoc with a file target») ×1, a pipeline tool's output into
  `tail` (bash-guard: «a pipeline tool's output piped into a filter») ×1.
- The build was not cold at the first firing: clippy ran in 7.37 s; the `cargo check` runs of P1 had warmed `target/`.
