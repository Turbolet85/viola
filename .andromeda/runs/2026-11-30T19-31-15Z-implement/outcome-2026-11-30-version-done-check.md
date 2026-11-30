# Outcome — 2026-11-30-version-done-check · implement run 2026-11-30T19-31-15Z-implement

**Outcome: green** — the block's 12 non-operator entries green (11 green, entry 9 recorded) on the final tree; the four
remove-the-guard controls hold; operator entries 13 (pre-push), 14 (census), 15, 16 and 17 fired by this run and green.
Smoke: skipped — no `role = 'smoke'` entry (the plan's reason: the harness layers boot real wrappers over the fake
agent; entries 11 and 12 green). Next → the OPERATOR PASS: entries 18 (hygiene), 19 (the push, the operator's) and
20 (the `ci.py` conclusion), then the wrap.

## Files changed (12)
- `tests/cli_focus.rs` — `Started::end` ends its tree through `support::terminal::end_trees`; the local SIGKILL loop and
  the `gone_within` / `recorded_tree` imports gone (no `libc::SIGKILL` stands)
- `src/run/send/slot.rs` — `begin_switch` reads a switch busy only while `Flight::switching()` holds
- `src/run/switch.rs` — `switch_after_a_started_switch_with_no_late_end_is_not_refused`,
  `switch_before_the_new_childs_start_is_still_refused`, their helper `begins_busy`
- `tests/cli_switch.rs` — `switch_twice_in_a_row_switches_both_times`
- `tests/tui_console.rs` — `console_answer_permission_by_n`, `console_answer_plan_by_y`
- `src/console/mod.rs` — `answer_key_while_an_action_runs_is_busy_and_starts_nothing`
- `src/cmd/up.rs` — `upped` takes `boot: Option<SystemTime>` from its one caller (`boot_time()`);
  `upped_with_no_boot_reading_refuses_boot_time_unread_and_spawns_nothing` with its line capture `lines_of`
- `tests/cli_up.rs` — `up_of_an_instance_whose_terminal_ends_first_reads_not_live`, its `UP_NOT_LIVE_HINT` literal
- `src/run/wait.rs` — `parked_scope` runs the three parked-waiter cases; its own case
  `parked_waiter_scope_ends_when_the_main_side_panics`
- `tests/cli_output_plain.rs` — `run_help_names_the_launch_pair`
- `tests/security_negatives_socket_dir.rs` — `VERBS` 9 with `switch`; its doc line «nine»
- `src/bin/viola-fake-agent/foot.rs` — the stand-in `foot` reads `foot-mode` beside its exe: `end` exits 0 after its
  receipts, starting nothing (scope record, in-intent)

## Symbols / APIs
- `upped(home, scan, args, boot: Option<SystemTime>)` (private to `src/cmd/up.rs`; one caller).
- The fake agent's stand-in `foot`: a `foot-mode` file beside its exe, word `end` (test-only binary).

## Schema / config
- none

## Deviations, with their justifications
1. **`console_answer_plan_by_y` raises its plan by `PreToolUse.plan-1.json`, not `PermissionRequest.plan-1.json`
   (plan step 6), and reads `hookSpecificOutput.permissionDecision` `allow`.** The plan's form read red (entry 6, first
   firing): the adapter writes no body for a plan approve on PermissionRequest by design
   (`crates/viola-agent-claude/src/dialog.rs` `decision_body`, pinned by
   `decision_body_plan_approve_is_pre_tool_use_allow_with_the_input_unchanged`); an approve is answered on the plan's
   PreToolUse hook. The oracle word `allow` stands.
2. **`upped_with_no_boot_reading_refuses_boot_time_unread_and_spawns_nothing` reads exit 1, one `process-exit`
   `detail:"boot-time-unread"` and no `process-start{subject:"terminal"}`, not the `--json` document (plan step 9).**
   The document goes to the process's own stdout through `client::refused_document`, which a unit case cannot read; the
   document's shape for this code is the shared writer's.
3. **Step 10's planted foot mode needed the stand-in's own file**, `src/bin/viola-fake-agent/foot.rs`, outside
   research's lists — scope record: ``- `src/bin/viola-fake-agent/foot.rs` · in-intent · serves step 10 · self``.
4. **A fourth control, `switch-busy-cli` on entry 6**, read step 5's red before step 3 (the plan names that reading,
   no control for it): removed, `switch_twice_in_a_row_switches_both_times` reads exit 13 `turn-running`.
5. **The `wait-end` control read `holds` (case `failed`), not `timeout`**: the helper's case bounds its own receive at
   `PARK_BOUND` on a detached thread, so the removed guard fails the case before any kill.
6. The `switch-busy`, `console-busy` and `wait-end` controls ran under entry 4's own `timeout` key (1800 s); the
   tool reads an entry's key ahead of `--timeout`, so the plan's per-control `--timeout` values did not apply. Each
   ended by its case in under 9 s.

## Guards
- No `gate.py guard` entry in this block.

## Readings
- Controls (`evidence/control-1.txt`): `control: 4 holds · 0 timeout · 0 does not hold · 0 unreproduced · clone removed`.
- Relied rows: entry 7 `2 tests run: 2 passed` (every stamped set `29 pass  0 fail`); entry 8 `RELIED_COUNT` pin 1.
- Pre-push (entry 13): coverage 4691 passed, 0 failed, gate ok — the coverage merge green; the plan's forecast of 0
  corrupt-header reds after Part A measured 0 in this one run.
- Census (entry 14): `runs 40 · passed 40 · profiles 320 · refused 0`.
- v2-28 / v2-31 / v2-30 (entries 15 / 16 / 17): each last line 1; refs written `implemented` (v2-28 with
  `cleared-v2-28.md`).
- Host (entry 9, recorded): QUIET at each firing (`9.log` … `9.3.log`).

## Surfaced / stuck
- none

## Process hygiene
| process | started by | final state |
|---|---|---|
| gate entries' cargo / nextest / harness children (entries 1–14) | this run | terminated (each entry's tree ended with it) |
| `gate.py control` clone builds | this run | terminated; clone removed |
| foot ×3 (overseer1, viola-overseer, andromeda), `viola mcp` (pinned 0.1.0), product `viola wait viola-builder` | NOT DERIVED — not this run's | left running: the overseer's and the host's own — theirs to stop |

Census (`gate.py census --comm viola --comm foot --comm viola-fake-agen --comm cargo-nextest --args projects/viola/target`):
`census: 5 running`, none started by this run.

## Decisions & corrections
- Guard refusal: the bash guard refused a `cd` into the skill's references dir (it moves the session cwd); re-issued
  once with absolute paths.
- Guard refusal: the bash guard refused a `cat` heredoc to a scratch script; re-issued once through the Write tool.
- Directive (the operator's invocation): no real claude, no live script arm, no window, no mutation run, no wake or
  timer, every time from `date -u`, each long run journaled in the run dir before its wait
  (`journal.md`); a gate red with no failed assertion read against hostwatch first — none met.
