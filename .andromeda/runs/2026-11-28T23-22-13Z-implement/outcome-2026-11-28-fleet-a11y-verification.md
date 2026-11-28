# Outcome — 2026-11-28-fleet-a11y-verification (implement run 2026-11-28T23-22-13Z-implement)

**Outcome: Part A green — stopped at the part boundary (plan step 10).** Steps 1-10 done, gate entries 1-11 green
(`entries 26 · green 10 · red 0 · recorded 1 · timeout 0 · not-run 15`), the four controls `offset`, `held`, `gone-v`
and `pair` each `holds`. No Part B step (11-19) was begun, no Part B entry (12-26) fired, no operator pass, no commit,
no push. The chunk is NOT green as a whole: its green, the matrix (no capability claimed — 0 coverage rows for the
marker) and the chunk report are owed to the Part B window, which enters at step 11 and writes the report
(`doc:2026-11-28-fleet-a11y-verification/report`) over both parts. This run wrote no report.

## Where it stands
- Branch `build/viola-0.2.0`, HEAD `2f4a28d3`, the tree uncommitted.
- Evidence: `.andromeda/cache/chunks/2026-11-28-fleet-a11y-verification/evidence/part-a-block.md` (the block's
  firings, the one red and its fix, the host read and `df -m /tmp`) and `…/evidence/control-1.txt` (the controls).
- Controls file: `.andromeda/runs/2026-11-28T23-22-13Z-implement/control-1.toml`.
- Trail: `.andromeda/runs/2026-11-28T23-22-13Z-implement/gate-2026-11-28-fleet-a11y-verification.json`.
- Scope record: `doc:2026-11-28-fleet-a11y-verification/scope-record` rev 1; `gate.py scope`: `scope: clean —
  changed 11 · listed 10 · recorded 1 (companion 0 · mechanical 0 · in-intent 1 · widening 0)`.
- Next: `/andromeda-implement` in a fresh window for Part B (step 11 on), then the operator pass (entries 23-26),
  then the wrap.

## Files changed (11, none new)
- `crates/viola-state/src/board.rs` — D3: `LogPass` (counts, newest `ts`, `ended`, end offset, torn tail, bytes read,
  inode) and `log_pass(dir, from, kept)`; `InstanceRead::read_on` (same inode and grown → from the kept end, else
  `read_one`; a replayed snapshot always whole) and `log_bytes_read`. D2: `GoneInstance` and `gone_instances`, the
  one gone reader. Three unit cases.
- `crates/viola-state/src/events.rs` — `LoggedLines::position` and `torn_tail` (scope record: in-intent, step 1).
- `src/cmd/up.rs` — `select` reads each instance through `read_one` and its gone readings from `gone_instances`;
  `liveness_of` and `recorded_parent` removed, `recorded_cwd` takes the gone instance's recorded cwd.
- `src/console/fleet.rs` — `Fleet { board, gone }`; `Kept::read_again` (`read_on` when the snapshot stamp stands and
  the log grew in place); the gone list from the one reader; the boot read once. Two unit cases.
- `src/console/mod.rs` — the board read on a thread of its own (`spawn_board`, a rendezvous channel; the first read
  waited for, then one finished read taken per poll, never waited for); gone rows selectable, every verb but `v`
  `unbound` on one; `a` on a question starts `Action::pause_then_focus`, its lines shown once its channel ends and the
  wheel line after them when the pause exited 0; `Running` holds a pair's state. Unit cases: the five plan cases and
  the existing cases moved onto `Fleet` and gated on the board read's call count (see Deviations).
- `src/console/action.rs` — `Action::then_focus`, `Action::pause_then_focus`, `spawn_with` (the pair's order and its
  exit-0 test, the runner injected); `Runner::spawn` through it.
- `src/console/view.rs` — unit case `selection_moves_over_gone_rows`; `FleetLine.gone` in the helpers.
- `src/human/console.rs` — `console_wheel_line` (`<name>  wheel is yours - r returns it`) replaces
  `console_question_line`; its pin.
- `src/human/fleet.rs` — `fleet_lines(board, gone, now)`: gone rows after the wrapped rows (after the empty-board line
  when none), before the unwrapped separator, sorted by name, cells `gone` · `n/a` ×3 · CLI or `n/a` · LAST or
  `unknown`, in the NAME and CLI column widths; `FleetLine.gone`. Unit case.
- `src/human.rs` — the re-export renamed.
- `tests/tui_console.rs` — `console_answer_question_pauses_then_focuses` (renamed), `console_revive_reaches_an_ended_instance`,
  and `console_draws_a_booted_wrapper_and_its_end` re-pointed (see Deviations).

