# Outcome — 2026-12-01-hook-delivery-waits-for-the-append · **stuck**

**Run:** `2026-12-01T10-27-26Z-implement` (re-entry after revision 2, at step 8) · ended 2026-12-01T10:29Z

**Trigger:** a refused step, not a red. Step 8's command, exactly as the plan writes it —
`git restore --source=a4c8e4e6099902d5d53b3a326e02358b7ab8ca79 --worktree -- crates/viola-channel/src/client.rs` —
was refused by the permission classifier WITH a verdict: «[Destructive or Unwanted Actions]». By the project rule
(CLAUDE.md, 2026-11-29: a refusal with a verdict is not routed around — no scratch clone, no hand run of the refused
act), step 8 is NOT done and the 74 removed lines were not re-typed by hand. Steps 10, 11 and 12 need
`Client::notify` back, so none was written or run. No gate block was fired; the operator pass was not started.

## Done in this run
- **Step 9** — witness (d) `deliver_sends_an_activity_hook_as_one_id_less_frame_and_waits_for_no_reply` written in
  `src/cmd/hook.rs`'s test module (stub `HeldIds` beside `Late` / `Faulted`). Red before step 10, as predicted:
  `panicked at src/cmd/hook.rs:1465:9` · `left: Some("deadline")` · `right: None` · `1 test run: 0 passed, 1 failed`.
  Evidence: `.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/red-before-green-2.md`.
- **Step 13** — `tests/cli_open.rs` `Case::events` waits through `support::events::wait_events` for a `window` line;
  no assertion moved. A reading, not a verdict: `cargo nextest run … -E 'binary(cli_open)'` exit 0, `12 tests run: 12
  passed`.

## Not done
- Step 8 (refused, above). Steps 10, 11 (depend on `Client::notify`). Step 12 (witnesses green, five controls, the
  block, the operator pass).

## Files changed (tree as it stands)
- `src/cmd/hook.rs` — steps 1–6 (earlier runs) + witness (d) (this run).
- `tests/cli_open.rs` — step 13 (this run).
- `tests/hook_agent_kind.rs` — step 6a (earlier run).
- `crates/viola-channel/src/client.rs` — still holds step 5's removal (`Client::notify` and its unit test gone): step 8
  not applied.
- **Symbols / APIs:** `viola_channel::Client::notify` still removed (public) · `cmd::hook::Undelivered` (private) ·
  test stub `HeldIds` (test-only).
- **Schema / config:** none.

## Deviations
- None from the plan's wording; step 8 is unexecuted, not altered.
- Scope: no file outside research's lists touched (the three listed files + `client.rs`, which step 8 restores).

## Process hygiene
| process | started by | final state |
|---|---|---|
| `viola mcp` (pid 11460, `~/.viola/bin/0.1.0-fca8b516cd3f298c/viola`) | not this run (the pinned product's MCP server) | left running: not this run's |
| `viola wait viola-builder …` (pid 1418204, `~/.local/viola-product/bin/viola`) | not this run (the driving overseer's wait) | left running: the overseer's |
| test children of the two nextest runs | this run | none survived (census `--args projects/viola/target/debug/viola`: none) |

## Decisions & corrections
- The classifier's verdict refusal on step 8 met the standing learning (CLAUDE.md, 2026-11-29); the step is reported
  not done, never routed around.

## Next — for the driving overseer
Step 8 needs one of:
- the operator allows the plan's `git restore` (a permission rule, or he runs it himself:
  `! git restore --source=a4c8e4e6099902d5d53b3a326e02358b7ab8ca79 --worktree -- crates/viola-channel/src/client.rs`);
  then `/andromeda-implement` re-enters at step 10 (step 9's red stands), 11, 12; or
- a word that step 8 may be applied by re-adding the base's 74 lines through the Edit tool (byte-identical to
  `git show a4c8e4e6:crates/viola-channel/src/client.rs`, read back by `git diff a4c8e4e6 -- crates/viola-channel/src/client.rs`
  reading empty) — a different form than the plan names, so it is his to give.

The working tree is kept as it stands. No kept home was removed.
