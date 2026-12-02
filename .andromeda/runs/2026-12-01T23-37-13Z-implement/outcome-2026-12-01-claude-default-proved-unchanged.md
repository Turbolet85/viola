# Implement outcome — 2026-12-01-claude-default-proved-unchanged

**Run:** 2026-12-01T23-37-13Z-implement · written 2026-12-01T23:41Z (date -u)

## Outcome: STUCK — the round ended red at entry 24 (R3W `refused: shape`); WS green; both base starts spent, spare unspent

Re-entry at the round on plan rev 7, by the go inputs#I11 (the operator's own words, relayed by the overseer) and the
invocation inputs#I12.

- Entries 12–21 (`--live-legs --entry 21`, 23:38:27Z): `round: COMPLETE · legs fired 1/1 · entries 32 · green 8 ·
  red 0 · recorded 2 · …` — 12 green (the install path reads 2.1.333), 13 recorded (PATH reads 2.1.334, no stop by
  the operator's word), **WS green**: `verify-exit: 0`, `pass-count: 29/29`, `browser-tools-prompt: absent`,
  `failing: none`, `kept-stamp: written`, `keys: none`, `census: 0`, `credentials: removed`, `scratch: absent`,
  `user-config: changed-by-others`. `evidence/round-233827Z.txt`.
- Entries 22–24 (`--live-legs --entry 24`, 23:39:37Z): `round: STOPPED at 24 (red · exit 0 ✗ (exit 1)) · legs fired
  1/1 · …` — 22, 23 green; **R3W red**: `stamp-seeded: yes`, `box: down`, `trust: absent`, `modal: none`, `keys:
  none`, `refused: shape`, `child: exit 2`, `settle-ms: 402`, `census: 0`, `credentials: removed`, `scratch: absent`,
  `user-config: unchanged`; no `session-start`, no send, no wake. `evidence/round-233937Z.txt`.
- **Starts: 2 of 2 base spent; the spare not fired** (its one case is `wake: unfired`; this red is no such case).
- After-reads (no start): 27 census green (`census: 0`), 28 green (real `~/.viola/ledger/stamps.json` and every
  `target/live-rig/` file outside `claude-default/` byte-equal), both `history: unmoved`; at 23:40:38Z the rig's
  scratch base `$TMPDIR/viola-rig-<uid>/` is empty (no `.credentials.json`, no scratch) and no `$TMPDIR/viola-verify-*`
  stands. `evidence/operator-27-28.txt`.
- Entries 29–32 (guard, hygiene, push, CI) NOT fired: the invocation ends the turn at a red. No commit, no push.
- Entries 1–11: green in run `2026-12-01T23-15-55Z-implement` on the same tracked tree (plan rev 7 re-enters at step 6);
  not re-fired here.

## The cause (read from the code; no start made to confirm it)
The rig's live branch adds `--model haiku` after the dashes for every wrapped arm
(`crates/viola-e2e/src/bin/viola-live-rig.rs:319`; spawn `viola --home <scratch> run <name> -- <claude> --model haiku`,
`crates/viola-e2e/src/rig/mod.rs:1208-1226`). `viola run` has refused a model or an effort among the program's words
since 2026-11-23 (`ddf3b4118`, model and effort at launch): `pair_after_dashes`, `ArgumentConflict`, exit 2
(`src/cmd/run.rs:109-114`, `checked` from line 118; `run_args_refuse_a_pair_in_the_callers_words`, its `spaced` case
`-- claude --model x`, `src/cmd/run/test_cases_start.rs:259`). `ddf3b4118` is an ancestor of the anchor `9cebcc926`,
so it is no seam difference: the rig's wrapped arm and `viola run` have disagreed since 11-23, after the last live R3W
(11-20). The rehearsal (`binary(rig_rehearsal)`, entry 7) runs the fake branch, which never sets that pair, so no gate
could see it: a structural blind spot.

A fix is a rig edit (the wrapped arm handing the pair as `viola run --model haiku` before the dashes, or dropping it),
outside research's lists (none) — a widening for the operator's word — and a further live R3W beyond this chunk's cap.
Neither is this run's. v3-03 stays unclaimed; no ref written.

Next → the operator's call, through the overseer: re-plan via `/andromeda-phase` (its revision offer) with the rig fix
and a new start granted, or carry the R3W clause to a later entry.

## Symbols / APIs
- none

## Schema / config
- none

## Files changed
- Tracked: none (`gate.py scope`: `scope: clean — changed 0 · …`). Chunk folder: `evidence/round-233827Z.txt`,
  `evidence/round-233937Z.txt`, `evidence/operator-27-28.txt`, `evidence/live-round.md`, `evidence/default-starts.ndjson`
  (the rig's ledger, 4 lines), `evidence/live-stamps-before.sha` and `evidence/live-rig-before.sha` (re-taken by entry 16).

## Deviations
- Entry 25 (census after R3W) not fired: the round tool reaches it only through `--entry 26`, which fires the spare.
  Entry 27 (the census after the last leg, keyed operator for this case) stood in for it: `census: 0`.
- Entries 1–11 not re-fired in this run (plan rev 7, Implementation notes, revision 1).
- Scope record: none.
- Hygiene P1 refused three `/tmp/…` spellings; respelled `$TMPDIR/…` — in `evidence/round-233827Z.txt` line 7 that
  rewrites the tool's verbatim entry-18 line (the plan's own `run` text), the only change to a quoted line.

## Surfaced / stuck
- Entry 24 red: the rig's wrapped live arm passes `--model haiku` after `--`, which `viola run` refuses (exit 2)
  since 2026-11-23. Not touched: the rig, the plan, any tracked file.

## Process hygiene
| process | started by | final state |
|---|---|---|
| round entries 12–24: `claude --version` ×2, cargo builds, the rig (census ×2, WS, R3W), WS's `viola verify` and its 9 claude children, R3W's `viola run` | this run (legs and round steps) | terminated (rig `census: 0` in WS, R3W, 22 and 27; round census found no survivor) |
| operator entries 27–28 | this run | terminated |
| 3 `claude` sessions (overseers and one other), the product's `viola wait`, a pinned `viola mcp` | NOT DERIVED (not this run's) | left running — not this run's |

Census at 2026-12-01T23:41Z: `census: 5 running` (`gate.py census --comm viola --comm claude --comm viola-live-rig
--comm viola-fake-agent --args projects/viola/target`), none of them this run's.

## Decisions & corrections
- inputs#I11: the go — keep 2.1.333 by install path; cap 2 base + 1 spare; a red live reading ends the round; no
  SIGKILL at the rig. Followed: no SIGKILL sent, no stop form fired, no spare.
- inputs#I12: the invocation — end the turn at a red; no window, mutation run, wake or timer. None started.
- Structural blind spot (not a standing learning checked against the rule files): the rig's live branch builds an
  argv the rehearsal's fake branch never builds.
