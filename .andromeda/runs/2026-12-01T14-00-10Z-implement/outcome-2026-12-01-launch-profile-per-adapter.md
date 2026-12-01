# Outcome — 2026-12-01-launch-profile-per-adapter (implement run 2026-12-01T14-00-10Z-implement)

**Outcome: green + smoke.** Next → the operator pass (entries `bash scripts/agent-run.sh pre-push`, `gate.py hygiene`,
the push, `ci.py conclusion`), then `/andromeda-wrap-session`.

## Files changed
- Listed (15): `crates/viola-core/src/lib.rs`, `crates/viola-agent/src/lib.rs`, `crates/viola-agent-claude/src/adapter.rs`,
  `src/agent.rs`, `src/run/launch.rs`, `src/run/mod.rs`, `src/cmd/run.rs`, `src/run/switch.rs`, `src/cmd/revive.rs`,
  `src/cmd/adopt.rs`, `crates/viola-state/src/board.rs`, `schemas/config.v1.json`, `tests/cli_controls_not_disableable.rs`,
  `tests/path1_run_start.rs`, `tests/cli_open.rs`. Research also listed `crates/viola-agent-claude/src/lib.rs`: untouched
  (plan step 4 keeps its constants and free `launch_args` as they are).
- Recorded (3, `doc:2026-12-01-launch-profile-per-adapter/scope-record` rev 2): see Deviations.

## Deviations (with justification)
1. **`floor-keep` control aimed at the keep-list narrowing in `floor`, not the `matches!` statement.** The keep rule is one
   `matches!` statement in `child_strip` as planned, but the named case calls `floor(…, false)` directly (no kind but
   `claude` exists, so no case can reach `keeps == false` through a kind) and removing the `let` would not compile. The
   one-line guard the case does reach is `kept = if keeps { kept } else { &[] };` in `floor`; removing it makes the floor
   always honour the keep list, the plan's stated meaning. Control reads `holds`.
2. **`child_launch` takes `pair: Option<(&LaunchFlags, &Pair)>`** in place of a separate `flags` argument beside `pair`:
   an eighth parameter trips clippy `too_many_arguments` under `-D warnings`; the flags and the pair travel together,
   `None` hands no pair (plan step 7's behaviour).
3. **The switch takes the recorded kind's adapter for its plugin words and resume words as well as the pair**; a
   recorded agent word outside the closed set keeps the default adapter (as the start that recorded it ran); a kind
   declaring none answers `-32603` before the flight guard is taken (unreachable while the set holds `claude` alone).
4. **`read_default_pair_cases` oracles are the literals `opus` / `medium`** in place of `adapter().default_pair()`
   (the method is gone; test-plan decision/literal-test-oracles).
5. **Red by the plan's own wording — entry `git diff --name-only --diff-filter=M 73919844… | paste -sd,`** reads
   `…tests/cli_open.rs,tests/contract_bounded_readers.rs,tests/path1_run_start.rs` against its expected last line,
   which omits `tests/contract_bounded_readers.rs`. That file's census needle spells `parse_default(&bytes)` verbatim;
   the companion edit (scope-record line 3) re-points it to `parse_default(&bytes, agent, flags)`. Not a fix target.

Scope record (gate.py scope: `scope: clean — changed 18 · listed 15 · recorded 3 (companion 3 · mechanical 0 · in-intent 0 · widening 0) · absorbed 0 · excluded 234`):
- `src/cmd/run/test_cases.rs` · companion · serves `src/run/launch.rs` · self
- `src/cmd/run/test_cases_start.rs` · companion · serves `src/run/launch.rs` · self
- `tests/contract_bounded_readers.rs` · companion · serves `src/run/launch.rs` · self

## Gates (final firing, `gate.py run` whole block, then operator smoke entries)
- `cargo fmt --all --check` green · `cargo clippy … -D warnings` green · sync crates `cargo check` green
- `cargo nextest run -p viola-core` green · `-p viola-state` green · `-p viola-agent` green · `-p viola-agent-claude` green
- root `--bins` units green · the eleven-binary e2e filter green · the five census suites green (first firing red on
  `boundaries_each_name_a_bounded_read_that_stands`, the census needle; fixed by the companion edit)
- preservation guard `--diff-filter=M`: red by the plan's own wording (Deviation 5) · ADRC companion guard green (no output)
- `cargo deny check` green · sole-root tokio ban on viola-agent green · `deny-probes.sh` green · hostwatch read recorded (exit 0)
- `agent-run.sh run --unit` green · `--integration` green · `--e2e` green (first firing red, same census case; green after)
- Boot smoke (operator entries): `cleanup && boot --session profile-smoke` green (boot ok) · `status` green (`state":"ready"`) · `cleanup` green
- Controls (`.andromeda/runs/2026-12-01T14-00-10Z-implement/control-1.toml`): `control: 5 holds · 0 timeout · 0 does not hold · 0 unreproduced · clone removed`
- No deferral. Red re-fired after an edit only (no identical-tree re-run).

Matrix: v3-06 planned → implemented, ref the two core cases + the two arrival witnesses.

## Process hygiene
| process | started by | final state |
|---|---|---|
| harness session `profile-smoke` (wrapper 3883146, fake agent 3883157) | the operator entries 20-22 fired by this run | terminated (cleanup entry green) |
| controls clone builds | this run's `gate.py control` | terminated (`clone removed`) |
| foot / claude overseer sessions 6625 6646 6658 6692, foot 152981, `~/.viola/bin/…/viola mcp` 3532158, product `viola wait` 3823222 | not this run (host sessions) | left running: the operator's |

## Decisions & corrections
- Guard refusal: bash-guard refused a `cd` into the skill's references dir (moves the session cwd); re-issued with an absolute path.
- Sweep hazard (recurrence of testing.md 2026-11-22 «census needles spell a product call's arguments verbatim»): `tests/contract_bounded_readers.rs` pinned `parse_default(&bytes)`; only the census run found it.
- Control authoring: `model-len`'s `old` matched `is_code_word`'s identical two lines too (refused, `stands 2 times`); anchored on the class line.
