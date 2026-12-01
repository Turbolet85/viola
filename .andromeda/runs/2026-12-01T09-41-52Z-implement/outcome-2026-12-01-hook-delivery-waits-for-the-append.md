# Outcome — 2026-12-01-hook-delivery-waits-for-the-append · **stuck**

**Run:** `2026-12-01T09-41-52Z-implement` · ended 2026-12-01T09:48:43Z

**Trigger:** the directive's stop rule (`inputs`: «a red on a case other than the two named ones stops the pass»).
The block's entries 6 and 16 read red on `hook_agent_kind::hook_given_an_agent_word_outside_the_set_exits_silently_and_reads_nothing`,
which is neither the strict-order case nor the channel debug case. Nothing was fixed or re-run after it. The four
remove-the-guard controls (`control-1.toml`, written) were **not fired**. The operator pass was not started.

## The red, as read (`gate.py show --n 6` · `--n 16`, trail `gate-2026-12-01-hook-delivery-waits-for-the-append.json`)
- Entry 6, `FAIL [  10.344s] (170/184) viola::hook_agent_kind hook_given_an_agent_word_outside_the_set_exits_silently_and_reads_nothing`,
  `Summary [  13.279s] 184 tests run: 183 passed, 1 failed`.
- Entry 16, `FAIL [   1.163s] (440/725)` the same case, `Summary [  85.169s] 725 tests run: 724 passed (7 slow), 1 failed`.
- Both: `panicked at tests/hook_agent_kind.rs:66:5: assertion left == right failed: a line reached the hook's role file — left: 1044 / right: 512`.
- The named cases in the same runs: `hook_stop_failure_names_the_cause_of_each_cli_error_word` PASS (entry 6 87/184; entry 16 489/725);
  `channel_debug_level_keeps_request_content_out_of_the_role_files` PASS (entry 6 148/184; entry 16 24/725).

## Its likely cause — a HYPOTHESIS from reading the code, not measured (the case's home was not kept)
The case reads `hook-builder.ndjson`'s length right after `boot` returns, and `boot` returns once the session-start
line is in `events.ndjson`. Before this chunk, the boot's session-start hook wrote its frame and its role-file lines,
then exited, and the wrapper appended later. Now the wrapper appends first and the reply comes after. So the boot
hook's client `channel-response` and its `hook-decision` lines land after the event line, inside the case's
before/after window. The unknown-agent hook itself writes nothing. The growth of 532 B fits two such lines. That is a
write-order move this chunk makes. The plan's role-file sweep (0 files to edit) looked for tests that list a delivered
hook's whole role-file sequence. It did not look for a test that measures the role file's length right after a boot.
- If the hypothesis is right, the mend is a test edit: the case waits for the boot hook's own `hook-decision` line
  before taking `role_before`. That would edit `tests/hook_agent_kind.rs`, which entry 10's preservation guard
  forbids («no tracked test file modified»). So the mend needs the plan's revision door, not a fix in this run.
- The other way to read it: the role-file lines move after the append by design, and the case's reading window is
  the defect. The product change stays as the plan wrote it.

## Gates (block, trail `gate-…json`)
1 fmt green · 2 clippy green · 3 sync check green · 4 channel units green · 5 root units green (the three witnesses
green on the changed `deliver`) · **6 red** (above) · 7 censuses green · 8 `.notify(` probe green (exit 1, last line 0)
· 9 modified set green · 10 preservation guard green · 11 add/delete guard green · 12 perf green · 13 perf gate green ·
14 host read recorded · 15 `run --unit` green · **16 red** (above) · 17 `run --e2e` green · 18–21 operator entries
not run.

## Files changed
- `src/cmd/hook.rs` — `deliver` sends `hook.event` with `request_until` under the one spine deadline and reads the
  reply only as closed values. The new `Undelivered` outcome is `NotSent` · `Deadline` (`deadline`) · `Unanswered`
  (`channel-unreachable`). SessionEnd's direct append now runs only for a pre-frame `NotSent`. Doc comments updated.
  Three unit witnesses added.
- `crates/viola-channel/src/client.rs` — `Client::notify` removed, with its unit test and that test's `Recorder` helper.
- **Symbols / APIs:** `viola_channel::Client::notify` removed (public). `cmd::hook::Undelivered` added (private).
  `cmd::hook::deliver`'s error type is now `Undelivered`.
- **Schema / config:** none (the detail `deadline` is already in `schemas/diag-line.v1.json`).

## Evidence
- `evidence/baseline-red.md` — Step 0. The case read green alone (0.851 s) in its kept home. Outcome **(b) carry**,
  cause unmeasured, proposed as a later markerless entry «Channel debug case reads input-not-ready under a loaded run».
- `evidence/red-before-green.md` — Step 1's three witnesses read red as predicted. (a) read `["second", "first"]`.
- `evidence/journal.md`.

## Deviations
- The `fault-read` control (written, not fired) makes the fault `if` return `Ok(())` and does not just remove it.
  Removing it alone would not turn (c) red, because the `result`-member read also refuses a fault reply: a doubled
  guard (testing.md 2026-11-20). This follows the plan's own wording, «a `-32603` reply reads as delivered».
- The `wait-reply` control's edit moves the request onto a detached thread and takes `{"result": null}` unread, so
  the edit still compiles.

## Process hygiene
| process | started by | final state |
|---|---|---|
| `viola mcp` (pid 11460, `~/.viola/bin/0.1.0-fca8b516cd3f298c/viola`) | not this run — the pinned product's MCP server | left running: not this run's — its session owns it |
| `viola wait viola-builder …` (pid 1020981, `~/.local/viola-product/bin/viola`) | not this run — the driving overseer's wait on this builder | left running: not this run's — the overseer owns it |
| every gate entry's children | the gate tool | none survived (census `--args projects/viola/target/debug/viola`: none) |

## Decisions & corrections
- The directive's stop rule fired on `hook_agent_kind`'s case: the pass stopped, with no fix and no re-run (the
  operator's directive for this run).
- Step 0's green reading was not re-run (plan Step 0, «a green run is a reading, never a verdict»).

## Next — a fork for the operator
Re-plan through `/andromeda-phase`'s revision offer. Either take `tests/hook_agent_kind.rs` into the modified set:
the case waits for the boot hook's `hook-decision` line before its baseline read, and entries 9 and 10 move by that
one file. Or first measure the hypothesis (the case's home kept, its role-file lines read) before choosing the mend.
The working tree is kept as it stands.
