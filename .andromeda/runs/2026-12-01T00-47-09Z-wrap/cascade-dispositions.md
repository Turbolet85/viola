# Cascade dispositions — 2026-11-30-agent-adapter-seam (wrap 2026-12-01T00-47-09Z-wrap)

## Step 2 — the sweep
Pattern files from the dry runs: none — every `rows-land` dry run printed `patterns: none` (ops-architecture.md: «5 set(s) and retire(s) changed prose alone — no file»; ops-main-architecture.md: «2 set(s) and retire(s) changed prose alone — no file»; ops-security-plan.md: «1 set(s) and retire(s) changed prose alone — no file»; ops-main-security-plan.md and ops-main-obs-plan.md: «the call sets and retires no row»; ops-test-plan.md and ops-obs-plan.md landed nothing). No dry run was superseded.

Main's own patterns, `cascade-patterns.toml`, over the whole of the seven masters, the key files, the curation homes, the bases and the leaves (baseline 9cebcc92):
- `main-notrait` — the retired mechanism's phrasings: the key, «no adapter trait», «adapter trait», «one agent crate» (and its compiled «1 agent crate»).
- `main-mcpedge` — the old MCP edge: the key and «viola-mcp … viola-agent-claude» within 120 chars.
- `main-syncs` — the two old crate lists verbatim; 0 rows, its control fired (architecture.md:766): no master cites the old lists.

Counts copied from the tool: `total (3 patterns) · 7 rows over 3 files` · `per class · new 3/1 · standing 2/1 · leaf 2/2 · curation 0/0 · base 0/0`; one part, `sweep-pass-1.1.txt`, read whole.

Rows:
- architecture.md:1056 main-notrait standing dec-yarxguwe (`decision/second-agent-sibling-crate`) — no change: held for the operator (OF-3, inputs#I7 item 3); the row stands with the contradiction named in `founder-forks.md`.
- .claude/docs/services/viola-agent-claude.md:6 main-notrait leaf ×2 — re-derived: the leaf pass (step 3).
- architecture.md:223 main-mcpedge new dec-u3l6bot2 — no change: this wrap's own except list, true (viola-mcp's ServeError, viola-agent-claude declaring none).
- architecture.md:224 main-mcpedge new dec-u7nytkih — no change: the same, the second one-enum row.
- architecture.md:1133-1134 main-mcpedge new dec-lsinj3df..dec-uun4jqhm wrap — no change: this wrap's own crate-direction row («the root bin, viola-agent-claude and viola-mcp depend on it»), true.
- architecture.md:1138 main-mcpedge standing dec-utywhvbc edited — no change: the amended row names viola-agent-claude only as the edge it no longer has.
- .claude/docs/services/viola-state.md:14 main-mcpedge leaf — re-derived: the leaf pass (step 3).

Binds: test-plan §3 ↔ obs-plan §3 and the log schema binds — no row of either side changed (obs-plan gained one scope decision, no field, no harness command).
Curation homes: 0 rows. Judgment bases: 0 rows.

## Leaves
Set: `cascade.py leaves` pass mode, `--add .claude/rules/security.md --add CLAUDE.md` (the plan's harness amendments), `epoch · «Epoch 1 — Foundation» · markerless 5 · gated 0 · open`; `total · pass · 11 group(s) · 21 leaves · 419572 B · unmapped 2`.
Unmapped: `.claude/rules/host-linux.md` (the host leaf — no source states it, no comparer's) · `.claude/rules/testing-src.md` (its source test-plan changed no row this wrap — not compared).
Apply: `total · blocks 16 · applied 16` (`leaves --apply … --only` the 16 ids); by hand 0; declined 0.
- architecture-1 · pass · 5 findings · applied 5 (viola-agent-claude.md :6 retired, :11 omission, :26 stale; conventions.md :15 stale, :54 omission)
- architecture-2 · pass · 1 finding · applied 1 (viola-mcp.md :11) · 1 `@leaf_stands` (viola-state.md:14, read true: it names viola-mcp only as a consumer of viola-state)
- architecture-3 · pass · 2 findings · applied 2 (viola.md :11, stack.md :23)
- architecture-4 · pass · 0 findings
- architecture+obs-plan · pass · 0 findings
- architecture+security-plan · pass · 0 findings
- architecture+security-plan+obs-plan · pass · 4 findings · applied 4 (CLAUDE.md :13, :25, :26, :87 — the module list gains `viola-agent`, viola-mcp's new edge)
- obs-plan · pass · 1 finding · applied 1 (observability.md :14)
- security-plan-1 · pass · 1 finding · applied 1 (security-summary.md :61)
- security-plan-2 · pass · 2 findings · applied 2 (security.md :22, and :24 the `typed_text` path → `viola_agent::typed_text`)
- security-plan+obs-plan · pass · 0 findings
