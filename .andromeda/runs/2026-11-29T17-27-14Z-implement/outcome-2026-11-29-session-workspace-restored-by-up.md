# Outcome — 2026-11-29-session-workspace-restored-by-up

**Run:** 2026-11-29T17-27-14Z-implement · written 2026-11-29T17:51:35Z

**Outcome: green + smoke.** Next → the OPERATOR PASS (entries `bash scripts/agent-run.sh pre-push`, the seeded
`gate.py hygiene`, the push, the `ci.py conclusion` read), then `/andromeda-wrap-session`.

## Files changed
- Listed (research): `src/run/window.rs`, `src/cmd/run.rs`, `src/cmd/run/test_cases.rs`, `tests/cli_up.rs`,
  `tests/support/home.rs`, `crates/viola-e2e/src/harness/boot.rs`, `crates/viola-e2e/src/rig/isolate.rs`,
  `crates/viola-e2e/src/rig/mod.rs`, `tests/contract_hyprland_seam.rs`, `scripts/r4-up.sh`. The listed
  `crates/viola-e2e/tests/rig_rehearsal.rs` is unchanged: its one `PATH` read is the contained arm's sandbox probe
  (bwrap lookup), which starts no viola; the census names it with that reason.
- Recorded (scope record rev 4; `gate.py scope`: `clean — changed 19 · listed 10 · recorded 9 (companion 6 ·
  mechanical 0 · in-intent 3 · widening 0)`): companion `src/cmd/revive.rs`, `src/cmd/adopt.rs`, `tests/cli_revive.rs`,
  `tests/run_cli.rs`, `tests/cli_focus.rs`, `tests/contract_diag_schema.rs`; in-intent `tests/support/fake.rs`,
  `tests/support/tied.rs`, `tests/support/outer_pty.rs`.

## Deviations, with their justifications
1. `start_record` returns `(Option<Window>, bool)` — the record and whether its `window` line is written — in place
   of the plan's `Option<Window>`. Plan step 4 said the line «follows from `start_state`'s existing `Some` arm alone»,
   but T2's carried record is also a `Some`, so the `Some` arm alone would write a line for it, against T1.
   `Recorded` gained `window_line`; the `keep` and `no-line` controls both edit `start_record` and both hold.
