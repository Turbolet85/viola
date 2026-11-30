# P5 card 1 — «Version done-check» (`2026-11-30-version-done-check`), for the overseer to carry

Written 2026-11-30T19:28:14Z (`date -u`). This is the P4 card the relay asked for.

**Where to read it:**
- The plan is `doc:2026-11-30-version-done-check/plan` (rev 3), rendered to
  `.andromeda/cache/docs/2026-11-30-version-done-check/plan.md` to open in an editor.
- No plan stands in a chunk's folder, and writing in that file changes no record until a `put`.
- `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-11-30-version-done-check` diffs
  this chunk's records.
- Sources: research (rev 2, R1–R4) · scope (rev 4) · inputs#I1 (the directive) · inputs#I2 (the live home's stamps) ·
  inputs#I3 (his answers).

## 1 · The answer to the relay's question: the second switch's `turn-running` was FALSE, a defect, mended here

The verdict, from the code and the instance's own records, with no start (research R4):

**What `viola switch` reads.** It reads no screen and no snapshot status. The `turn-running` rung is
`busy || wheel.turn_running()` (`src/run/switch.rs:174-186`):
- `wheel.turn_running()` read idle at 19:09:36: the `turn-ended` came at 19:09:15 and the `release` at 19:09:25.
- `busy` is `begin_switch`'s `flight.send.is_some() || flight.switch.is_some()` (`src/run/send/slot.rs:189`).

**What held it.** The first switch's own mark:
- It is cleared only by a `session-end` of the session before its new child's `session-start`, or by a `session-end`
  or a second `session-start` after it (`Flight::screened`, `slot.rs:55-81`).
- The instance's events, read as kinds and times only, show switch 1's `launch sonnet low` at 19:07:32.088 and the
  new child's `session-start resume` at 19:07:37.254. **No `session-end` follows until 19:10:45.765**, when you ended
  the session.
- So the mark stood from 19:07:37 to 19:10:45, and every switch in that window read busy.
- That nothing was typed and no turn ran matches your hypothesis: «no turn ran and the refusal was a false one».

**Also measured.** The real claude 2.1.332 fires no `session-end` when its wrapper ends it at a switch. That is
cry-ejve3s6v's open half, now read.

**The mend (small, in this chunk, Part B).**
- `begin_switch` counts a switch as standing only from its request to the new child's `session-start`. This is the
  window `Flight::switching()` already gives sends, and architecture · decision/send-never-queued already states.
- The late-`session-end` screen itself is kept.
- Proven by `switch_twice_in_a_row_switches_both_times` over the fakes, which reads exit 13 `turn-running` on today's
  tree (the fakes fire no session end either), plus two unit cases and the `switch-busy` control.
- v2-31 is not re-worded.

## 2 · The plan

**Goal.** Close viola-0.2.0:
- build the audit's two items: the coverage profile's killer (cry-sh2hk5wm) and the console's and `up`'s untested
  paths (cry-77isipm2);
- mend the false switch refusal;
- make four cheap test mends: three parked waiters, `run --help`, `switch` in the socket-dir negatives, and the
  `cli_focus` structural probe;
- read the done test, and claim v2-28, v2-30 and v2-31 on recorded words.

No real `claude`, live script arm, window or mutation run.

**Top acceptance criteria:**
- **cry-sh2hk5wm.** `tests/cli_focus.rs` holds no `libc::SIGKILL` and ends its trees through the shared `end_trees`.
  The pre-push's coverage merge reads green, and the census over the dead-name case reads `refused 0`.
- **The switch.** Two switches in a row both switch.
- **cry-77isipm2.** A permission answered `n` reads `deny`, a plan answered `y` reads `allow`, `busy` starts nothing,
  `boot-time-unread` is held by a unit case, and `not-live` reads exit 1 with its hint.
- **The done test:**
  - `ci.py`'s `verdict: green` on the final HEAD;
  - zero panics: that run's G2 steps in `test` and `perf` over every kept home (`ci.yml:56-59`, `:148-151`);
  - relied rows stamped: `contract_ledger_probes` 2 of 2 over every stamped set, `29 pass  0 fail` each, with
    `RELIED_COUNT` pinned 29;
  - every capability of the 37 verified or deferred.

**Touchpoints (11 files, all tests or inline test modules but two narrow product edits):**
- `tests/cli_focus.rs`, `src/run/send/slot.rs`, `src/run/switch.rs`, `tests/cli_switch.rs`, `tests/tui_console.rs`,
  `src/console/mod.rs`, `src/cmd/up.rs`, `tests/cli_up.rs`, `src/run/wait.rs`, `tests/cli_output_plain.rs`,
  `tests/security_negatives_socket_dir.rs`.
- Product edits: `begin_switch`'s busy read, and `upped` taking its boot reading from its one caller,
  `src/cmd/up.rs:189`.

