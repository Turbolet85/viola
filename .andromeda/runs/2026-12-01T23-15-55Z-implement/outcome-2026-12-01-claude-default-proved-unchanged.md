# Implement outcome — 2026-12-01-claude-default-proved-unchanged

**Run:** 2026-12-01T23-15-55Z-implement · rewritten 2026-12-01T23:29Z (date -u)

## Outcome: STUCK — the round stopped at entry 13 by the plan's wording, before any live leg; no start spent

The operator's go (inputs#I7, relayed by the overseer 2026-12-01T23:28:51Z): «Оставить 2.1.333 (Recommended)» — the
round runs on 2.1.333 by its install path, entry 13's PATH reading (2.1.334) NOT a stop for this round — and «Да,
стартуй (Recommended)», the cap of 2 base starts and 1 spare standing. The relay orders: handle entry 13 by the letter
and the tool; if the tool refuses, STOP, say what it printed, and revise the entry through the phase's door; no live
step by hand.

The tool refused both ways:
- `gate.py run … --live-legs --entry 21 --void '13:the operator word inputs#I7 — keep 2.1.333, PATH reading no stop'
  --dry-run` → `--void 13: entry 13 carries no `defer` — nothing to void`, exit 2 (and `--skip` is exit 2 beside
  `--live-legs`, gate-contract §Live round).
- The round fired as written at 2026-12-01T23:29:10Z: `round: STOPPED at 13 (red · contains '2.1.333' ✗) · legs
  fired 0/1 · entries 32 · green 1 · red 1 (13) · recorded 0 · timeout 0 · indeterminate 0 · not-run 30`
  (`evidence/round-232910Z.txt`). Entry 12 green; 14–21 not run.

**Live starts spent: 0 of 2 base + 1 spare.** `default-starts.ndjson` does not exist; WS and R3W never ran.

Next → `/andromeda-phase` (its pending guard offers the plan's revision on the operator's word): entry 13 re-worded so
the 2.1.333 proof does not stop on PATH's newer install (e.g. its expect read against the install path only, or the
PATH reading `expect = []` recorded with the operator's word inputs#I7), then `/andromeda-implement` fires the round
and the operator pass by inputs#I7.

## Non-live gates (entries 1–11) — all green, one firing, no iteration

Trail `.andromeda/runs/2026-12-01T23-15-55Z-implement/gate-2026-12-01-claude-default-proved-unchanged.json`;
summary `entries 32 · green 11 · red 0 · recorded 0 · timeout 0 · not-run 21`.
- 1 fmt · 2 clippy · 3 `nextest -p viola-agent-claude` 769/769 (the 29-id guard among them) · 4 `fixtures/claude`
  byte-equal to `9cebcc926`, 0 untracked · 5 `binary(cli_verify)` 64 passed · 6 census `anchor 2411 · tree 2473 · gone
  0`, 20 deleted test-source lines · 7 `binary(rig_rehearsal)` 48 passed (both rehearsals and the no-stamp refusal) ·
  8 contract binaries 137 · 9 `--unit` 3621 · 10 `--integration` 728 · 11 `--e2e` 419.
- Evidence: `evidence/seam-census.txt`, `evidence/seam-differences.md`, `evidence/no-start-reads-preview.txt` (12–20
  fired by hand at 23:20:53–23:21:02Z before the go: all exit 0, 13 red against its expect),
  `evidence/live-stamps-before.sha`, `evidence/live-rig-before.sha` (from that preview; the round re-takes them).

## Symbols / APIs
- none

## Schema / config
- none

## Files changed
- Tracked: none. Chunk folder: the evidence files above and `evidence/round-232910Z.txt`.

## Deviations
- The no-start reads 12–20 fired by hand once before the go (the tool has no form for round steps without their
  leg); recorded as a preview, not as the round.
- `seam-differences.md` flags 3 deleted lines (the `run::launch::compiled()` call sites) outside the plan's
  four-or-needle classes, and two corrections to research's file list (`state_replay.rs` holds no deletion;
  `cli_open.rs` holds one, difference 3). The counts hold.
- Scope record: none (no tracked file edited).

## Surfaced / stuck
- Entry 13 (plan, `leg = 'round'`, expect `contains 2.1.333` on PATH's `claude`) reads red after mise moved `latest`
  to 2.1.334 at 2026-12-01T22:58:35Z; the operator's word clears it, but the round tool has no form that carries a
  word past a red round step without a `defer`. Not touched: the plan (P2's gated re-base is the only edit this
  skill makes to it).

## Process hygiene
| process | started by | final state |
|---|---|---|
| cargo / nextest / fake agent / harness sessions of entries 1–11 | this run | terminated |
| hand no-start reads 12–20, round entries 12–13 (`claude --version` ×4 in all) | this run | terminated |
| 2 overseer `claude` sessions, the product's `viola wait`, a pinned `viola mcp` | NOT DERIVED (not this run's) | left running — not this run's |

Census at 2026-12-01T23:29:24Z: `census: 4 running` (`gate.py census --comm viola --comm claude --comm viola-live-rig
--comm viola-fake-agent --args projects/viola/target`), the four rows of the last line. No rig started, so no
credentials copy or scratch under the rig's scratch base and no verify probe dir were made by this run; read
2026-12-01T23:29:49Z: the rig's scratch base (`$TMPDIR/viola-rig-<uid>`) absent, no `$TMPDIR/viola-verify-*`, and
`target/live-rig/claude-default` absent.

## Decisions & corrections
- inputs#I6 (the overseer's relay of the operator's word): WS green = 28 pass + 1 absent (browser-tools-prompt),
  counted 29/29; cap 2 + 1 spare; stop before entry 21.
- inputs#I7 (the operator's own words, relayed): keep 2.1.333 by install path, entry 13's PATH reading no stop; the
  cap stands; a tool refusal on entry 13 stops the run for the phase's door.
- Tool refusal: `--void 13:…` → `entry 13 carries no `defer` — nothing to void`, exit 2.
- Recurrence of a standing learning: verification-harness.md 2026-11-13 («the newest installed CLI can move between a
  plan and its live proof»), met at entry 13; the plan's PATH probe asserted the version literal the learning warns
  can move.
