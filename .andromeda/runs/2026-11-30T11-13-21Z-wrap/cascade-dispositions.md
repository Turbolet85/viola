# Cascade dispositions — 2026-11-28-console-actions (GATED WRAP)

## Step 2 — the sweep
No operation landed (every proposer `@none`, main raised none): no `rows-land` dry run wrote a pattern file and main
holds no `cascade-patterns.toml` — the step-2 sweep is skipped: no pattern in any file. The binds (test-plan §3 ↔
obs-plan §3 · §6, a11y schema ↔ the log schema): no master changed, so no bind moved.

## Leaves
Mode: WHOLE (`cascade.py leaves --all`). This gated wrap closes Epoch 6 («Epoch 6 — The fleet console»: markerless 0,
its one gated record this one, flipped complete at P7); the set's `epoch ·` row read `gated 1 · open` before the flip
and did not refuse the pass (`pass: no source changed — no group`), so the whole mode was run as the letter orders at
an epoch's last entry. Set: `total · whole · 17 group(s) · 27 leaves · 536856 B · unmapped 2`. Comparers: one batch
`leaf`, 17 of 17 pass. Apply: `total · blocks 18 · applied 14 · held 4`.

| group | findings | applied | by hand | declined |
|---|---|---|---|---|
| a11y-plan | 1 | 0 | 0 | 1 |
| architecture-1 | 1 | 1 | 0 | 0 |
| architecture-2 | 0 | 0 | 0 | 0 |
| architecture-3 | 3 | 2 | 0 | 1 |
| architecture-4 | 0 | 0 | 0 | 0 |
| architecture+security-plan | 0 | 0 | 0 | 0 |
| masters | 1 | 1 | 0 | 0 |
| architecture+design-system+layout-templates | 3 | 3 | 0 | 0 |
| architecture+test-plan+obs-plan | 1 | 1 | 0 | 0 |
| security-plan-1 | 3 | 3 | 0 | 0 |
| security-plan-2 | 0 | 0 | 0 | 0 |
| security-plan+obs-plan | 0 | 0 | 0 | 0 |
| design-system+layout-templates | 3 | 2 | 0 | 1 |
| test-plan-1 | 0 | 0 | 0 | 0 |
| test-plan-2 | 0 | 0 | 0 | 0 |
| test-plan+obs-plan | 2 | 1 | 0 | 1 |
| obs-plan | 0 | 0 | 0 | 0 |

Declined, each with why:
- `leaf-a11y-plan.md/.claude/docs/a11y-summary.md:29#1` (omission, the BAY context line beside the `CAPTION` pin) — a
  detail that stays in its master: no reader of the leaf acts against ctr-2t7hahyo for its absence.
- `leaf-architecture-3.md/.claude/docs/services/viola.md:34#1` (stale, `role_of` and `console`) — FALSE against the
  code: `role_of` files `console` under `cli` (`src/main.rs` `role_of`, its `case::console` and
  `case::console_after_home` rows read `Role::Cli`); the console's own `console` process-log file is a different fact
  (`crates/viola-core/src/obs.rs`). The leaf stands.
- `leaf-design-system+layout-templates.md/.claude/docs/design-summary.md:50#1` (stale, mid-run home widened) — the leaf
  is true: the `process-exit` line of detail `strict-modes-failed` it names stands in security-plan (the console's
  mid-run strict-modes refusal); design-system ctr-3wdz5d64 states the screen output only and omits the log line. Not
  stale.
- `leaf-test-plan+obs-plan.md/.claude/rules/observability.md:40#1` (stale, «nine CLI frame verbs» → «eight») — the
  leaf is true and the SOURCE is stale: the CLI frame verbs that connect are nine (`send`, `wait`, `last`, `answer`,
  `pause`, `release`, `link`, `unlink`, `switch` — each `src/cmd/{verb}.rs` calls `client::connect`; security-plan's
  own list names the same nine); obs-plan `contract/socket-dir-refused-exit/codes` (ctr-4xjxwogo r2) still says
  «eight», from before `switch`. This report carries no fact of it, so no master operation is raised here
  (`amendment-flow.md` §Validate, its opening rule): CARRIED to the next route entry at P5 to land on its wrap.

Unmapped:
- `.claude/rules/host-linux.md` (host) — the host's own statements, no source states them: no comparer's, no edit.
- `.claude/rules/testing-src.md` — a pointer leaf to `.claude/rules/testing.md`'s section headings, restating no master
  text: no master source; it stays true while those headings stand (testing.md unchanged by this pass).
