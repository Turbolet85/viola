# P5 card 2 — «Hook delivery waits for the append» (`2026-12-01-hook-delivery-waits-for-the-append`), viola-0.3.0

Written 2026-12-01T09:40:12Z (`date -u`), after card 1's review (`inputs#I3`, `.andromeda/runs/2026-12-01T08-52-44Z-phase/relay-1.md`).
The plan to open in an editor: `.andromeda/cache/docs/2026-12-01-hook-delivery-waits-for-the-append/plan.md`
(rendered from `doc:2026-12-01-hook-delivery-waits-for-the-append/plan`, rev 5, 407 lines).

## What moved since card 1
- ONE step added first, step 0, and nothing else: it measures the cause of the baseline red on the untouched tree
  before any edit — `channel_debug_level_keeps_request_content_out_of_the_role_files` alone, once, under
  `AGENT_RUN_KEEP_HOMES=1`; the kept home's `diagnostics/run-builder.ndjson` and `instances/builder/events.ndjson`
  read; the gate that refused named from its own log line (the wrapper's `send-refused` line, its `refusal` and
  `detail`, and the readiness gate's own line or span field that ended the wait, each with its clock); a green run is
  a reading, never a verdict, and is not re-run for one. Its record is
  `.andromeda/cache/chunks/2026-12-01-hook-delivery-waits-for-the-append/evidence/baseline-red.md`, ending in ONE of two
  written outcomes: **(a) mend** inside this chunk when the cause is a test defect or lies in `src/cmd/hook.rs` or
  `crates/viola-channel/src/client.rs` — a mended test file moves the guard entries' expected sets by that one file,
  so implement stops there for the revision door before the guards are read; **(b) carry** stating the measured cause
  (or «unmeasured» with the reading) on a named later markerless entry, the case untouched here.
- No other plan line moved (planlint, the dry-run, `inputs.py verify`, `gate.py scope --lists-only` and `gate.py
  baseline` re-run on rev 4 and rev 5: 0 hits · parsed · 3 inputs, I3 cited at `plan.md:42` · 21 entries, none newly
  unseen). Card 1's Beyond-the-plan row is ENDED: the owner is ruled (this chunk, `inputs#I3`). No plan stands in a chunk's
folder; writing in that file changes no record until a `put`; `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-hook-delivery-waits-for-the-append`
is a diff of the chunk's records.

## Landed
- `landed 2026-12-01-hook-delivery-waits-for-the-append/plan rev 5 · 0 new · 1 revised · 0 retired · 74 kept · tx 6263`
  (rev 4, tx 6261, added step 0; rev 5 cited `inputs#I3` in it)
- Scope rev 3 (tx 6253, the P3 closure) · research rev 2 (tx 6254) · inputs `inputs#I1` (the directive), `inputs#I2` (the overseer's P3 answers), `inputs#I3` (card 1's review).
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
Its cause is not measured and it was NOT re-run for green. Owner: THIS chunk, its step 0 (`inputs#I3`). Until
step 0's outcome stands, the hook and channel entry (6) is expected red on that one case alone; a red on any other case
of it is the chunk's.

## Beyond the plan
- (standing — `.andromeda/runs/2026-12-01T08-52-44Z-phase/p5-card-1.md`) **The baseline red's owner** — ENDED: ruled
  by card 1's review (`inputs#I3`), the plan now holds it as step 0.
- **Step 0's outcome (b), if it is the one written:** a carry stating the measured cause (or «unmeasured» with the
  reading) on a later markerless entry that step 0's evidence names by its working-route title — a route insertion the
  plan does not hold, proposed for the wrap's route adaptation. Under outcome (a) this row lapses.

Apply? (yes / review / cancel)