**Test Commands — 20 entries:**
- fmt and clippy;
- the structural probe;
- the targeted unit filter and the root binaries whole;
- the targeted integration binaries;
- `contract_ledger_probes` and the `RELIED_COUNT` pin;
- the host read;
- `run --unit` / `--integration` / `--e2e`.
- Operator entries:
  - the pre-push;
  - the census;
  - the three capability reads (v2-28, v2-31, v2-30);
  - hygiene;
  - the push;
  - `ci.py conclusion --wait 1800`.

### Every acceptance entry's must-fail reading (directive item 7; none reads green on an empty or absent input)

| entry | what it asserts | its must-fail reading |
|---|---|---|
| 3 | `grep -c -F "libc::SIGKILL" tests/cli_focus.rs` → `exit 1`, `last line 0` | red on today's tree (1). Must-pass in a scratch clone with that line replaced: green (`p5-controls.md`). An absent file exits 2, red. |
| 4 | targeted unit filter | the new cases' red-before runs; the `switch-busy`, `console-busy` and `wait-end` controls |
| 5 | root binaries whole (1603 green today) | any case red |
| 6 | targeted integration binaries (84 green today) | `switch_twice_in_a_row_switches_both_times` reads exit 13 on today's tree |
| 7 | `contract_ledger_probes` → `2 tests run: 2 passed` | a stamped set off `29 pass  0 fail` fails its case; 0 selected never prints the atom |
| 8 | the pin `assert_eq!(RELIED_COUNT, 29);` → `last line 1` | red in a scratch clone with the pin at 28, exit 1 |
| 10-12 | harness layers → `"ok":true` | the document's `ok:false` on any red suite |
| 13 | pre-push → `"ok":true` | a coverage merge refused reads `ok:false` |
| 14 | census → `refused 0` | a refused profile prints `refused 1`+; no instrumented binary exits 2. Its deterministic fail side is entry 3. |
| 15 | v2-28: the recorded «Подтверждаю (Recommended)» at 12:09:41Z → `last line 1` | a run kind that does not stand reads `0`, exit 1 (typed, `p5-controls.md`) |
| 16 | v2-31: «Да, verified (Recommended)» in inputs#I3 → `last line 1` | an absent snapshot exits 2 (typed) |
| 17 | v2-30: «Verified на этом чтении (Recommended)» in inputs#I3 → `last line 1` | the same: absent exits 2, a missing word reads 0 / exit 1 |
| 18 | hygiene → `hygiene: clean` | a kept host path reads its P1 line |
| 20 | `ci.py` → `verdict: green` | `red` / `not green` / `in progress` lack the atom |

### Every `gate.py control` (implement's one-shot runs; each id at most 16 chars)

| id | `--timeout` | file · the edit removes | case | a `timeout` reading |
|---|---|---|---|---|
| `switch-busy` | 900 | `src/run/send/slot.rs` · the narrowing of `begin_switch` | `switch_after_a_started_switch_with_no_late_end_is_not_refused` | does NOT read the guard held |
| `console-busy` | 900 | `src/console/mod.rs` · the `running` refusal in `answer_key` | `answer_key_while_an_action_runs_is_busy_and_starts_nothing` | does NOT read the guard held |
| `wait-end` | 120 | `src/run/wait.rs` · the helper's on-unwind signal | `parked_waiter_scope_ends_when_the_main_side_panics` | DOES read the guard held (its removal's failure is the hang) |

### The concretization previews (P5 step 4 writes them after the word; no acceptance is weakened)

**matrix#v2-28** — gated, its premise CLEARED; claimed with no `BLOCKED-ON`, and implement writes its ref with
`--cleared-file`.
- Now: «On the founder's Omarchy host Viola's own sessions under the product are started by viola, restored by his
  one `viola up` after a real reboot (the R4b green line …), and seen and driven from one console (his readings of
  v2-14 and v2-15); the founder confirms it.»
- Proposed: the same words, its evidence named:
  - R4b green: `chunks/2026-11-28-the-fleet-on-the-founder-s-host/evidence/r4b-2.md`;
  - v2-14 and v2-15 verified at the console records' gated wraps;
  - his own «Подтверждаю (Recommended)», recorded 2026-11-30T12:09:41Z in the 2026-11-30T17-16-05Z wrap's input §2,
    read by entry 15.

**matrix#v2-30** — method `integration`, kept.
- Now: «A session started with no model or effort given runs on viola's configured default pair, one started with a
  pair runs on it, and after a resume, an open, an up or an adopt the session runs on the pair its instance
  recorded.»
