# P5 review card 1 — «Hook delivery waits for the append», revision 2 (for the driving overseer)

**Plan:** `doc:2026-12-01-hook-delivery-waits-for-the-append/plan` rev 10, rendered to
`.andromeda/cache/docs/2026-12-01-hook-delivery-waits-for-the-append/plan.md` to open in an editor. No plan stands in
the chunk's folder. Writing in that file changes no record until a `put`.
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-hook-delivery-waits-for-the-append`
shows a diff of the chunk's records.

**Word revised by:** `inputs#I9`, `inputs#I10` — arms B and A of `.andromeda/runs/2026-12-01T10-06-50Z-phase/fork-1.md`,
the driving overseer's technical word (delegate viola-overseer). The measurement behind it is `inputs#I7`, in
`.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/measure-red-entry-6.md`.

## What changed (plan rev 7 → 10)

- **B — the tier split.** Only the hooks the CLI waits on wait for the append.
  - Every tier but `viola_agent::HookTier::Activity` sends the request: Spine and SessionEnd.
  - Notification, PostToolUse and PostToolUseFailure keep the id-less notification through `Client::notify`, as at
    the base.
  - Steps:
    - step 8 restores `crates/viola-channel/src/client.rs` to its base bytes (`git restore --source=a4c8e4e6
      --worktree`), bringing back `notify` and its unit test;
    - step 9 writes witness (d) red-first, `deliver_sends_an_activity_hook_as_one_id_less_frame_and_waits_for_no_reply`;
    - step 10 adds the one `if tier == HookTier::Activity` block in `deliver`, taking the tier from the contract and
      writing no second word list;
    - step 11 updates the doc comment.
  - A fifth control, `tier-split`, joins the four.
  - Step 5 (retire `notify`) is marked WITHDRAWN.
- **A — keep a failed home.**
  - Entries 6 and 16 run under `AGENT_RUN_KEEP_FAILED=1`. It reaches the tests: `keep_decision` reads it, and the
    harness's nextest spawn clears no environment.
  - The red of `hook_every_registered_event_lands_as_one_line_of_its_kind` stays OPEN and unmeasured, with its
    reading (five instrumented runs green, slowest reply 131 ms of 750).
  - It is carried at the wrap (Beyond, below) and never closed by a green.
- **Folded at P5, by the standing rule, not by the fork's word — read it first.**
  - **What happened:** the P5 baseline of entry 16 read a NEW red:
    `cli_open::open_with_no_window_of_its_terminal_is_window_unseen` at `tests/cli_open.rs:179` («a launch line»).
  - **The measured cause:** the entry's own `AGENT_RUN_KEEP_FAILED` kept the home, and the home was read.
    `viola open` exited at 10:18:47.730Z, once the endpoint read live, and the wrapper's `launch`/`window` lines
    landed at .739Z. The case reads the log once, with no wait. This is a test race standing at the base; no hook is
    on its path. Evidence: `.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/red-cli-open.md`.
  - **What was folded:** the CLAUDE.md rule folds a red met during a chunk, before its operator pass, through the
    revision door even outside its diff. Step 13 makes `Case::events` wait (`support::events::wait_events`) for the
    start's `window` line, and no assertion moves. `tests/cli_open.rs` joins the modified set, entry 6's filter and
    both guards.
  - **The alternative, not taken:** `viola open` returning only after the start records. That is a product change
    to `open`'s contract.
  - **If you want it carried instead of folded,** say so, and step 13 comes out.
- **Re-entry:** `/andromeda-implement` enters at step 8, then runs 9–11, then 13, then 12 (the witnesses, five
  controls, the block). Steps 0–7 stand done.

## Goal (unchanged in substance)

The spine hooks' `hook.event` becomes a request answered after the wrapper's append, inside the hook's one 750 ms
deadline, so the CLI's sequential spine hooks land in order (`res-wmwjrte7`, the spine half).

- A frame that got no reply in time fails open `deadline`.
- A fault reply fails open `channel-unreachable`.
- Neither makes a SessionEnd direct append.
- Revision 2: the async tier no longer waits.

## Top acceptance criteria

- (order) `deliver_waits_for_the_append_so_two_spine_hooks_land_in_order` green; `wait-reply` holds.
- (order, product) `hook_stop_failure_names_the_cause_of_each_cli_error_word` passes unedited (entry 6 and the
  integration layer).
- (fail-open) the deadline and fault witnesses are green; `deadline-word`, `no-late-append` and `fault-read` hold.
- (tier, rev 2) witness (d) is red before step 10 and green after; `tier-split` holds.
- (channel) `Client::notify` stays; the `.notify(` probe reads `2`; the channel units pass with its case.
- (budget) the perf gate passes. The session-start row's move (2.11 → 12.3 ms: the snapshot's write, `sync_all` and
  rename inside the hook's wait) goes into the report with its figures, inside every budget.
