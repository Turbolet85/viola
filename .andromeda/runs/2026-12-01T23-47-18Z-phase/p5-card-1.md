# P5 review — 2026-12-01-claude-default-proved-unchanged · revision 2 (written 2026-12-02T00:04:30Z)

**Plan:** `.andromeda/cache/docs/2026-12-01-claude-default-proved-unchanged/plan.md` (rev 10), to open in an editor.
No plan stands in the chunk's folder; writing in that file changes no record until a `put`.
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-claude-default-proved-unchanged`
is a diff of the chunk's records. Nothing live was started in this phase.

## Why the revision
Implement run `2026-12-01T23-37-13Z-implement` stopped STUCK at R3W. WS read green: 29/29 counted, its kept stamp
written. R3W then read `refused: shape`, `child: exit 2`, before any session began. The cause, read from the code: the
rig's live branch alone sets `--model haiku`, as the child's words after `--` (`viola-live-rig.rs:316-320`, appended at
`rig/mod.rs:1220-1226`). `viola run` has refused that since `ddf3b4118` (2026-11-23). The rehearsal never set the pair,
so no gate could see it. The operator's own word, relayed (inputs#I14): fix the rig, rehearse the same argv, then ONE
more base start on haiku with WS's stamp re-used, and the spare for `wake: unfired` alone. The P4 fork (inputs#I15,
the driving overseer's answer): no read of the launch line, so no row widens.

## What changed (plan rev 7 → 10)
1. **The rig edit (step 7), three test-only files:**
   - `rig/mod.rs`, `bin/viola-live-rig.rs`, `tests/rig_rehearsal.rs`. No product file changes; `pair_after_dashes` is
     untouched.
   - One function of the arm builds `run_pair`, set in `plan_of` for both `rehearse` and `live`: `--model haiku` for
     R2, R3B, R3, CX, SF and AV.
   - `run_child` places the pair between `run` and the name, before `--`.
   - The summary prints `handed-model: haiku` and `handed-effort: none`.
   - The r3w rehearsal asserts those two words and the fake agent's start receipt reading `haiku` / `medium`.
2. **Red before green:** implement places the pair after `--` first, and the r3w entry (13) must read red
   (`evidence/rig-red.txt`); then before `--`, green.
3. **The `pair-before-dashes` control** is a one-shot `gate.py control` on entry 13: it moves the pair back after
   `--`. Its case fails on an assertion, never on the kill.
4. **The guarded branch still cannot reach a real start.** `rehearse` takes its child from `--program`, the fake, and
   never names the mise install dir. The live arm refuses under `CI`. The no-stamp rehearsal still refuses `stamp`,
   exit 3, before any spawn, because the seed is placed after the argv is built and before the spawn.
5. **Arms per pair** (each measured):
   - R2, R3B, R3, CX, SF, AV: pair after `--`, refused. Mended, one shared branch; the round fires R3.
   - S1 (TS): `run_ts` appends `run_args` after `--` too (`mod.rs:1430-1439`), so it is refused the same way. This
     corrects the overseer's reading. It is not mended (no entry fires it); it is the carry below.
   - VC (S0C), TC (S2): a bare `claude`, which parses the pair. Unchanged.
   - MB: none.
6. **New label `R3WB` for base start 3.** `R3W` is ledgered, so the rig refuses it `spent`
   (`ledger.rs:88-89`). `R3WB` parses to the R3 arm, seeds the wake stamp, and is a base label. A unit row covers it.
7. **The round's new span** (entries 27–38). `--entry 36` fires the `round` entries after R3W's leg (27–35), then
   R3WB:
   - the census;
   - the install path reads 2.1.333;
   - the plain build re-built and hashed, which must contain `53a3db89e78ed4b8ba7c570f10667ac1e58fdce7d0e3c8f0e69bc1bb13aa4e89  target/debug/viola`;
   - the census again;
   - the kept stamp's sha `4745ade2…`, with no R3WB or R3W-2 ledgered;
   - the scratch base empty;
   - the 382 files of `target/live-rig/` outside `claude-default/` byte-equal to the before-WS list;
   - the host read;
   - `/tmp` free space.

   The spare (38) is moved after R3WB. Entries 14–26 are the fired rev-7 round, kept as records: WS and R3W are never
   fired again, and the rig would refuse them `spent`.
8. **Operator pass:** the guard now allows the three rig files, and `pre-push` is added because the chunk now has a
   source delta.

## The live start — what it is
- **Command (entry 36), fired only on the overseer's next line after implement stops:**
  `cargo run -q -p viola-e2e --bin viola-live-rig -- live R3WB --cli 2.1.333 --wake interval --stand 300 --deadline 900 --cap 3 --spare 1 --out "$PWD/target/live-rig/claude-default" --ledger .andromeda/cache/chunks/2026-12-01-claude-default-proved-unchanged/evidence/default-starts.ndjson`
- **Model and effort:**
  - `viola run --model haiku <name> -- claude`. viola hands the child `--model haiku --effort medium`.
  - **The effort is the configured default, `medium`.** The rig hands none, the scratch home's `config.json` keys no
    `default_effort`, so `DEFAULT_PAIR` applies.
  - Whether claude 2.1.333 honours an effort on haiku is unmeasured. A string search of the install, with no start,
    finds an `effort_unsupported` retry path. A refusal would read `session-start` absent: red, and the round ends.
  - The pre-seam R3W of 2026-11-20 ran with no effort. Handing the pair predates the anchor, so it is no seam
    difference.
  - Per your answer, there is no live read-back of the model. The summary prints `handed-model: haiku`, which is what
    the rig built.
- **The cap's arithmetic:**
  - The ledger holds 2 base starts (WS, R3W) and 0 spares.
  - R3WB runs with `--cap 3 --spare 1` and is base start 3.
  - The spare R3W-2 runs with `--cap 3 --spare 1` only on R3WB's `wake: unfired`.
  - The rig reads the ledger's own lines, so a label it holds is `spent` whatever the counts. No stale count can
    re-admit WS or R3W, a fourth base label reads `cap`, and a second spare reads `cap`. Each refusal is exit 3 before
    the ledger line.
- **No-start reads before it:**
  - **The kept stamp** is present and byte-equal to what WS wrote: sha `4745ade2…`, `written_at` and `verified_at`
    23:39:20.062Z, matching the WS summary time.
  - **The rebuilt `viola`** is predicted byte-equal to `53a3db89…`, because the edit touches nothing in the viola
    binary's graph. If it differs, the version gate would still read 2.1.333 verified, since the stamp holds no build
    key. But R3WB would then drive a build WS never verified, so the atom reads red and the round stops before the
    start.
  - **The install path** reads 2.1.333.
  - **The scratch base** is absent.
  - **The 382 files** are byte-equal.
- **Red ends the round**, and v3-03 is then not claimed at the wrap.

## Goal · criteria · touchpoints
- Goal: the default `claude` adapter behind the seam reads as before the seam (anchor `9cebcc926`) on four clauses:
  - tests;
  - ledger rows;
  - the WS stamp (green, recorded);
  - one wrapped drive on haiku: R3WB, or its spare.
- Criteria: 7 (clauses 1–4, the rig, security, matrix#v3-03).
- Touchpoints: modify 3 (`crates/viola-e2e/src/bin/viola-live-rig.rs`, `crates/viola-e2e/src/rig/mod.rs`,
  `crates/viola-e2e/tests/rig_rehearsal.rs`), new 0.
- Test Commands: 45 entries:
  - 1–13 non-live;
  - 14–26 the fired rev-7 round;
  - 27–38 the new span (R3WB 36, spare 38);
  - 39–45 operator.
- Research: lists synced to the revision's delta (+3 −0), rev 4; not re-derived since the take-up's rev 2.

## Mechanical checks (all on rev 10)
- (0) The fence parses: 45 entries, no env refusal.
- The baseline listing: seen green 5 · new (key) 8 · leg 32. Baseline runs:
  - entry 12 green, 395 of 395;
  - entry 13 green, 2 of 2, 47.06 s. It is vacuous until step 7d's assertions exist; their red is implement's step 7b.
- (20) `round: DRY-RUN · legs 4`.
- Research lists parsed (3 items).
- (10) Inputs: 15 entries, unparsed 0. I5–I7, I10 and I12 are uncited, which is information.
- planlint: 1 hit, fixed. Entry 38's note lacked `atom from`.
- (13) `scope sync: PASS · delta +3 −0`.
- (12 d) The «unchanged»/«byte-equal» claims were read against step 7: the rehearsals' out dirs are per-case temp
  dirs, so the 382-file and stamp reads are not touched by step 9.
- Validation-1: aligned. The rig edit serves clause 4, and no product behaviour changes.

## Capability — concretization preview (the never-weaken checkpoint)
- **matrix#v3-03 is re-claimed after the word** with a dated note. The current acceptance's drive clause:
  > «one live wrapped claude 2.1.333 session under that stamp reads `session-start: seen`, two replies `ok`,
  > `wake: fired` by `harness` and `wheel-after-fire: kept`, as the pre-seam R3W of 2026-11-20 read — within the
  > operator's cap of 2 base starts and 1 spare»
- **Proposed:**
  > «one live wrapped claude 2.1.333 session on `haiku` under that stamp reads `session-start: seen`, two replies
  > `ok`, `wake: fired` by `harness` and `wheel-after-fire: kept`, as the pre-seam R3W of 2026-11-20 read — within
  > the operator's cap of 3 base starts (the third granted after R3W read red before its session, inputs#I14) and
  > 1 spare»
- Every other clause stays word for word. Nothing is weakened: the outcome words are the same, and the cap grew only
  by his word.

## Beyond the plan
- ENDED — The operator hears, before the start, that WS's green is 28 pass and 1 absent (the browser-tools prompt the
  rig's seed suppresses), counted 29 of 29 — card point 1, the overseer's to put. (standing —
  .andromeda/runs/2026-12-01T22-12-27Z-phase/p5-card-2.md) Ended: WS has run, and he was told its reading
  (inputs#I14).
- v3-03's requirement line is re-worded at the next route's Phase A (inputs#I3 Q2); until then the admission stands in
  v3-03's claim note. (standing — .andromeda/runs/2026-12-01T22-12-27Z-phase/p5-card-2.md)
- `rig_rehearsal_ws_keeps_the_wake_stamp_at_26_rows` asserts `29/29` under a name that still says 26
  (`crates/viola-e2e/tests/rig_rehearsal.rs:1367`): carried by the report to the wrap's route adaptation. (standing —
  .andromeda/runs/2026-12-01T22-12-27Z-phase/p5-card-2.md)
- NEW — a carry: the rig's `S1` arm (`run_ts`, `crates/viola-e2e/src/rig/mod.rs:1430-1439`) still hands `--model haiku`
  after `--`, which `viola run` refuses. It is not mended here because no entry fires it. Owner: the wrap's route
  adaptation, as a Carry-forward on the next route entry that fires S1.
- NEW — the grant itself: one live base start beyond the earlier cap of 2 (R3WB), the spare unchanged
  (inputs#I14, the operator's own word relayed). Anything beyond is asked plainly first.

Apply? (yes / review / cancel)