## Symbols / APIs
- New pub in `viola-state`: `board::GoneInstance`, `board::gone_instances`, `board::InstanceRead::{read_on,
  log_bytes_read}`, `events::LoggedLines::{position, torn_tail}`.
- Crate-private: `console::fleet::Fleet`, `console::BoardRead`, `console::action::{spawn_with,
  Action::pause_then_focus, Action.then_focus}`, `human::console_wheel_line`, `human::GONE`; removed
  `human::console_question_line`.
- `Board`, the `list` document, `list --json` and the MCP list item untouched (entries 7-8 green).

## Schema / config
- none (no event kind, log field, schema or config key moved).

## Deviations, with their justifications
1. **Step 9's `focus` 0 oracle.** Over the fakes a wrapper booted outside a stand-in terminal has no window by
   ancestry, so `viola focus` exits 1 (`window-not-found`) at a shell as at the console. The PTY case asserts `pause`
   0 and `focus` equal to a shell `viola focus builder` under the same `PATH`; the pause-0 → focus → wheel-line path is
   witnessed by the unit case `console_run_answer_on_a_question_pauses_then_focuses` (exit 0 for both).
2. **Step 9's ended-instance case sets the heartbeat before this boot.** `viola up`'s own rule takes a named
   instance only when its heartbeat predates the boot; a session ended this boot reads `not-taken`. The case sets the
   mtime as `console_revive_asks_then_runs_up_on_yes` does. A finding for the wrap and his re-reading of D2: on his
   host, `v` on a gone row ended this boot runs `viola up <name>`, which refuses it `not-taken` — D2's rows alone do
   not make it revivable. Not mended here (up's rule is not in this chunk's D2).
3. **Step 3 needed no edit of `src/cmd/console.rs`.** The board closure moved onto its thread inside `console::run`
   (`B: Send + 'static`), so the start's closure stands as written.
4. **Step 2's offset lives in the kept `InstanceRead`** (its `LogPass.end`), which `Kept` holds beside its stamps.
5. **Step 4's `GoneInstance` carries two fields beyond the plan's list, `parent` and `cwd`**, so `up` keeps one
   snapshot read per instance (`read_one`), no second `state-recovered` line for a replayed one.
6. **D1 with a child running:** `a` on a question reads `busy` (as a permission's and a plan's do), where the old code
   read `question` and drew nothing.
7. **Existing console unit cases re-shaped for the threaded read:** `console_run_redraws_when_the_view_changes`,
   `console_run_on_a_refused_board_restores_then_ends` and `console_run_logs_a_frame_only_when_its_fields_change`
   gate their last key on the board read's call count (`counted` / `Gated`); the last of them fixes the clock and
   moves LAST by the board's own `last_activity`; `console_run_reads_the_board_again_only_after_its_interval` counts
   through an atomic. No assertion was weakened (frame counts and lines as before). Repeated 8× green before the block.
8. **`console_draws_a_booted_wrapper_and_its_end` re-pointed** — the block's one red (entry 6, firing 1; first line
   `timed out waiting for a frame drawing none again`): it pinned the pre-D2 rule that a stopped wrapper leaves no
   row. Under D2 (his own answer) the ended instance stays a gone row, so the case removes the instance folder after
   the stop before waiting for the frame of none.
9. **Gone rows with no wrapped row** follow the empty-board line (the line kept unchanged).

Scope record line: ``- `crates/viola-state/src/events.rs` · in-intent · serves step 1 · self``.

## Guard entries
- none (the block holds no `gate.py guard` entry).

## Surfaced / stuck
- nothing surfaced, nothing stuck. Finding for the wrap: Deviation 2 (a gone row ended this boot reads `not-taken`).

## Process hygiene
| process | started by | final state |
|---|---|---|
| this run's gate entries, the control clone's firings | this run | terminated — the control summary reads `clone removed`; `census` (`--comm viola viola-fake-agent viola-harness foot claude --args projects/viola/target`) lists no process of this repository's `target/` |
| `foot` ×3, `claude` ×2 (the overseer sessions), `viola mcp` (`~/.viola/bin/…`), `viola wait viola-builder` (`~/.local/viola-product/bin/viola`) | NOT DERIVED — not this run's (the host's own sessions and the installed product) | left running: not this run's — the operator's |

## Decisions & corrections
- The directive's word for this window (the operator's invocation): Part A only, steps 1-10, entries 1-11 and the four
  controls; no Part B step, no operator pass, no commit beyond what the skill orders, no push; no scheduled wake; a red
  with no failed assertion read against hostwatch and `df -m /tmp` first. Held: the one red had a failed assertion;
  hostwatch read QUIET and `/tmp` 26 331 MB free regardless.
- Guard refusals: bash-guard refused a `cd` into the skill's references and a heredoc to a file; each re-issued once
  (an absolute path; a Write-tool script).