- (scope) the modified set is exactly `src/cmd/hook.rs,tests/cli_open.rs,tests/hook_agent_kind.rs`; the two test
  files modified are `tests/cli_open.rs` and `tests/hook_agent_kind.rs`; none is added or removed.
- (open read, rev 2) the `cli_open` window-line cases pass, their assertions unmoved.
- (open red, rev 2) entries 6 and 16 keep a failed home; the hook_events red stays open.

## Touchpoints

- `src/cmd/hook.rs`
- `tests/cli_open.rs` (new in this revision)
- `tests/hook_agent_kind.rs`
- `crates/viola-channel/src/client.rs` leaves the set: it is restored to its base bytes.

## Test commands (21 entries)

- Entries 1–5 are unchanged.
- Entry 6 adds `AGENT_RUN_KEEP_FAILED=1` and `binary(cli_open)`.
- Entry 8 expects `last line 2`.
- Entry 9 expects `src/cmd/hook.rs,tests/cli_open.rs,tests/hook_agent_kind.rs`.
- Entry 10 expects `tests/cli_open.rs,tests/hook_agent_kind.rs`.
- Entry 16 adds `AGENT_RUN_KEEP_FAILED=1`.
- The rest are unchanged, operator entries 18–21 included.

**Baselines, on the tree the stopped run left:**

| entry | reading |
|---|---|
| 6 | green, 196/196 |
| 8 | red, last line 0 — the predicted subject: `notify` is not restored yet |
| 9 | red — predicted: `client.rs` is not restored and `cli_open` is not mended |
| 10 | red — predicted, for the same reason as 9 |
| 16 | red, 724/725, the `cli_open` race: a red on an existing property, its owner this chunk's step 13 |

**Controls, over scratch clones:** each guard read its must-pass green and its must-fail red. Entry 8's must-pass is
the base's two sites (2); its must-fails are a third caller (3) and the tree with `notify` removed (0). Record:
`.andromeda/runs/2026-12-01T10-06-50Z-phase/controls-p5.md`.

**Research:** the lists are synced to the revision's delta (+1 −1), rev 5; not re-derived since the take-up's rev 2.

## Checks

- `gate.py run --dry-run` parses all 21 entries.
- `gate.py baseline` reads 11 entries new and 0 not seen. Every new non-leg entry carries a baseline.
- `planlint`: 0 hits. Its 13 «unchanged» claims were read, and none is contradicted by a step.
- `inputs.py verify`: 4 unchanged, 6 n/a, 1 uncited (I6, information).
- The lists parse, 3 items.
- `scope --sync`: PASS, +1 −1.
- Validation-1: aligned with the scope's intent (the spine hooks' order). The async tier's notification narrows
  within it. The `cli_open` fold sits outside the scope's surfaces; it is in this chunk by the standing rule, shown
  above.

## Ledger

No capability is claimed, now or before (`coverage` holds no row of this chunk). There is no concretization preview.

## Beyond the plan

- (standing — `.andromeda/runs/2026-12-01T08-52-44Z-phase/p5-card-2.md`) **Step 0's outcome (b), if it is the one
  written:** a carry stating the measured cause (or «unmeasured» with the reading) on a later markerless entry that
  step 0's evidence names by its working-route title — a route insertion the plan does not hold, proposed for the
  wrap's route adaptation. Under outcome (a) this row lapses. — Outcome (b) WAS written. The entry is
  «Channel debug case reads input-not-ready under a loaded run» (`evidence/baseline-red.md`), with what was and was
  not measured.
- **The open red's carry** (`inputs#I9` arm A): a carry proposed at the wrap's route adaptation onto the working-route
  entry «`viola emit` lifecycle kinds — hidden verb; closed schema on bounded stdin, wrapper re-validates; hook's
  fail-open and perf contract; fuzzed; frame-verb rows, `.lock` owner (v3-10)». It holds the intermittent red of
  `hook_every_registered_event_lands_as_one_line_of_its_kind` (`tests/hook_events.rs:77`), OPEN and unmeasured, with
  its reading: five instrumented runs green, the slowest reply 131 ms of 750
  (`.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/measure-red-entry-6.md`). It is
  never closed by a green.
- **The kept test homes** (`inputs#I10`): this chunk removes none. The six the evidence needs are named in
  `…/evidence/measure-red-entry-6.md`, plus `target/e2e-home/viola-test-pNutf6`, the `cli_open` red's kept home. The
  rest are the overseer's to queue for the operator's cleanup.

Apply? (yes / review / cancel)
