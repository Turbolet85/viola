# Outcome — 2026-12-01-diagnostics-schema-for-adapters (implement run 2026-12-01T17-06-22Z-implement)

**Outcome: green** — written 2026-12-01T17:17:09Z. Next → the OPERATOR PASS (entries 16 pre-push, 17 hygiene, 18 push,
19 CI conclusion), then `/andromeda-wrap-session`.

## Files changed
- `crates/viola-channel/src/client.rs` — `request_until` builds, logs and writes its frame on the calling thread under
  a 500 ms send timeout (`SEND_DEADLINE`, new `pub const`); only the reply read runs on the helper thread; a write
  failure logs its `channel-response` on the calling thread; `send_error` maps `WouldBlock` / `TimedOut` to
  `SendDeadline`; two red cases (steps 2, 9).
- `crates/viola-channel/src/lib.rs` — `ChannelError::SendDeadline` (fixed message «channel frame could not be written
  in time»), its row in `channel_error_display_is_a_fixed_literal`, `SEND_DEADLINE` re-exported (scope record:
  companion).
- `src/cmd/hook.rs` — `Undelivered::SendDeadline` and `Asked::SendDeadline` (detail `send-deadline`); `Asked::detail`
  (the dialog arm's inline detail match moved to a method); tests for steps 4, 7 (emitted side), 10.
- `schemas/diag-line.v1.json` — `parse-rejected` `parser` enum loses `prompt-submitted`, `paste-text`;
  `hook-decision` detail enum loses `strict-modes-failed`, `unverified-cli`, gains `send-deadline`.
- `tests/contract_diag_schema.rs` — `PROCESS_ROLES`, `PARSER_WORDS`, `HOOK_DECISION_DETAILS` and the step 7 cases;
  the `andromeda:walks-tree` token (its parser census walks `src/` and `crates/*/src/`).

## Deviations (with justification)
- `crates/viola-channel/src/lib.rs` edited outside research's lists — scope record: `- crates/viola-channel/src/lib.rs
  · companion · serves step 1 · self`. The plan's step 1 itself places the variant there; research's list omitted it.
  The guard admits it as a recorded companion (`guard: allowed 4 … · companions excluded 1 — crates/viola-channel/src/lib.rs (serves step 1)`).
- Step 10's SessionEnd half («for session-end with a 1 MiB payload the same word and no direct append») cannot be
  built as written: the Claude adapter normalises SessionEnd to `data: {}` (`crates/viola-agent-claude/src/hook.rs:220`),
  so its frame stays far under the 180 224 B a never-read connection takes and the write never blocks. Built instead:
  `handle_session_end_to_a_wrapper_that_never_reads_makes_no_direct_append` (reads `deadline`, no direct append, inside
  1.5 s). The SendDeadline arm's no-append for a SessionEnd holds by construction (only `Undelivered::NotSent` appends,
  `src/cmd/hook.rs` `handle`).
- Step 4's witness is one rstest with two cases (`stop`, `session-end`) rather than a stop case plus a session-end
  assertion in one body.
- `Asked::detail` added (in a listed file) so `hook_decision_details_are_the_closed_seven` reads the product's mapping,
  not a copy of it.
- `request_until` now carries the `channel.request` span (as `request` does), on the calling thread.
- After the full block, a doc-comment line (`andromeda:walks-tree`) was added to `tests/contract_diag_schema.rs`;
  entries 1, 2, 7, 9 re-run green on it (`--only 1,2,7,9`); the layers were not re-run for a comment.
- Note on `SEND_DEADLINE`'s semantics: Linux `SO_SNDTIMEO` bounds each blocked `send` call with no byte moved, not
  the whole `write_all`; a wrapper that reads slowly but steadily can hold the write past 500 ms in total. A stalled
  wrapper (the plan's subject) is bounded at 500 ms, as the case measures.

## Gates (block run 2026-12-01T17-06-22Z-implement)
1 `cargo fmt --all --check` green · 2 clippy green · 3 sync crates check green · 4 `cargo nextest run -p viola-channel`
green · 5 root bins units green · 6 hook/channel integration green · 7 census suites green · 8 `cli_wait_last` green
(`wait_human_lines_are_linear` among it) · 9 guard green (`guard: clean`) · 10 `run --perf` green (max ms:
session-start 12.9 · user-prompt-submit 2.5 · stop 2.6 · session-end 2.5 · pre-tool-use 2.7) · 11 `gate --require perf`
green · 12 hostwatch recorded (QUIET) · 13 `run --unit` green · 14 `run --integration` green · 15 `run --e2e` green ·
16-19 `leg operator`, not run by the block. Re-run `--only 1,2,7,9` after the comment: all green.

## Guard pass line (entry 9, `gate.py show … --n 9`)
guard: allowed 4 — crates/viola-channel/src/client.rs, schemas/diag-line.v1.json, src/cmd/hook.rs, tests/contract_diag_schema.rs · companions excluded 1 — crates/viola-channel/src/lib.rs (serves step 1) · changed 5 · excluded 0
guard: clean

## Controls (`control-1.toml`, `{work_dir}/evidence/control-1.txt`)
control: 7 holds · 0 timeout · 0 does not hold · 0 unreproduced · clone removed

## Surfaced / stuck
none.

## Process hygiene
| process | started by | final state |
|---|---|---|
| none started | — | — |
Census (`gate.py census --comm viola --comm claude --comm viola-fake-agent --comm cargo-nextest --args projects/viola/target`):
4 running — two overseer `claude` sessions, the product `viola wait viola-builder`, and this session's `viola mcp`;
none started by this run.

## Decisions & corrections
- Bash guard refused two `cd` calls (into the skill references dir and the cargo registry); each re-issued once with
  absolute paths.
- The operator's directive for this run: no live session, every time from `date -u`, no wake or timer; a gate entry red
  by the plan's own wording stops before the operator pass; run the operator pass with the CI read in this window.
