# P5 card 1 — «Hook delivery waits for the append» (`2026-12-01-hook-delivery-waits-for-the-append`), viola-0.3.0

Written 2026-12-01T09:36:50Z (`date -u`). The plan to open in an editor: `.andromeda/cache/docs/2026-12-01-hook-delivery-waits-for-the-append/plan.md`
(rendered from `doc:2026-12-01-hook-delivery-waits-for-the-append/plan`, rev 3, 388 lines). No plan stands in a chunk's
folder; writing in that file changes no record until a `put`; `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-hook-delivery-waits-for-the-append`
is a diff of the chunk's records.

## Landed
- `landed 2026-12-01-hook-delivery-waits-for-the-append/plan rev 3 · 0 new · 10 revised · 0 retired · 64 kept · tx 6260`
- Scope rev 3 (tx 6253, the P3 closure) · research rev 2 (tx 6254) · inputs `inputs#I1` (the directive), `inputs#I2` (the overseer's P3 answers).
- Promotion: `promoted 2026-12-01-hook-delivery-waits-for-the-append · chk-6sl2opzi · Hook delivery waits for the append · tx 6247`.

## Goal
`deliver` (`src/cmd/hook.rs`) sends `hook.event` as a request through the shared verified connection and returns
only on the wrapper's reply, inside the one 750 ms deadline; the wrapper already answers `null` only after its append
(`src/cmd/run.rs:233–238`), so the CLI's awaited spine hooks land in the order they ran. No reply by the deadline →
`deadline` (the existing closed word), no SessionEnd direct append; a fault or unknown reply → `channel-unreachable`,
no direct append (today's lost-append kept, not mended). `Client::notify` retired. The residual stays OPEN for its two
narrowed parts (a late append past the deadline during a held paste; the async tier).

## Touchpoints
- `src/cmd/hook.rs` — the request, the after-frame outcomes, SessionEnd's direct append on pre-frame refusals only, three unit witnesses
- `crates/viola-channel/src/client.rs` — `Client::notify` and its unit test removed

`Client::notify`'s callers, printed once more from the graph before its removal (`inputs#I2`), checked against the
pattern's hits: graph IMPACT query → `crates/viola-channel/src/client.rs:480` (its own unit test), `src/cmd/hook.rs:441`
(`deliver`); `grep -rn --include=*.rs '\.notify(' src crates` → `src/cmd/hook.rs:442`, `crates/viola-channel/src/client.rs:481`
— the same two calls (the graph cites the expression's first line, grep the `.notify(` line). 2 = 2.

## Acceptance criteria, each with its must-fail reading
- (order) the unit witness reads `["first", "second"]` after the change — must-fail: implement's red-before-green on
  the untouched `deliver` (predicted `["second", "first"]`, recorded in the chunk's evidence), and the `wait-reply` control.
- (order, product) `hook_stop_failure_names_the_cause_of_each_cli_error_word` passes unedited — must-fail: no forced
  reading at the integration layer (the race reads red only by chance there, measured once,
  `chunks/2026-11-30-agent-adapter-seam/evidence/operator-32-pre-push.txt`); the forced reading is the unit witness above.
- (fail-open) `deadline` and `channel-unreachable` with no SessionEnd direct append, under 1.0 s — must-fail: the
  `deadline-word`, `no-late-append` and `fault-read` controls, and the two witnesses' red on the untouched tree.
- (budget) `gate --require perf` green after `run --perf` — must-fail: the gate's own breach on a missing row or a max
  at or over `SPINE_DEADLINE` (test-plan · decision/perf-gate-spine-deadline), not re-fired here; baseline local rows
  max 2.35–3.32 ms (entry 12), CI 1.50–1.86 ms.
- (channel) the `.notify(` probe reads 0 — must-fail: the untouched tree reads 2 (entry 8 baseline); must-pass over a
  clone with both sites deleted read 0.
- (scope) the modified set is exactly the two files; no test file modified, added or removed — must-fail readings in
  `.andromeda/runs/2026-12-01T08-52-44Z-phase/controls-p5.md`: `src/cmd/run.rs` modified → entry 9 red;
  `tests/hook_events.rs` modified → entry 10 red; an untracked `tests/control_new_case.rs` → entry 11 red.
- (tests) `run --unit`, `--integration`, `--e2e` `"ok":true` — the layers' own.
- No capability claimed: none of the 15 unclaimed caps is this chunk's (v3-10 is `viola emit`'s, v3-03 needs a live drive).

## The controls (implement's one-shot `gate.py control` runs, ids ≤ 16 characters, each edit still compiling — step 3–4 write each site as one arm, one `if` or one condition of its own)
| id | removes | case |
|---|---|---|
| `wait-reply` | the read of the reply in `deliver` (the request still goes out) | `deliver_waits_for_the_append_so_two_spine_hooks_land_in_order` |
| `deadline-word` | the `ChannelError::Deadline` arm (falls to the wildcard) | `handle_past_its_deadline_fails_open_with_deadline_and_appends_no_session_end` |
| `no-late-append` | the pre-frame-only condition on `append_session_end` | the same deadline case |
| `fault-read` | the fault read (a `-32603` reads as delivered) | `handle_a_fault_reply_fails_open_unreachable_and_appends_no_session_end` |

## Preservation guards
- entry 10, `--diff-filter=M` over `tests fuzz crates/viola-e2e crates/viola-channel/tests crates/viola-state/tests crates/viola-core/tests crates/viola-mcp/tests`, base `a4c8e4e6` → no output.
- entry 11, `--diff-filter=ADRC` plus `git ls-files --others --exclude-standard` over `tests fuzz crates src schemas plugin` → no output (untracked read).
- entry 9, the modified set over `src crates schemas plugin fixtures scripts` → exactly `crates/viola-channel/src/client.rs,src/cmd/hook.rs`.

## Lists derived from a pattern, each checked against the printed hits
- The role-file sweep (`inputs#I2`): `grep -rn -E '\["hook-invoked"' tests src crates --include=*.rs` → 4 hits
  (`tests/hook_fail_open.rs:353`, `:355` fail-open, no frame; `tests/cli_answer.rs:346`, `:605` loops over two names);
  `grep -rln 'hook-builder.ndjson' tests` → 7 files (`tests/cli_controls_not_disableable.rs`, `tests/hook_fail_open.rs`,
  `tests/cli_answer.rs`, `tests/hook_events.rs`, `tests/run_cli.rs`, `tests/security_negatives_socket_dir.rs`,
  `tests/hook_agent_kind.rs`), each read: **0** list a delivered hook's whole role-file sequence. The guard names no test file.
- `hook\.event` over `src crates tests`: 10 files · 1 changed · 1 conditional (done: `notify`) · 8 no-change (research §Sweeps).
- `"channel-response"` over `tests crates/viola-e2e src` beyond the two channel binaries: 9 hits · 0 changed (each joins
  by conn and corr or by method, or is a schema case).

## Refusals met in this run, each with its letter line
- The Bash guard, twice (each re-issued once in the form it passes): «Blocked: a pipeline tool's output piped into a
  filter - run it bare and read what it prints: its head, the rows the call selected, its summary last» — a `rec.py
  find` piped into `cut` (P3), a `gate.py run` loop piped into `grep` (P5 controls).
- planlint, two hits, each fixed by its check's own resolution before this card: check 4 (15) (`grep → wc -l counts
  asserting exit 0 and last line 0` → `['exit 1', 'last line 0']`) and check 2 (`entries naming no master and no
  matrix#` → the residual moved out of Expected amendments).
- `fanout.py check`: two picker draws `[ABSENT]` (`tests-pick-p14.d3`, `tests-pick-p15.d2`), re-spawned once, passed.

## A red met at the baseline — RED on an existing property
Entry 6 (the hook and channel binaries) read red on the untouched tree: 183 of 184 passed;
`channel_endpoint`'s `channel_debug_level_keeps_request_content_out_of_the_role_files` had its send refused
`not-delivered` / `input-not-ready` (`tests/channel_endpoint.rs:293`). Not this chunk's subject: no file changed yet.
The host read QUIET over the window (hostwatch 09:31–09:35Z); green in the previous wrap's whole integration layer.
Its cause is not measured and it was NOT re-run for green. Its owner is the first row below.

## Beyond the plan
- **The baseline red's owner** (rule: a red met during a chunk before its operator pass folds into that chunk through
  the phase's revision door, CLAUDE.md, testing.md 2026-11-16). Lean: fold it into THIS chunk — implement reads its
  cause first (the case alone under `AGENT_RUN_KEEP_FAILED=1`, its kept home's run and hook role lines read; a
  measurement, never a green), then fixes it or measures it as the host's; the plan gains that step and its entry
  before the word (P4 re-synthesis, then P5 again). The alternative: pin it open on a named owner as a carry on a later
  entry. Yours to rule.

Apply? (yes / review / cancel)
