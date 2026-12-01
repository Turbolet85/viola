# Outcome — 2026-12-01-hook-delivery-waits-for-the-append · **stuck**

**Run:** `2026-12-01T10-00-30Z-implement` (re-entry after revision 1, at step 6a) · ended 2026-12-01T10:05Z

**Trigger:** the directive's stop rule («any red stops the pass and is said with its case and line»). Entry 6 (the
hook and channel integration entry) read red. Nothing was fixed or re-run after it, and the operator pass was not
started.

## The red (`gate.py show --n 6`, trail `gate-2026-12-01-hook-delivery-waits-for-the-append.json`)
- `FAIL [   3.765s] (101/184) viola::hook_events hook_every_registered_event_lands_as_one_line_of_its_kind`
- `panicked at tests/hook_events.rs:77:5: a hook failed open` — the assertion that no `hook-decision` line in the
  hook role file carries a `detail`.
- `Summary [  11.851s] 184 tests run: 183 passed, 1 failed, 0 skipped`
- The same case in entry 16 (`run --integration`, same run): `PASS [   1.459s] (486/725)`. It was also green in both
  entries of the stopped run `2026-12-01T09-41-52Z-implement`. These greens are readings, not verdicts: they close
  nothing.
- Host read (entry 14): `verdict QUIET`, `load peak 32.5 mean 3.7`, `cpu some peak 31%`.
- **Unmeasured:** which hook failed open, and with which detail word. The home was not kept.
- **HYPOTHESIS (unmeasured):** since step 2, each spine hook waits for the wrapper's reply within 750 ms. Under the
  loaded entry, one of the case's hooks may have had no reply by its deadline and failed open with `deadline`. That
  fail-open path is newly reachable by this chunk's change, so this would be the chunk's own red. The reading that
  settles it: run the case once with `AGENT_RUN_KEEP_HOMES=1` and read the `hook-decision` `detail` in its role file.
  That is for the overseer to order.
- Evidence: `.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/red-entry-6.md`.

## Step 7's readings
- **Controls** (`control-1.toml`, `--timeout 900`, evidence `control-1.txt`): `control: 4 holds · 0 timeout · 0 does
  not hold · 0 unreproduced · clone removed`. These are `wait-reply`, `deadline-word`, `no-late-append` and `fault-read`.
- **Witnesses** (entry 5, `Summary 1612 tests run: 1612 passed`):
  - `deliver_waits_for_the_append_so_two_spine_hooks_land_in_order` PASS 0.418 s
  - `handle_past_its_deadline_fails_open_with_deadline_and_appends_no_session_end` PASS 0.763 s
  - `handle_a_fault_reply_fails_open_unreachable_and_appends_no_session_end` PASS 0.017 s
- **The named cases:**
  - `hook_stop_failure_names_the_cause_of_each_cli_error_word` PASS (entry 6 98/184 · entry 16 492/725)
  - `hook_given_an_agent_word_outside_the_set_exits_silently_and_reads_nothing` PASS (entry 6 105/184 · entry 16
    445/725). This is step 6a's mend.
  - `channel_debug_level_keeps_request_content_out_of_the_role_files` PASS (entry 6 38/184 · entry 16 29/725)

## Gates (block, 21 entries)
- 1 fmt green
- 2 clippy green
- 3 sync check green
- 4 channel units green (171/171)
- 5 root units green (1612/1612)
- **6 red** (above)
- 7 censuses green (127/127)
- 8 `.notify(` probe green (exit 1, last line `0`)
- 9 modified set green (`crates/viola-channel/src/client.rs,src/cmd/hook.rs,tests/hook_agent_kind.rs`)
- 10 preservation guard green (`tests/hook_agent_kind.rs`)
- 11 add/delete guard green (no output)
- 12 perf green, mean / max in ms:
  - session-start 12.3 / 12.7, against a baseline of 2.11 / 2.39 (noted)
  - user-prompt-submit 2.3 / 2.5
  - stop 2.4 / 2.7
  - session-end 2.3 / 2.5
  - pre-tool-use 2.3 / 2.6
- 13 perf gate green (`"breaches":[]`)
- 14 host read recorded
- 15 `run --unit` green
- 16 `run --integration` green (725/725)
- 17 `run --e2e` green (409/409)
- 18–21 operator entries not run (the stop rule)

No `gate.py guard` entry is in the block.

## Files changed
- `src/cmd/hook.rs` — `deliver` as a bounded request, the outcome type `Undelivered`, SessionEnd's direct append on
  pre-frame refusals only, and the three witnesses (steps 1–6, the stopped run).
- `crates/viola-channel/src/client.rs` — `Client::notify` and its unit test removed (step 5, the stopped run).
- `tests/hook_agent_kind.rs` — step 6a (this run): the outside-word case waits through `support::fake::wait_for` for
  the role file's `hook-decision` / `session-start` line before it takes its baseline. Every assertion is unchanged.
- **Symbols / APIs:**
  - `viola_channel::Client::notify` removed (public)
  - `cmd::hook::Undelivered` added (private)
  - `deliver`'s error type is now `Undelivered`
- **Schema / config:** none.

## Deviations
- The control file was carried unchanged from the stopped run (`control-1.toml`). Its two deviations, named there,
  stand: `fault-read` returns `Ok(())` rather than only removing the `if`, because the `result` read doubles the
  guard; `wait-reply` detaches the request so the edit compiles.
- Scope: `gate.py scope` reads `clean — changed 3 · listed 3 · recorded 0`. There is no scope-record line.

## Process hygiene
| process | started by | final state |
|---|---|---|
| `viola mcp` (pid 11460, `~/.viola/bin/0.1.0-fca8b516cd3f298c/viola`) | not this run (the pinned product's MCP server) | left running: not this run's; its session owns it |
| `viola wait viola-builder …` (pid 1187748, `~/.local/viola-product/bin/viola`) | not this run (the driving overseer's wait on this builder) | left running: not this run's; the overseer owns it |
| every gate and control entry's children | the gate tool | none survived (census `--args projects/viola/target/debug/viola`: none) |

## Decisions & corrections
- The directive's stop rule fired on entry 6. The pass stopped with no fix and no re-run.
- Step 1's red-before-green reading was not re-taken (revision 1: «steps 0–6 are not re-done»).

## Next — a fork for the driving overseer
Either:
- order the measuring read (the case once, home kept, its role file's `hook-decision` `detail` read), then choose a
  mend through the revision door; or
- rule the red otherwise.

The working tree is kept as it stands.