- Proposed: the same words, plus the claim note: «verified on the operator's own word «Verified на этом чтении
  (Recommended)» (inputs#I3, relayed verbatim by viola-overseer, 2026-11-30)».
- Live on his reading of 2026-11-30T19:06Z–19:11Z:
  - a recorded pair re-handed after a resume (`launch opus medium`, `session-start resume`, 19:06:46);
  - after the console's `up` (19:10:54, `launch sonnet low`);
  - a switched pair the CLI ran on (the CLI's transcript names the Sonnet model on both turns after the switch).
- Over the fakes alone, the same hand-over code (`2026-11-23-model-and-effort-at-launch`, `2026-11-24-viola-adopt`):
  a plain start with no pair, a start with a pair given, `open`, `adopt`.

**matrix#v2-31** — method `integration`, kept.
- Now: «Switching a running session's model and effort takes effect for its next turn and leaves the user's own
  settings byte-identical; the console reaches the switch by keyboard alone.»
- Proposed: the same words, plus the claim note: «verified on the operator's own word «Да, verified (Recommended)»
  (inputs#I3)». His live reading:
  - the two turns after the switch ran on the Sonnet model, both `end_turn`;
  - his settings file read sha-, mtime- and size-equal before and after;
  - the console's switch, his `m`, ended exit 0 at 19:07:32.
- Also noted: the real CLI fired no `session-end` when its wrapper ended it (research R4).

### Expected amendments (the wrap's, from the plan's Implementation notes)
- **cry-a3aymvgi's five stale «eight frame verbs» rows**, each re-worded to nine with `switch` (9 callers of
  `client::connect`, re-derived):
  - obs-plan `contract/socket-dir-refused-exit/codes`;
  - obs-plan `contract/process-exit-detail/server-verify-failed`;
  - architecture `contract/cli-exit-21/socket-dir-refused`;
  - design-system `contract/log-detail-codes/socket-dir-refused`, whose start list also lacks `adopt`;
  - design-system `contract/refusal-hints/server-verify`.
- **security-plan `decision/switch-refusal-order`:** add-to its running-turn rung the request-to-`session-start`
  window.

### Refusals met this run, each with the letter line followed (directive item 7)
- **Bash guard, cd (×4):** «Blocked: cd … moves the session cwd» — re-issued with absolute paths (host-linux.md
  §Paths).
- **Bash guard, pipe (×2):** «a pipeline tool's output piped into a filter» — run bare, and the typed must-pass put in
  a script file (the skill's Setup: «A tool's stdout is never sent … through a filter»).
- **The stamp-ahead hook (×1)** on the scope draft: a bare time of 2026-11-18 written with no date — re-written with its date (CLAUDE.md
  «A timestamp … is read from `date -u`»).
- **`inputs.py snap` refused** the audit's kept profile and its trace: «under the temp dir /tmp — a scratch file is no
  input». Its facts are in research R1 with the commands that measured them (codebase-research.md §External inputs:
  «A source the tool refuses … stays in the bullet with that reason»).
- **One picker draw re-spawned** (`tests-pick-p12`, EVERY_ROW) — passed (fanout-contract.md §The batch, 6).

### The `landed tx` line
P5 step 5's `rec.py outputs land` runs after the word, on every outcome; its `landed tx` line comes with the report.
The landings so far:
- promote: tx 5969;
- scope: rev 4, tx 5979;
- research: rev 2, tx 5980;
- plan: rev 3, tx 5984.

## Beyond the plan
Each row is a proposal the word approves that neither the plan nor step 4's ledger writes will hold. The wrap's route
adaptation writes them.
- **cry-pwsitilr** → a residual for viola-0.3.0: the `rig_rehearsal_reads_the_box_empty_after_x_and_del` red stays
  open. At its next red, read the rig summary and the `after-del` frame, then mend (no red met this chunk).
- **cry-5us6doa7** → a residual for viola-0.3.0, a ruling owed on who removes a socket directory's `.lock` sibling.
  It recurs: 3097 `.lock` and 517 sockets since the 2026-11-29 reboot.
- **cry-va7zl3oi** → the next route's Phase A: v2-09's requirement line loses its last item (no form edits a claimed
  cap's requirement line).
- **cry-52renbg6** → a residual for viola-0.3.0: two readings at his compositor (focus after the switch back, a
  failed read or restore live).
- **cry-7jlshvj2** → a residual for viola-0.3.0: v2-33's start-side reading past claude 2.1.325.
- **cry-eqecli3c** → a residual for viola-0.3.0: the browser-tools-prompt literal past 2.1.325. Here it reads
  `absent`, since no prompt appears on this host.
- **cry-kjnputld** → a residual for viola-0.3.0: why verify's `/mcp disable` probe left no `projects` entry.
- **cry-7tv6tzc7** → a residual for viola-0.3.0: the dynamic scheduled-wake form and a mouse-only prompt, live.
- **cry-knh33qy4** → a residual for viola-0.3.0: the real CLI's cold agents read measured quiet and IO-throttled.
- **cry-khe2afuq** → a residual for viola-0.3.0: which process writes a `projects` entry per verify probe cwd.
- **The carries met with no code, closed at the wrap by name:**
  - cry-3aruqnl2 and cry-hgpcvcy7 (inputs#I2: the 2.1.330–2.1.332 stamps, `trust-record` `pass`);
  - cry-fmziogna and cry-ejve3s6v (inputs#I3: his live reading; the session-end half measured, research R4).

---

**Apply? (yes / review / cancel)**
