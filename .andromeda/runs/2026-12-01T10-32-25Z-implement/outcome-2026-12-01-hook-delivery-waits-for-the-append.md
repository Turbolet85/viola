# Outcome — 2026-12-01-hook-delivery-waits-for-the-append · **green**

**Run:** `2026-12-01T10-32-25Z-implement` (re-entry at step 10, `inputs#I12`) · written 2026-12-01T10:39:13Z

## What this run did
- **Step 8** — DONE outside this session, by the operator's word: he allowed the plan's `git restore` (the overseer's
  question dialog, read back 2026-12-01T10:31:46Z), and the overseer ran it (`inputs#I12`). Read here before any
  edit: `git diff a4c8e4e6 -- crates/viola-channel/src/client.rs` is 0 bytes and `pub fn notify(` is at
  `crates/viola-channel/src/client.rs:109`. Steps 9 (red reading) and 13 stand as the previous run left them.
- **Step 10** — `handle` passes `event.tier()` to `deliver`. `deliver` takes `tier: HookTier`, and one block
  `if tier == HookTier::Activity` (src/cmd/hook.rs 472–476) writes the frame through `Client::notify` and returns; a
  write error reads `Undelivered::NotSent(NotSent::Unreachable)`. Every other tier goes on to the request unchanged.
- **Step 11** — `deliver`'s doc names the async tier's id-less notification and every other tier's request.
  `Undelivered`'s doc is unchanged.
- **Step 12** — witnesses (a)–(d) green (a reading of the four alone: 9 run, 9 passed). Five remove-the-guard
  controls: `control: 5 holds · 0 timeout · 0 does not hold · 0 unreproduced · clone removed`
  (`.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/control-2.txt`). Block:
  `entries 21 · green 16 · red 0 · recorded 1 · timeout 0 · not-run 4` (the operator entries 18–21), on its first firing.

## Files changed (the tree against a4c8e4e6)
- `src/cmd/hook.rs` — steps 1–4, 6 (earlier runs), 9 (the previous run), 10–11 (this run).
- `tests/cli_open.rs` — step 13 (the previous run).
- `tests/hook_agent_kind.rs` — step 6a (an earlier run).
- `crates/viola-channel/src/client.rs` — no diff (step 8).

## Readings
- Entries 6 and 16: `hook_stop_failure_names_the_cause_of_each_cli_error_word`,
  `hook_every_registered_event_lands_as_one_line_of_its_kind`,
  `hook_given_an_agent_word_outside_the_set_exits_silently_and_reads_nothing`,
  `open_with_no_window_of_its_terminal_is_window_unseen` PASS; 196/196 and 725/725. The open red of hook_events did
  not recur; it stays OPEN (the plan's carry). No kept home was made or removed by this run.
- Perf (entry 12), mean / max ms: session-start 13.2 / 23.0 · user-prompt-submit 2.3 / 2.6 · stop 2.3 / 2.8 ·
  session-end 2.3 / 2.5 · pre-tool-use 2.2 / 2.4; entry 13 `{"v":1,"cmd":"gate","ok":true,"breaches":[]}`.
- `.notify(` callers: 2. Modified set `src/cmd/hook.rs,tests/cli_open.rs,tests/hook_agent_kind.rs`; tests modified
  `tests/cli_open.rs,tests/hook_agent_kind.rs`; none added or removed.
- Host read (entry 14, recorded): `verdict QUIET - 5 s stalled on IO`.
- Coverage: no row of this chunk; nothing written to the ledger.

## Deviations
- None from the plan's wording. Step 8 was done by the overseer outside this session, on the operator's word
  (`inputs#I12`), in the plan's own command.
- scope record: none — `gate.py scope` clean, changed 3 · listed 3 · recorded 0.

## Process hygiene
| process | started by | final state |
|---|---|---|
| `viola mcp` (pid 11460, `~/.viola/bin/0.1.0-fca8b516cd3f298c/viola`) | NOT DERIVED — not this run (the pinned product's MCP server) | left running: not this run's |
| `viola wait viola-builder …` (pid 1477514, `~/.local/viola-product/bin/viola`) | NOT DERIVED — not this run (the driving overseer's wait) | left running: the overseer's |
| test children of the controls and the block | this run | none survived (census `--args projects/viola/target`: 2 running, both above) |

## Decisions & corrections
- The stamp-ahead hook refused an estimated journal stamp (`2026-12-01T10:36Z` against a clock of 10:33:56Z); the
  stamp was re-read from `date -u` and corrected. This recurs the standing learning that every stamp is read from
  `date -u` at the moment it is written.
- Step 8 done by the overseer on the operator's word after the classifier's verdict refusal in run
  `2026-12-01T10-27-26Z-implement`: the refusal was not routed around in either run (CLAUDE.md, 2026-11-29).

## Next
The operator pass, in this window (`inputs#I12`): entries 18 (pre-push), 19 (hygiene), the land and the operator
pre-CI commit, 20 (push, fired without `--run-dir`), 21 (`ci.py conclusion`). Then `/andromeda-wrap-session`.
