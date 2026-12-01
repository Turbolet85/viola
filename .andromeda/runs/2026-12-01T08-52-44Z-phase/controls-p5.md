# P5 controls — 2026-12-01-hook-delivery-waits-for-the-append

Fired as the entries themselves: `gate.py run --chunk 2026-12-01-hook-delivery-waits-for-the-append --docs-root . --entry {n} --project-root $TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/3983bc10-f8ce-4199-8169-c464b010aabb/scratchpad/clone-p5`,
no `--run-dir`, over a `git clone --shared` scratch clone at HEAD `a4c8e4e6099902d5d53b3a326e02358b7ab8ca79`
(written 2026-12-01T09:33Z).

## Unmodified clone (must read as on the tree)
- entry 8 · red · exit 1, last line 2 (expect exit 1, last line 0) — the two `.notify(` sites
- entry 9 · red · last line '' (expect the two touchpoints)
- entry 10 · green · no output
- entry 11 · green · no output

## Must-pass input — every `.notify(` line deleted from `src/cmd/hook.rs` and `crates/viola-channel/src/client.rs` (the two touchpoints modified, nothing else)
- entry 8 · green · exit 1, last line 0
- entry 9 · green · last line `crates/viola-channel/src/client.rs,src/cmd/hook.rs`
- entry 10 · green · no output (a source-only change)
- entry 11 · green · no output (modified files only, none added)

## Must-fail input — the must-pass input plus `tests/hook_events.rs` and `src/cmd/run.rs` each appended one comment line, and an untracked `tests/control_new_case.rs`
- entry 9 · red · last line names three files (`src/cmd/run.rs` added to the two)
- entry 10 · red · 21 B output (`tests/hook_events.rs`)
- entry 11 · red · 26 B output (`tests/control_new_case.rs`)
