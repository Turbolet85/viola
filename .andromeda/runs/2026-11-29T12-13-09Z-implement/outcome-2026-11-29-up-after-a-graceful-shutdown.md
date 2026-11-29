# Outcome — 2026-11-29-up-after-a-graceful-shutdown (implement run 2026-11-29T12-13-09Z-implement)

**Outcome: green** (1 fix iteration) · smoke ✓ · Next → the OPERATOR PASS (entries 19 pre-push, 20 hygiene, 21 push,
22 the `ci.py conclusion` read), then `/andromeda-wrap-session`.

## Files changed (16; `gate.py scope`: clean — changed 16 · listed 13 · recorded 3)
- `crates/viola-core/src/lib.rs` · `crates/viola-state/src/board.rs` · `crates/viola-state/src/replay.rs` ·
  `crates/viola-state/tests/state_events.rs` · `src/cmd/run.rs` · `src/cmd/run/test_cases.rs` · `src/cmd/up.rs` ·
  `src/bin/viola-fake-agent.rs` · `src/bin/viola-fake-agent/test_cases_opts.rs` · `scripts/r4-up.sh` ·
  `tests/cli_up.rs` · `tests/run_cli.rs` · `tests/contract_bounded_readers.rs`
- companions (scope record): `src/human/fleet.rs`, `src/console/mod.rs`, `tests/hook_events.rs`

## Deviations, with justifications
1. **Step 13 not done.** The hand run of the clone's rewritten `scripts/r4-up.sh … after --rehearse` over an old-rule
   scratch build (`~/.cache/viola-r4fail-20261129T122850Z`, built) was refused by the permission classifier
   («Destructive or Unwanted Actions»). On the delegate's word (inputs#I5, viola-overseer): not routed around; P4's
   measured red (research Measurement 5) stands as the fail side; the scratch build stays for the desk.
   `evidence/r4-fail.md`.
2. **Per-control `--timeout` values** (plan's control table: 900 · 900 · 600 · 900 · 900) cannot take effect: each
   fired entry (9, 5, 7) carries its own `timeout` key, which wins over `--timeout`; the controls ran with
   `--timeout 900` as the default, all five read `holds`.
3. **`r4-up.sh` `close_instance`** also ends the instance's recorded stand-in after its wrapper (not in step 12's
   list): under `--session-end-on-term` a revived stand-in would otherwise outlive its TERMed wrapper up to
   `TERM_WAIT` (12 s) after the script exits. Same file, in-intent.
4. **`up_plan_takes_an_instance_ended_by_a_session_end_alone`** is a board-to-pick case (it builds a log with a
   `session-start` and a `session-end` and reads `gone_instances` → `pick`), not a bare `Reading` table row.
5. **`tests/cli_up.rs`'s `x-exited`** is started by `viola run … -- claude` under an outer PTY the case drives
   (Ctrl-C ends the child by itself): `viola open`'s stand-in `foot` gives a case no key path. Its named re-open
   reads `x-exited  live  unplaced` (no window record).
6. **`run_records_no_exit_for_a_child_ended_nonzero`** is a two-row table: `/usr/bin/false` → no record, and
   `/usr/bin/true` → one record (the positive beside the negative).

## Scope record
- `src/human/fleet.rs` · companion · serves `crates/viola-state/src/board.rs` · self
- `src/console/mod.rs` · companion · serves `crates/viola-state/src/board.rs` · self
- `tests/hook_events.rs` · companion · serves step 10 · self

## Guard entries
none — the plan holds no `gate.py guard` entry.

## Gates (final block, `gate-2026-11-29-up-after-a-graceful-shutdown.json`): entries 22 · green 17 · red 0 · recorded 1 · not-run 4
Earlier red (recorded before the fix): firing 1, entries 9 and 17 — `run_records_its_childs_own_clean_exit`
panicked `tests/run_cli.rs:799:29: a line` (the case read the log after `Wrapper::stop()`, which drops the home);
fixed to `stop_keep`, then 9, 17 and the block green. 708 of 709 integration tests passed in the red firing.

## Controls (`evidence/control-1.txt`): `control: 5 holds · 0 timeout · 0 does not hold · 0 unreproduced · clone removed`

## Process hygiene
| process | started by | final state |
|---|---|---|
| the rehearsals' wrappers, stand-in agents and stand-in `foot`s (entries 12, 13, twice each) | this run | terminated — `census` (comm viola · viola-fake-agent · foot · claude; args `projects/viola/target/debug/viola` · `viola-r4fail` · `target/r4/`) lists none of them |
| the harness smoke session (overseer, builder) | this run | terminated — cleanup `processes_gone:true`, `endpoint_gone:true`, `killed:[]` |
| the 25 processes the census lists (host overseer sessions, the prototype's builders, `child-a`'s revived session, the product's two `viola wait viola-builder`) | not this run (NOT DERIVED) | left running — the operator's and the overseer's |

## Decisions & corrections
- Classifier refusal (verdict «Destructive or Unwanted Actions») of the hand run of a scratch clone's
  `scripts/r4-up.sh` — not routed around; delegate viola-overseer's word inputs#I5: «a classifier's refusal is not
  routed around, by the operator's hand or the tool's clone; P4's measured red … stands … leave the scratch build
  for the desk (remove nothing)».
- Bash-guard refusals, each re-issued once in the passing form: a `cd` into a skill references dir; a `cat`
  heredoc to a scratch file; a pipeline tool's stdout redirected to a file; a `cd` into the scratch clone.
- Sweep hazard: `Wrapper::stop()` drops its `StampedHome`, removing the home, so a case that reads the events log
  after a stop takes `stop_keep` (measured: firing 1's red).
