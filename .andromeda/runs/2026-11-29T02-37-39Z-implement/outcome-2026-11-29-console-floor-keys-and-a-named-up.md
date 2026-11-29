# Outcome — 2026-11-29-console-floor-keys-and-a-named-up

**Run:** 2026-11-29T02-37-39Z-implement · **Outcome:** green (1 iteration) · smoke skipped — no boot-path change
(the console surface ran as the P2 PTY entries) · **Next:** the OPERATOR PASS — entries 16 (`bash scripts/agent-run.sh
pre-push`, the truncated-profile WATCH read there), 17 (`gate.py hygiene`), 18 (the push, the operator's), 19
(`ci.py conclusion --sha HEAD --wait 1800`) — then `/andromeda-wrap-session`.

## Files changed
- `src/cmd/up.rs` — `pick`'s named arm takes every gone instance; `Pick::NotTaken` and its `select` arm removed; the
  module doc, `UpArgs::names`' help and `pick`'s doc say the named rule; the unit tables re-cut and two added.
- `src/console/mod.rs` — `run` reads the size ahead of the press; `State::press_read` takes `fits` and, below the
  floor, lets only Ctrl-C (every mode) and `q` (the list) act, every other key `unbound` with the mode kept; the
  three existing `press_read` sites pass `true`; six new cases.
- `tests/cli_up.rs` — `up_leaves_out_an_instance_ended_on_purpose_or_this_boot` renamed
  `up_unnamed_leaves_out_ended_or_this_boot_and_named_takes_them`, three instances.
- `tests/tui_console.rs` — the back-dating dropped from `console_revive_reaches_an_ended_instance`;
  `console_scroll_follows_the_selection` rewritten as `console_below_the_floor_drops_the_selection_keys`;
  `console_prompt_kept_below_the_floor_is_drawn_again_once_it_fits` added.

## Deviations (with justification)
1. `select` touched (plan step 1: «`select` … not touched»): once the named arm always takes a gone instance,
   `Pick::NotTaken` is never constructed and `-D warnings` fails on dead code; the variant and its one `select` arm
   (`Pick::NotTaken => lines.push(…, Outcome::NotTaken)`) left. The not-scanned `NotTaken` line (`Outcome::NotTaken`,
   the `for name in &args.names` loop) is unchanged and still read by `cli_machine_contract` (entry 7 green).
2. `boot_time` kept in `tests/tui_console.rs` (step 7: «the `boot_time` import with it where nothing else reads
   it»): it is the file's own helper (`fn boot_time`), still read by the killed-wrapper `v` case beside it, so it
   stands — the plan's own condition.
3. The interrupt table names `crate::console::Mode` in its case attributes: rstest's case module moves `super::`, and
   the test module defines a `Mode` of its own.
Scope record: none — `gate.py scope` clean (changed 4 · listed 4 · recorded 0).

## Symbols / APIs
- `cmd::up::pick` — body changed (named → `Candidate` for every gone instance); one product caller, `select`.
- `cmd::up::Pick` — variant `NotTaken` removed.
- `console::State::press_read(keys, fits: bool, act)` — new parameter; one product caller, `console::run`; three
  test sites.
## Schema / config
none.

## Guard lines
No `gate.py guard` entry in the block.

## Red before green
`.andromeda/cache/chunks/2026-11-29-console-floor-keys-and-a-named-up/evidence/red-before-green.md` — each new case
read red with the product change held back (steps 2, 3, 6, 7–9), the pins of kept behaviour green both ways.

## Gates (trail `.andromeda/runs/2026-11-29T02-37-39Z-implement/gate-2026-11-29-console-floor-keys-and-a-named-up.json`)
`entries 19 · green 14 · red 0 · recorded 1 · timeout 0 · not-run 4` — entry 3 `15 tests run: 15 passed`, entry 4
`1583 tests run: 1583 passed`, entry 12 hostwatch `verdict QUIET - 0 s stalled on IO`, `df -m /tmp` 25723 MB
available; 16–19 `not run — leg operator`.

## Surfaced / stuck
nothing.

## Process hygiene
| process | started by | final state |
|---|---|---|
| this run's `target/debug/viola`, fake agents, stand-in terminals | this run (gate entries, the red controls) | terminated — `gate.py census --args projects/viola/target/debug/viola` lists none |
| `foot` 318131, 529738, 529781 · `viola mcp` 537285 (`~/.viola/bin/0.1.0-…`) · `viola wait viola-builder` 1350104 (`~/.local/viola-product/bin/viola`) | NOT DERIVED — the operator's desktop, the overseer pair and the bridge, none this run's | left running: not this run's — the operator's |

## Decisions & corrections
- Guard refusal: a `cd` into the skill's references dir (it moves the session cwd) — re-issued as Read calls.
- Guard refusal: a bare `grep` with a bounded repetition — the read re-issued without it.
- The operator's word for this window (relayed by the invocation): «every case red before green as the plan says.
  Fire no live arm of any scripts/r*.sh, start no real claude, open no window … Set no scheduled wake or timer of your
  own» — kept: the red controls held the product back by edits read back by grep, no live arm fired, no window, no
  wake.
- CLAUDE.md «no `as` casts»: the run-loop case's fn-pointer size took a field assignment, not a cast.
- The smoke checkpoint's evolve id was composed by a shell variable, against evolve-system.md's «written literally»;
  it landed (tx 5660) with the `date -u` instant.
