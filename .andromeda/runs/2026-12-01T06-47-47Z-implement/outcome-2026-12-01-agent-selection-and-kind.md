# Outcome — 2026-12-01-agent-selection-and-kind · implement run 2026-12-01T06-47-47Z-implement

**Outcome: green** (on the chunk's own gates; one red by the plan's own wording, below) · smoke ✓ · controls 6 hold.
Next → the OPERATOR PASS, in this same window: entries 27 (pre-push), 28 (hygiene), 29 (push, the operator's —
history-moving, fired without `--run-dir`), 30 (ci.py conclusion); entries 24–26 (the boot smoke) were fired by P3.

## Files changed
Modified (22): crates/viola-agent/src/lib.rs · crates/viola-core/src/lib.rs · crates/viola-state/src/board.rs ·
crates/viola-state/src/replay.rs · crates/viola-state/src/snapshot.rs · crates/viola-state/tests/state_replay.rs ·
src/agent.rs · src/cmd/adopt.rs · src/cmd/hook.rs · src/cmd/open.rs · src/cmd/revive.rs · src/cmd/run.rs ·
src/cmd/run/test_cases.rs · src/cmd/run/test_cases_start.rs · src/run/launch.rs · src/run/mod.rs · src/run/switch.rs ·
tests/chaos_snapshot_replay.rs · tests/cli_instance_state.rs · tests/cli_revive.rs · tests/contract_agent_seam.rs ·
tests/path1_run_start.rs. New (2): tests/cli_agent_kind.rs · tests/hook_agent_kind.rs.

## Deviations, with their justifications
1. **E12, a twelfth expectation** — `tests/cli_instance_state.rs:66` old `json!({"model": model, "effort": effort}),`
   new `json!({"model": model, "effort": effort, "agent": "claude"}),`. The integration layer read
   `path1_start_writes_state_before_the_spawn` red (723/724) after the first block; the plan's own derivation grep hits
   that line, its list of eleven omits it. Stopped for the word (plan step 10); the word (delegate viola-overseer,
   technical, 2026-12-01T06:58:52Z, inputs#I4): «edit it as E12 … Record old beside new; add nothing else to that
   file». Scope record: `- \`tests/cli_instance_state.rs\` · companion · serves step 10 · word: "…" — delegate
   viola-overseer, 2026-12-01 (inputs#I4)`. The word's sweep: 55 effort-key lines over every tracked test source, each
   read — pinned launch-data literals still missed: 0.
2. **Entry 13 red by the plan's own wording** — `git diff --name-only --diff-filter=M 1d552287 -- tests fuzz …`
   expects the five named files; it reads six, the sixth `tests/cli_instance_state.rs` (E12, the word above, inputs#I4).
   Not a fix's target (fix-loop-protocol, *A red by the plan's own wording*); for the wrap's P7.1.
3. **The kind recorded in `start_state`** — `Recorded` (src/cmd/run.rs) gains the kind and `start_state` writes it
   onto the launch before the first snapshot and the `launch` line (step 4 names run.rs:802/815): so the unit oracles
   E1/E2 read `"claude"` while their input `Pair` literals stay `agent: None` (step 2's input rule).
4. **The switch's kind set at the switch site, not in `pair_of`** — `pair_of` keeps `agent: None` and a separate
   statement `pair.agent = kind_of(recorded.as_ref())` follows it (step 6; the control's one-assignment shape), so
   `switch_pair_cases` stays as it is.
5. **hook threads the adapter** — `handle`, `handle_dialog` and `body_of` take `&dyn Agent` (the kind's adapter from
   `adapter_of(args.agent)`); five unit call sites in `src/cmd/hook.rs` pass `adapter()` (construction, step 7).
6. **A third case in `tests/cli_agent_kind.rs`, `adopt_records_claude_as_its_kind`** — v3-04's acceptance names
   `viola adopt`'s start, and none of its named witnesses reads adopt; the witness was extended (testing.md
   2026-10-06), in the listed new file, through the shared helpers.
7. **`open_argv_is_the_closed_argv_one_element_each`** gains `agent: None` in its two `Opened` literals —
   construction only; its oracles are unchanged.

## Gates (final firing, the whole block, third)
entries 30 · green 21 · red 1 (13, the plan's wording) · recorded 1 (20, the host read) · timeout 0 · not-run 7
(24–30, operator legs). Earlier firings: first — red 22 (`path1_start_writes_state_before_the_spawn`, E12's line);
`--only 13,22` — 22 green, 13 red (plan wording). The OF-4 case `hook_stop_failure_names_the_cause_of_each_cli_error_word`
read green in every integration firing. Controls (control-1.toml): 6 holds · 0 timeout · 0 does not hold ·
0 unreproduced · clone removed. Smoke (operator 24–26): boot ok, status `ready` (`unknown_fields` 0), cleanup
`processes_gone` · `endpoint_gone` · `home_removed`. No `gate.py guard` entry in the block.

## Symbols / APIs · Schema / config
- `viola_agent::AgentKind` (`Claude`; `as_str`, `from_word`, `of_recorded`) · `src/agent.rs` `adapter_of`, `parse_agent`
  · `--agent <AGENT>` on `run` (default `claude`), `open` (optional, passed on only when given), `hook` (default `claude`).
- `viola_state::snapshot::Launch` gains optional `agent` (`skip_serializing_if = None`, no `v` move); the `launch` line's
  data `{model, effort, agent}`; `EventKind::Launch` data keys `["model","effort","agent"]`.

## Process hygiene
| process | started by | final state |
|---|---|---|
| kind-smoke supervisor + `builder` wrapper + fake agent (wrapper pid 1393746, child 1393757) | operator entry 24, fired by this run | terminated — entry 26's cleanup read `processes_gone:true`, `endpoint_gone:true`, `home_removed:true` |
| the integration/e2e layers' wrappers and fake agents | the gate entries of this run | terminated — `gate.py census --args projects/viola/target/debug/viola` lists none |
| the control clone `~/.cache/andromeda-control/ea264fc2` | `gate.py control` | removed (`clone removed`) |
| `foot`/`claude` overseer sessions (6625, 6646, 6658, 6692), `viola mcp` (11460, pinned copy), product `viola wait` (1332700), `foot` (152981) | NOT DERIVED — not this run's (the host's own sessions) | left running — not this run's to stop |

## Decisions & corrections
- The delegate viola-overseer's word (technical, inputs#I4): E12 edited as the K1 class; entry 13's red named the
  plan's wording with its sixth file; a re-sweep of pinned launch-data literals asked for and counted (0).
- Sweep hazard: the plan derived E1–E11 with `command grep -rn -e '"effort": *[a-z"]' -e 'launch, Some'` and listed
  «every hit read», yet `tests/cli_instance_state.rs:66` is a hit of that very pattern and was not listed — a count
  from a pattern is re-read against the pattern's own output before it is fixed in a list.
- Guard refusals: the Bash guard refused a `cd` into the skill's references dir (re-issued with absolute paths) and a
  pipe of `rec.py runs --show` into `sed` (re-issued bare; output read from the saved file).
