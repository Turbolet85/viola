# Implement outcome — 2026-12-01-claude-default-proved-unchanged

**Run:** 2026-12-02T00-08-43Z-implement · written 2026-12-02T00:19Z (date -u)

## Outcome: HELD BEFORE THE LIVE LEG — every non-live gate green, the no-start reads 27–35 green; entry 36 (R3WB) not fired

Re-entry at step 7 of plan rev 10 by the invocation inputs#I17: the rig edit with its red before green, the
`pair-before-dashes` control, every non-live gate, the no-start reads 27–35, and a STOP before entry 36 — no real
`claude` session started until the overseer's next line. Not yet an outcome word: the run resumes at the live round
(entry 36, `gate.py run --live-legs --entry 36`) on that line, then the operator pass. No chunk report yet (written
once the round reads), no matrix ref (v3-03's drive clause is unproven).

- **Step 7 (rig edit), three listed files.** `Arm::run_pair` builds `--model haiku` for R2, R3B, R3, CX, SF, AV and
  nothing for MB and every unwrapped arm; `plan_of` sets `Plan::run_pair` for `rehearse` and `live` alike; the live
  branch's child-args pair narrowed to `VC | TC`; `run_child`'s wrapped branch builds `--home <vhome> run <pair> <name>
  -- <program> <child args>` (bwrap wraps the same args) and puts `handed-model` / `handed-effort: none` in the summary
  before the spawn; label `R3WB` → `Arm::R3`, seeding `wake-stamp.json`; unit rows (`R3WB` in the label table,
  `the_wrapped_arms_hand_viola_run_the_pair_and_no_other_arm_does`); the r3w rehearsal asserts the two handed words
  and the fake agent's start receipt.
- **7b red first** (pair after `--`): entry 13 `red · exit 0 ✗ (exit 100)`, the case failed on the rig's exit 1 with
  `refused: shape`, `child: exit 2`, no `session-start` — the live R3W's own words (`evidence/rig-red.txt`).
- **7c green:** entry 13 `green · exit 0 · 10.27s` (after one witness fix, below).
- **Step 8 control:** `control pair-before-dashes · entry 13 · holds — in place green, removed red · exit 0 ✗ (exit
  100) · 50.54s · 11.84s`; `control: 1 holds · … · clone removed` (`evidence/rig-control.txt`).
- **Step 9, entries 1–13, one block firing (call 2026-12-02T00:14:00Z):** `entries 45 · green 13 · red 0 · recorded 0 ·
  timeout 0 · not-run 32`. Counts from the logs: 3 → 769/769 · 5 → 64 · 6 → `anchor 2411 · tree 2474 · gone 0`,
  deleted test-source lines 20 · 7 → 48 · 8 → 137 · 9 → 3622 · 10 → 728 · 11 → 419 · 12 → 396 · 13 → 2 passed.
- **Entries 27–35 (no start), fired by hand at 2026-12-02T00:17:45Z–00:17:46Z** (`evidence/no-start-reads-r3wb.txt`):
  27 `census: 0` · 28 `2.1.333 (Claude Code)` · 29 `53a3db89e78ed4b8ba7c570f10667ac1e58fdce7d0e3c8f0e69bc1bb13aa4e89  target/debug/viola`,
  `7702ca5494cd86918fa5842ac54f17d9a37833ac4997b1ce6142b2114730af14  target/debug/viola-live-rig` · 30 `census: 0` ·
  31 `4745ade20f1b729b74c3e56b4e5ff296d58414301a87bb47386c061ddde539d2  target/live-rig/claude-default/wake-stamp.json`,
  no R3WB or R3W-2 ledgered · 32 exit 0 (scratch base empty or absent) · 33 exit 0, no output (382 files byte-equal) ·
  34 recorded, `verdict QUIET` · 35 exit 0. Every expect held.

**The start held (entry 36), verbatim:**
`cargo run -q -p viola-e2e --bin viola-live-rig -- live R3WB --cli 2.1.333 --wake interval --stand 300 --deadline 900 --cap 3 --spare 1 --out "$PWD/target/live-rig/claude-default" --ledger .andromeda/cache/chunks/2026-12-01-claude-default-proved-unchanged/evidence/default-starts.ndjson`
— fired on the overseer's line by `gate.py run --chunk 2026-12-01-claude-default-proved-unchanged --run-dir
.andromeda/runs/2026-12-02T00-08-43Z-implement --live-legs --entry 36`, which re-fires the `round` entries 27–35 through
the tool first, then R3WB; the spare (38) only on R3WB's `wake: unfired`. The rig's sources to read whole:
`crates/viola-e2e/src/bin/viola-live-rig.rs` and every file of `crates/viola-e2e/src/rig/`.

## Symbols / APIs
- `viola_e2e::rig::Arm::run_pair(self) -> Vec<String>` (new, pub) · `viola_e2e::rig::Plan::run_pair` (new pub field) ·
  private `RUN_MODEL`, `handed_model` in `crates/viola-e2e/src/rig/mod.rs` · label `R3WB` in `Arm::of_label` and
  `StampShape::of`.

## Schema / config
- none (the rig's summary gains two closed words, `handed-model` and `handed-effort`).

## Files changed
- `crates/viola-e2e/src/bin/viola-live-rig.rs` · `crates/viola-e2e/src/rig/mod.rs` · `crates/viola-e2e/tests/rig_rehearsal.rs`
  — all three in research's Files to modify; `gate.py scope`: `scope: clean — changed 3 · listed 3 · recorded 0`.
- Chunk folder: `evidence/rig-red.txt`, `evidence/rig-control.txt`, `evidence/no-start-reads-r3wb.txt`;
  `evidence/seam-census.txt` re-written by entry 6.

## Deviations
- **Step 7d's receipt witness re-keyed.** The plan reads «exactly one `start` line with a non-null `model` … WS's verify
  children hand none». Measured false: `viola verify`'s typed runs hand `--model haiku` with no effort
  (`src/cmd/verify/typed.rs:97`); entry 13's second firing read 8 verify starts `("haiku", null)` beside r3w's
  `("haiku", "medium")` while every rig word was green (13.2.log). The witness now selects the `start` lines with a
  non-null `effort` — only `viola run`'s launch pair hands one — and asserts exactly `[("haiku", "medium")]`. Same
  intent, the premise corrected; the control (step 8) then read `holds`.
- The receipt read stands beside `testing.md` §What to assert («a claim about the child's argv read from … /proc, never
  from the fake agent's receipt, which records no argv»): the receipt's `start` line does carry the parsed `--model`
  / `--effort` words (`src/bin/viola-fake-agent.rs:1085-1086`), the plan's step 7d chose it, and the rule's «records
  no argv» clause is stale for those two keys — for the wrap's reading.
- Entries 27–35 fired by hand (the tool has no form for `round` steps without their leg: `--entry 35` exit 2). The
  round tool fires them again as itself before R3WB.
- Two respellings in `evidence/no-start-reads-r3wb.txt` (entries 32 and 35, `/tmp` → `$TMPDIR`) for hygiene; the
  plan's texts name `/tmp`.
- Scope record: none.

## Surfaced / stuck
- none.

## Process hygiene
| process | started by | final state |
|---|---|---|
| cargo / nextest / harness sessions / fake agents of entries 1–13 (four firings of 13) | this run | terminated |
| the control's clone build and its two firings of entry 13 | this run (gate.py control) | terminated; clone removed |
| hand reads 27–35: `viola-live-rig census` ×2, `claude --version` ×1 (2.1.333 by path), two cargo builds | this run | terminated |
| 2 `claude` sessions (an overseer and one other), the product's `viola wait`, a pinned `viola mcp` | NOT DERIVED (not this run's) | left running — not this run's |

Census at 2026-12-02T00:18:18Z: `census: 4 running` (`gate.py census --comm viola --comm claude --comm viola-live-rig
--comm viola-fake-agent --args projects/viola/target`), none of them this run's. No rig live start, so no credentials
copy or scratch was made (entry 32 read the scratch base empty or absent).

## Decisions & corrections
- inputs#I17 (the invocation, the session user): re-enter at step 7; STOP before entry 36; no real claude until the
  overseer's next line; no window, mutation run, wake or timer; every time from `date -u`. Followed: none started.
- Plan premise corrected (step 7d's witness), measured, above.
- Guard refusals: two (a `cd` into the skills dir; a `rec.py query` piped into `cut`), each re-issued once in the
  form the guard passes.
