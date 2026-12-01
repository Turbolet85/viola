# P5 review card 1 — revision 1 of «Hook delivery waits for the append» (`2026-12-01-hook-delivery-waits-for-the-append`)

**For:** the driving overseer (delegate viola-overseer). **Word asked:** `Apply? (yes / review / cancel)`.

The plan's render: `.andromeda/cache/docs/2026-12-01-hook-delivery-waits-for-the-append/plan.md` (rev 7). Open it in an
editor. No plan stands in the chunk's folder, and writing in that file changes no record until a `put`.
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-hook-delivery-waits-for-the-append`
is a diff of the chunk's records.

## Why a revision
The implement run `.andromeda/runs/2026-12-01T09-41-52Z-implement/` stopped `stuck`: `hook_agent_kind`'s
outside-word case read red 1044 vs 512 in entries 6 and 16, outside the two named cases. Your relay (`inputs#I5`) said:
measure first, then revise.

## 1 · The measurement (relay item 1) — it CONFIRMS the reading
Fired once with its home kept, 09:50:21Z (`.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/measure-hook-agent-kind.md`):

| end offset | time | line | against the size (512 B) |
|---|---|---|---|
| 239 B | 09:50:29.402Z | boot hook `hook-invoked` (session-start) | before |
| 512 B | 09:50:29.403Z | boot hook `channel-request` (hook.event, corr 1) | before |
| 801 B | 09:50:29.416Z | boot hook `channel-response` (corr 1, ok) | **after** |
| 1044 B | 09:50:29.416Z | boot hook `hook-decision` (session-start) | **after** |

The events log's `session-start`, the line `boot` waits on, is at 09:50:29.404Z. All four lines are the boot hook's.
The outside-word hook wrote nothing. The boot hook's last two lines land 12 ms after the event, because it now
waits for the wrapper's reply. Nothing else showed.

## 2 · The revision (relay item 2) — the plan's delta
- **Steps:** 0–6 marked DONE with their evidence. A new **step 6a**: implement re-enters there, then runs step 7.
- **Files to modify:** + `tests/hook_agent_kind.rs` (the list sync: `scope sync: PASS · delta +1 −0`).
- **The test edit, old beside new** (`hook_given_an_agent_word_outside_the_set_exits_silently_and_reads_nothing`;
  the expectation does not move):

| | lines after `boot` (tests/hook_agent_kind.rs 48–55) |
|---|---|
| **old** | `let wrapper = boot(…)` · `let dir = …` · `let log = …` · `let role = … "hook-builder.ndjson"` · `let (log_before, role_before) = (len(&log), len(&role));` |
| **new** | the same four lets · **`support::fake::wait_for(&role, "the boot hook's hook-decision", \|lines\| lines.iter().any(\|l\| l["event"] == "hook-decision" && l["hook_event"] == "session-start"));`** · the same `let (log_before, role_before) = …` |

  The wait is bounded and has no sleep. It is on the boot hook's last line, `hook-decision`, never on an earlier
  sibling (testing.md §Determinism). Every assertion after it stays as written.
- **The two scope-guard entries now name that test file** (their `run` and `expect` changed, so each was
  baseline-run with its controls in a clone, `.andromeda/runs/2026-12-01T09-50-01Z-phase/controls-p5.md`):
  - entry 9, the modified set: `tests` added to the pathspec, `expect` last line
    `crates/viola-channel/src/client.rs,src/cmd/hook.rs,tests/hook_agent_kind.rs` — baseline red (step 6a not made
    yet), must-pass green, must-fail (with `src/cmd/run.rs` and `tests/hook_events.rs` modified too) red;
  - entry 10, the preservation guard: `| paste -sd,` appended, `expect` last line `tests/hook_agent_kind.rs` —
    baseline red (''), must-pass green, must-fail (with `tests/hook_events.rs`) red.
  - Entry 11, the add/delete companion, is unchanged: a modified file does not show in it.
- **Acceptance:** (scope) is re-worded to the three files. There is a new (settled baseline) criterion: the case
  passes with its expectation unmoved in the hook entry and the integration layer.
- **Rejected, added:** moving the case's expectation; a sleep or a wait on an earlier sibling; editing any other
  role-file reader.
- **Nothing else moved:** the product steps, the controls table, every other entry, the other criteria and the
  Expected amendments.

## 3 · The sweep (relay item 3) — re-derived before this card
`.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/sweep-role-file-reads.md`. It holds the
three patterns (a role file by name; a walk of `diagnostics/`; an mtime read, 0 hits) and every site with its reason.
Two facts settle most sites:
- a plain `Wrapper::boot` passes no `--fixtures`, so the fake agent fires no SessionStart hook;
- the fake agent writes a hook's receipt only after the hook exits, so a wait on the receipt sees a settled hook.

| reached? | sites |
|---|---|
| **REACHED (1)** | `tests/hook_agent_kind.rs:54/66` — a length baseline after `events::boot`, which waits for the EVENT only (measured) |
| not reached | `security_negatives_socket_dir.rs:357/378` (its boot waits for the hook's receipt) · `hook_fail_open.rs:349, 443, 491/508` (no-fixture boots: no boot hook) · `hook_fail_open.rs:642, 738, 810` (no wrapper, pre-frame path) · `hook_events.rs:62, 342, 415, 512` (after the stop; schema, presence, `parse-rejected` count — written before the frame) · `hook_events.rs:763` and `run_cli.rs:919` (wrapper gone, pre-frame path) · `cli_answer.rs:344, 603` (dialog tier, presence) · `cli_controls_not_disableable.rs:99` (no wrapper) · the eight `diagnostics/` walks (`cli_answer:136`, `cli_wheel:57`, `cli_links:86`, `cli_wait_last:128`, `channel_endpoint:310`, `cli_open:144`, `cli_up:337`, `cli_focus:217` — canary and schema only) · `cli_list.rs:79` (file names) · the e2e `perf.rs` panic counts and `rig/mod.rs:2990` (counts the change does not move) · `src/main.rs:465`, `src/obs.rs:407` (unit cases, no delivery) |

## 4 · Step 0's carry (relay item 4) — stands
Outcome (b): the case read green alone (0.851 s) in its kept home, and its cause stays unmeasured
(`.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/baseline-red.md`). In the stopped run's
block it passed in both entries 6 and 16. The carry is proposed at the wrap (below).

## Checks (P5 step 1, re-run whole after the last put, plan rev 7)
- Parse: 21 entries · entries 9/10 baseline-run and controlled · lists parsed (3 items).
- planlint: 0 hits. Check 12 (d)'s listings were read: the new line 377 holds after step 6a.
- Snapshot citations: I1–I5, 0 drifted.
- **Research:** lists synced to the revision's delta (+1 −0), rev 3. Not re-derived since the take-up's rev 2.
- Validation-1: aligned. The scope's new bullet (revision 1) was closed by the measurement and the sweep.
- **Claims:** none. The plan claims no capability, and no earlier claim stands.

## Beyond the plan
- (standing — `.andromeda/runs/2026-12-01T08-52-44Z-phase/p5-card-2.md`) **Step 0's outcome (b), if it is the one
  written:** a carry stating the measured cause (or «unmeasured» with the reading) on a later markerless entry that
  step 0's evidence names by its working-route title — a route insertion the plan does not hold, proposed for the
  wrap's route adaptation. Under outcome (a) this row lapses. — Outcome (b) WAS written. The entry is
  «Channel debug case reads input-not-ready under a loaded run» (`evidence/baseline-red.md`), with what was and was
  not measured.

Apply? (yes / review / cancel)