2. `Launch` gained `window_read: fn(&Path, &StripPlan, &str) -> Option<Window>`, set to
   `run::window::start_window` at every product start (`run.rs`, and as companions `revive.rs` and `adopt.rs`, which
   build a `Launch`). The one in-process start, the span-order unit case `start_opens_the_scenario_one_spans_under_run_start`,
   passes a read that finds nothing: it runs under the runner's own `PATH`, which on this host holds
   `/usr/bin/hyprctl`, and the directive forbids any test querying the real compositor. No env var, flag or feature
   seam (the plan's rejected approach) — a struct field set in code.
3. Part C reaches wider than the five `var_os("PATH")` sites: every root-test start through `Wrapper::spawn_with`
   and the `cli` helpers set no `PATH` and inherited the runner's. The shared stand-in dir
   (`tests/support/fake.rs` `compositor_dir`: the fake agent hard-linked as `hyprctl` under `CARGO_TARGET_TMPDIR`,
   mode `absent`, the recorded set, built aside and renamed into place) is put first by `tied::viola()` and by
   `OuterPty` whenever the caller sets no `PATH`; `claude_dir` plants the same stand-in (mode written only when it
   plants fresh, so `cli_revive`'s `terminal` plant keeps its mode).
4. The plan's step 7 asks implement to record its sweeps under research's `## Sweeps`; research is immutable here,
   so the sweeps are recorded in this outcome and the report instead (below).
5. `scripts/r4-up.sh` also plants a workspace-2 move fixture in the rehearsal's stand-in set: the fake's `terminal`
   mode lists every window on workspace 2, so the hand-started root records 2 at its start and `up` moves it there;
   with fixtures for 7 and 8 only the move read `unreachable` (`8.2.log`, still `placed=2/3`).
6. `crates/viola-e2e/src/harness/boot.rs`'s stand-in copies the recorded set best-effort: `harness_lifecycle`'s
   `verify_window_boot_with_an_unknown_cli_version_is_verify_failed` boots over a scratch workspace root holding no
   `fixtures/hyprland/`, and a required copy read `build-failed`.
7. Test pins of the old start moved as companions: `revive_without_origin_runs_no_window_step` became
   `revive_without_origin_reads_its_window_and_moves_nothing` (a revive without `--origin` now records its window,
   plan step 2; its origin word follows the runner's own inherited `VIOLA_NAME`, so it asserts one of the two closed
   words); `cli_focus`'s hand-started case starts under `absent` mode so focus still proves the ancestry path;
   `run_cli`'s seven run-log pins and `contract_diag_schema`'s count (`7 + 5 + 8` → `9 + 7 + 10`) take the stand-in's
   `hyprctl-probe` pair (plan step 9's predicted move).

## Sweeps (plan step 7, the counted form)
- `var_os("PATH")` over `tests/`, `crates/*/tests/`, `crates/viola-e2e/src/` (`grep -rn`): 5 hits · 3 planted
  (`tests/support/home.rs` `path_with` via `claude_dir`; `crates/viola-e2e/src/harness/boot.rs` `session_path`;
  `crates/viola-e2e/src/rig/isolate.rs` `child_env`, its rehearsal arm by `rehearsed_env` in `rig/mod.rs`) · 2 no
  change (`rig/mod.rs` `start` and `rig_rehearsal.rs`'s contained case: the sandbox probe's bwrap lookup).
- Untied viola spawns (`Command::new(VIOLA)` · `Command::new(support::home::VIOLA)` ·
  `Command::new(env!("CARGO_BIN_EXE_viola"))` · `CommandBuilder::new` over `tests` and `crates/viola-e2e`): 2 hits ·
  0 changed · 2 planted text in census cases (`tests/cross_killed_test.rs:71-72`, `tests/contract_verify_home.rs:172`).
  Every root-test start goes through `tied::viola()` or `OuterPty`, both now stand-in-first; the harness, rig and MCP
  test spawns set their own `PATH` (session bin first, now holding the stand-in).
- `hyprctl-probe` pins (plan step 9): read by the whole integration and e2e layers; moved: `tests/run_cli.rs` (7
  cases), `tests/contract_diag_schema.rs` (1).

## Surfaced / stuck
none.

## Process hygiene
| process | started by | final state |
|---|---|---|
| harness session `default` (2 wrappers, 2 fake agents, supervisor) | this run (P3 smoke) | terminated — `cleanup` read `processes_gone:true, endpoint_gone:true, killed:[]` |
| test wrappers, fake agents, stand-in foots of the gate entries | the gate entries | terminated — no `survivors` on any entry line |
| control clone `~/.cache/andromeda-control/8587390d` | the control call | removed (`clone removed`) |
| `gate.py census` (comm viola · viola-fake-agent · foot · hyprctl · viola-harness · args `projects/viola/target`) | — | 5 running, none this run's: two overseer `foot` terminals and a bare `foot` (the host's), the host plugin's pinned `viola mcp`, the product's `viola wait` (the overseer's) |

## Decisions & corrections
- The bash guard refused a `cat` heredoc appended to `tests/contract_hyprland_seam.rs` (its cat/tee-to-file arm);
  re-issued once through the Edit tool anchored on the file's last lines.
- Sweep hazard: a sweep keyed on `var_os("PATH")` misses every spawn that sets no `PATH` at all and inherits the
  runner's; the inheritance lives in the spawn helpers (`tied::viola()`, `OuterPty`), not at a PATH read.
- Sweep hazard: an in-process product start in a unit test (`start(...)` in `src/cmd/run/test_cases.rs`) inherits the
  test runner's `PATH`, so any new subprocess a start spawns reaches the host's tools from the unit tier too.
- The R4b rehearsal's stand-in set carries a move fixture per workspace it can be asked to move to; the fake's
  `terminal` mode lists every window on workspace 2, so a start-read record is 2.
