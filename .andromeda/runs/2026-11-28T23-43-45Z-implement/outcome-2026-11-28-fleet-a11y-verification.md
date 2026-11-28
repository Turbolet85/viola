# Outcome — 2026-11-28-fleet-a11y-verification (implement run 2026-11-28T23-43-45Z-implement, Part B)

**Outcome: green.** Part B entered at step 11 over the tree Part A left (Part A's outcome:
`.andromeda/runs/2026-11-28T23-22-13Z-implement/outcome-2026-11-28-fleet-a11y-verification.md`, read first; Part A not
re-built). Steps 11-19 done. Entries 1-2 (format and lint over Part B's code) and 12-22 green on the first firing:
`entries 26 · green 12 · red 0 · recorded 1 · timeout 0 · not-run 13`. The five controls `gutter`, `sgr`, `still`,
`confirm-int`, `revive-byte` each `holds` (`control: 5 holds · 0 timeout · 0 does not hold · 0 unreproduced · clone
removed`). The two hand controls of R4b read as predicted: (a) `resumed=2/3`, (b) `gone=1`. No capability is claimed
(the plan's Goal; 0 coverage rows for the marker). Next → the OPERATOR PASS (entries 23 pre-push, 24 hygiene, 25 push,
26 the `ci.py conclusion` read), then `/andromeda-wrap-session`.

## Where it stands
- Branch `build/viola-0.2.0`, HEAD `2f4a28d3`, the tree uncommitted (Parts A and B).
- Evidence: `.andromeda/cache/chunks/2026-11-28-fleet-a11y-verification/evidence/part-b-block.md` (the block, the host
  read, `df -m /tmp`, the R4b must-pass and both hand controls) and `…/evidence/control-2.txt` (the five controls);
  Part A's `part-a-block.md` and `control-1.txt` stand.
- Controls file: `.andromeda/runs/2026-11-28T23-43-45Z-implement/control-1.toml`.
- Trail: `.andromeda/runs/2026-11-28T23-43-45Z-implement/gate-2026-11-28-fleet-a11y-verification.json`.
- Scope record: `doc:2026-11-28-fleet-a11y-verification/scope-record` rev 2; `gate.py scope`: `scope: clean — changed
  14 · listed 12 · recorded 2 (companion 0 · mechanical 0 · in-intent 2 · widening 0) · absorbed 0 · excluded 233`.

## Files changed by Part B (6; Part A's 11 stand as its outcome lists them)
- `src/console/view.rs` — unit case `view_selected_row_past_the_columns_keeps_its_gutter` (step 11).
- `src/console/mod.rs` — unit cases `console_run_frame_holds_no_sgr` (step 12) and
  `console_run_running_line_stands_across_board_reads` (step 13); test helpers `sgr_sequences`, `Seen` (a terminal
  double that wakes a waiting reader) and `Steps` (keys each given once a needle stands a count of times in the
  terminal, within `GATE`). Test code only.
- `tests/tui_console.rs` — `console_ctrl_c_ends_a_prompt_left_open_below_the_floor` (step 14) and
  `console_ctrl_c_ends_with_a_result_shown` (step 15).
- `tests/tui_passthrough.rs` — `tui_revive_start_adds_no_viola_bytes` (step 16); the `Wrapper` import.
- `tests/support/home.rs` — `Wrapper::stop_drained` (out of research's lists; scope record in-intent, step 16).
- `scripts/r4-up.sh` — R4b-1 and R4b-2 in the shared `read_after` (steps 17-18); `btime` read once at the top;
  the verdict line's ` resumed=<r>/<n>`; green also needs `gone=0` and `r == n`; the header's grammar and the live
  arm's read list.

## Symbols / APIs
- Part B: test-only `tests/support/home.rs` `Wrapper::stop_drained(self) -> (Stopped, Vec<u8>)`; no product symbol.
  Part A's list stands (its outcome file).
- `scripts/r4-up.sh`: the after verdict line gains ` resumed=<r>/<n>`; `read_after` runs one `viola --home <home> up
  --dry-run --json` (no claude on PATH, the scratch HOME).

## Schema / config
- none.

## Deviations, with their justifications
Part A's nine stand as its outcome states them (1. step 9's focus oracle; 2. the ended-instance case sets the
heartbeat before this boot — the operator fork, below; 3. no edit of `src/cmd/console.rs`; 4. the offset in the kept
`InstanceRead`; 5. `GoneInstance` carries `parent` and `cwd`; 6. `a` on a question with a child running reads `busy`;
7. existing console unit cases re-shaped for the threaded read; 8. `console_draws_a_booted_wrapper_and_its_end`
re-pointed; 9. gone rows with no wrapped row follow the empty-board line). Part B's:
10. **Step 18's set: every outcome word of an instance `up`'s rule takes, not `would-open` alone.** `viola up
    --dry-run` reports a taken gone instance whose recorded cwd is gone as `cwd-missing` (`src/cmd/up.rs` `plan`), so
    counting `would-open` alone reads hand control (b) `gone=0`. The step's own definition («the one reader's gone
    instances that up's rule owes back») and the predicted `gone=1` need the whole taken set: `would-open`,
    `no-session`, `cwd-missing`, `session-live`. Still the one reader, through `up --dry-run --json`; no bash mirror.
11. **Step 16 drains through a new support helper.** `Wrapper::revive` is the shared tied runner, but its `stop`
    drops the terminal unread; `Wrapper::stop_drained` stops it the same way and returns the drained bytes
    (scope record `tests/support/home.rs` · in-intent · serves step 16 · self).
12. **Step 12 gates each key on the screen.** A lone ESC in its own read decodes with the next key as one Alt
    sequence (testing.md 2026-11-28), so the case's reader gives each key once the previous mode's screen stands
    (`Steps`), bounded by `GATE`, with no sleep.
13. **Step 13 counts board reads.** The case gates `p` and `x` on the board read's call count (2 and 6) so the
    running line stands across several reads; the frame count is exactly 2.
14. **Entries 1-2 fired in Part B too** (beyond the directive's 12-22): the format and lint gates over Part B's code.

Scope record lines: ``- `crates/viola-state/src/events.rs` · in-intent · serves step 1 · self`` (Part A) ·
``- `tests/support/home.rs` · in-intent · serves step 16 · self`` (Part B).

## The operator fork — a gone row ended this boot (named, nothing built)
On his host `v` on a gone row whose session ended this boot runs `viola up <name>`, and `up` refuses it `not-taken`
(its rule takes a named instance only when its heartbeat predates the boot). D2's rows alone do not make such a row
revivable. Part A's case sets the heartbeat before the boot to reach the revive. Built for it: nothing, by the
directive. It is his fork.

## Guard entries
- none (the block holds no `gate.py guard` entry).

## Surfaced / stuck
- nothing surfaced, nothing stuck.

## Process hygiene
| process | started by | final state |
|---|---|---|
| this run's gate entries, the control clone's firings, the R4b rehearsals and hand controls | this run | terminated — the control summary reads `clone removed`; `census` (`--comm viola viola-fake-agent viola-harness foot claude hyprctl --args projects/viola/target`) lists no process of this repository's `target/` |
| `foot` ×3, `claude` ×2 (the overseer sessions), `viola mcp` (`~/.viola/bin/…`), `viola wait viola-builder` (`~/.local/viola-product/bin/viola`) | NOT DERIVED — not this run's (the host's own sessions and the installed product) | left running: not this run's — the operator's |

## Decisions & corrections
- The directive (the operator's invocation): Part B from step 11 over Part A's tree, its outcome read first; steps
  11-19, entries 12-22, the five controls and R4b's two hand controls; the report over both parts with every Part A
  deviation; the operator pass with the `ci.py conclusion` read; nothing built for a gone row ended this boot (the
  operator fork, named); no scheduled wake or timer; a red with no failed assertion read against hostwatch and `df -m
  /tmp` first. Held: no red met; hostwatch QUIET (5 s stalled), `/tmp` 25 725 MB free.
- Guard refusal: bash-guard refused a `cd` into the skill's references; re-issued once with absolute paths.
- Tool usage: `gate.py census` takes `--comm` once per name; a space-separated list is a usage error (exit 2), re-issued once.
