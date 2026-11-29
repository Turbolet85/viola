# P5 review card 1 — 2026-11-29-up-after-a-graceful-shutdown «Up after a graceful shutdown» (written 2026-11-29T12:10:47Z)

**The plan:** `doc:2026-11-29-up-after-a-graceful-shutdown/plan` rev 2, rendered whole to
`.andromeda/cache/docs/2026-11-29-up-after-a-graceful-shutdown/plan.md` to open in an editor. No plan stands in the
chunk's folder; writing in that file changes no record until a `put`. A diff of the chunk's records:
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-11-29-up-after-a-graceful-shutdown`.
Research: `doc:…/research` rev 2. Scope: `doc:…/scope` rev 5.

## Goal
After a real reboot, ONE unnamed `viola up` re-opens every instance that was live at the shutdown, parents first.
It leaves out only an instance whose child exited by itself, cleanly, while its wrapper lived (an `/exit` or a quit).
This rests on the operator's own answers to F1 option 2, F2 option 1 and F3 option 1 (inputs#I3, 2026-11-29T11:26Z).
- **The record:** a new wrapper-written, log-only kind, `child-exited` (`data:{}`). The wrapper writes it at the
  pump's end only when its child exited through the handle wait with code 0.
- **Signal deaths:** a child killed by a signal reads code 1 by construction (portable-pty 0.9.0's `with_signal`),
  so it writes no record. No PTY seam change and no signal handler are needed.
- **Today's shape is taken:** a log that shows a `session-end` and no record reads as «cannot tell», and `up` takes
  it.
- **The CLI's reason stays dropped**, so this chunk makes no boundary widening.

## Top acceptance criteria
1. A clean child exit appends exactly one `child-exited` line, `source:"wrapper"`. These append none: a non-zero
   exit, a signal death, the wrapper's own kill, a worker panic, a terminated wrapper (`tests/run_cli.rs` filter).
2. The one gone reader (`board.rs` `log_pass`) reads `exited` true only when the record stands after the newest
   `session-start`. A `session-end` alone reads false.
3. The unnamed `viola up` TAKES the measured shutdown shape and LEAVES OUT the `/exit` shape and a this-boot
   heartbeat. The named form takes both (`tests/cli_up.rs`).
4. A `hook.event` of kind `child-exited` is never appended, so a hook cannot forge the record.
5. The stand-in's new `--session-end-on-term` fires its recorded SessionEnd on SIGTERM by the direct append, its
   wrapper already gone.
6. The R4b rehearsal ends its fleet in the measured order and reads `r4: green phase=after live=3 placed=2/2
   order=parents-first`. Over the old rule the same ending reads `r4: red phase=after live=0`: measured at P4, and
   re-fired by implement as a hand run. R4a stays green.
7. The harness unit, integration and e2e layers read `"ok":true`.

## Touchpoints (13, all existing)
- `crates/viola-core/src/lib.rs`
- `crates/viola-state/src/board.rs`, `crates/viola-state/src/replay.rs`, `crates/viola-state/tests/state_events.rs`
- `src/cmd/run.rs`, `src/cmd/run/test_cases.rs`, `src/cmd/up.rs`
- `src/bin/viola-fake-agent.rs`, `src/bin/viola-fake-agent/`
- `scripts/r4-up.sh`
- `tests/cli_up.rs`, `tests/run_cli.rs`, `tests/contract_bounded_readers.rs`

No new file. No master is a touchpoint.

## Test commands
22 entries:
- fmt and clippy
- `bash -n` on the script
- viola-core, then viola-state (a filter, then whole)
- the root binaries (a filter, then whole)
- the run_cli filter, then cli_up and the census
- the fake-agent build
- both rehearsals
- the credential census
- the host read
- the agent-run unit, integration and e2e layers
- the operator pass: pre-push, hygiene, the push, the CI read

No round, no live leg, no gated entry.

The five remove-the-guard controls are implement's one-shot `gate.py control` runs: `record`, `clean-only`,
`exit-read`, `up-rule`, `hook-kind`. Each id is 16 chars at most, with its own `--timeout` (600 or 900 s) and an
entry filtered to its own case.

## Capabilities
**None claimed.** v2-12 and v2-28 stay claimed and gated by `2026-11-28-the-fleet-on-the-founder-s-host`, re-read by
R4b after this build, the product re-pinned on his word and his NEXT reboot (CARRY cry-bm7jsphx). The two unclaimed
caps are other entries': v2-30 belongs to «Model and effort at launch» and v2-31 to «Switching a session's model and
effort». So no concretization preview is shown. The rehearsal never verifies a gated cap.

## Decisive leans — on this card for his word
- **L1: no capability-ledger row.** The record is viola's observation of its own child process's clean exit,
  agent-neutral: `viola run <name> -- /usr/bin/whoami` writes it too. A CLI that exits non-zero at `/exit` writes no
  record and is taken, his F2 side. Q1 measured `child_exit_status 0` at `/exit` on his host.
- **L2: the kind's name is `child-exited`.**
- **L3: R4a's rehearsal ends the same way**, because the ending loop is shared.
- **L4: `replay::ended_after_last_start` is retired**, since nothing outside its own tests calls it.
- **Residual, named:** a `claude` killed from outside that catches SIGTERM and exits 0 while its wrapper lives would
  stay down. This is unmeasured.
- **His act, no code:** his two old ended instances would be tried at the first reboot on the new build. Removing
  them before it is his (inputs#I3 F2).

## Expected amendments (wrap) and whose word
| row | change | whose word |
|---|---|---|
| architecture · decision/up-selection-rule | unnamed: heartbeat older than the boot and no `child-exited` after the newest `session-start` | **the operator's own** (inputs#I3 F1, F2), no mark |
| architecture · contract/normalised-event-kinds/child-exited (new) | the kind | delegate overseer (T1) |
| architecture · contract/event-data/child-exited (new) | `{}` | delegate overseer (T1) |
| architecture · contract/wrapper-event-appends/child-exited (new) | appended once after the child's own clean exit, log-only | delegate overseer (T1, T3) |
| architecture · decision/wrapper-events-log-only | the kind joins its list | delegate overseer (T1) |
| architecture · contract/channel-wait/wake-kinds | the exit record named among the non-waking | delegate overseer (T1) |
| obs-plan · decision/child-exited-line-untraced (new) | the lineage-line-untraced sibling | delegate overseer (T1) |
| test-plan · contract/fake-agent-cli/session-end-on-term (new) | the option | delegate overseer (T4) |
| test-plan · contract/fake-agent-exit/exit-triggers | SIGTERM under the option | delegate overseer (T4) |
| test-plan · contract/viola-wait/non-waking-records | `child-exited` added | delegate overseer (T3) |

No playbook `escalate` pattern is met: rul-r74hshif, rul-p2zl2kgl, rul-o2tr55aj and rul-bznresq5 were read, and
there is no widening and no held item.

## The P5 block (directive item 7), verbatim where a tool printed it
**The first union (P2 at the take-up):**
```
architecture: rows 1051 · packs 11 · picked 233 (126 by every draw) · standing 26 · 67120 B
security-plan: rows 677 · packs 7 · picked 171 (115 by every draw) · standing 17 · 48264 B
design-system: rows 382 · packs 4 · picked 82 (51 by every draw) · standing 9 · 20495 B
layout-templates: rows 248 · packs 3 · picked 49 (21 by every draw) · standing 12 · 10295 B
test-plan: rows 1393 · packs 14 · picked 225 (136 by every draw) · standing 38 · 61716 B
obs-plan: rows 1065 · packs 11 · picked 252 (146 by every draw) · standing 18 · 63711 B
a11y-plan: rows 248 · packs 3 · picked 100 (57 by every draw) · standing 21 · 26161 B
rows-union: 7 master(s) · picked 1112 of 5064 · rule any
```

**The union the plan reads (P2 re-run at P4 on scope rev 4, `--repin`):**
```
architecture: rows 1051 · packs 11 · picked 150 (98 by every draw) · standing 26 · 44774 B
security-plan: rows 677 · packs 7 · picked 82 (45 by every draw) · standing 28 · 25413 B
design-system: rows 382 · packs 4 · picked 23 (18 by every draw) · standing 7 · 8620 B
layout-templates: rows 248 · packs 3 · picked 15 (8 by every draw) · standing 0 · 4272 B
test-plan: rows 1393 · packs 14 · picked 164 (88 by every draw) · standing 48 · 45007 B
obs-plan: rows 1065 · packs 11 · picked 120 (54 by every draw) · standing 53 · 35582 B
a11y-plan: rows 248 · packs 3 · picked 28 (15 by every draw) · standing 19 · 10526 B
rows-union: 7 master(s) · picked 582 of 5064 · rule any
```
The rows files were read whole: their sum is 174 194 B, under the 250 000 B bound.

**planlint (the final run, whole):**
```
planlint v1.25 · a61c2794
fence: 22 entries · plan: doc:2026-11-29-up-after-a-graceful-shutdown/plan · research: doc:2026-11-29-up-after-a-gracef…
check 9 · CI-outcome reads: 1 · leg operator exempt: 1 · Platform issues consulted: none · `none — no runner-only bull…`
check 9 · runner-only scope bullet: not read — the letter's
check 4 (5) · leg = 'live' entries: 0 · Harness rules consulted: filled · ``.claude/rules/verification-harness.md` — 2…`
check 4 (5) · leg entries with a content atom: 3 · note without `atom from`: 0
check 4 (13) · operator CI-outcome reads: 1 · not ci.py conclusion: 0
check 4 (13) · job-log reads by pattern: 0
check 4 (14) · base-less git change reads outside the operator and round legs: 0
check 4 (15) · grep → wc -l counts asserting exit 0 and last line 0: 0
check 4 (16) · guards whose exclusions leave a new file in: 0 of 0 with an exclusion
check 4 (18) · entries reading a master's or a base's path the store now holds: 0
check 4 (19) · absence probes against the test names their own plan adds: 0 · probes read 1
check 4 (17) · entries reading a path the wrap writes: 0 of 17 asserting — listed, P5's read
check 4 (17) · a path the wrap writes, read from inside a program an entry runs (a suite, the ledger's tool): not read
check 2 · ledger-note entries (matrix#): 0
check 2 · entries naming no master and no matrix#: 0
check 5 · placeholders outside code: 0
check 12 (c) · step references the plan's steps lack: 0 of 7
check 12 (d) · «unchanged» claims on a name another part of the plan names: 2 of 6 — listed, P5's read
  line 27 · «unchanged» · up (step 7) · pick (step 7)
  line 148 · «unchanged» · src/cmd/run.rs (step 2) · child_exited_by_itself (step 2) · HOOK_KINDS (step 4)
  a claim on a name no other step, Files to modify or Test Commands names is not listed — P5's read
check 4 (4) · criterion evidence paths the plan names nowhere else: 0 of 0
hits: 0 — resolved by its check (validation.md 2 · 5 · 9 · 4 (4), (5), (13)–(16), (18)–(19) · 12 (c)); 0 is not a pass
```
The two 12 (d) claims hold:
- Line 27: «the named form (his F8) is unchanged». Step 7 keeps `pick`'s `named ||` arm.
- Line 148: «`HOOK_KINDS` unchanged». Step 4 keeps the five kinds.

**Re-spawns (each once, each passed):**
- At the take-up, `[ABSENT]`: `arch-pick-p7` and `tests-pick-p13.d3`.
- On the re-run, `[ABSENT]`: `arch-pick-p7.d2`.
- `[RETYPED]` notes: 5 at the take-up, 3 on the re-run. Each was read as the pack's own row; none was a failure.

**Non-zero exits and refusals:**
- `evolve.py append --count 1` carrying 2 records: exit 2, nothing written, re-fired with `--count 2`.
- The bash guard refused a `cd` three times (into the skill's references dir, the run dir, the run dir again). Each
  was re-issued once with absolute paths. The second re-issue first tried a Grep tool this session lacks, then ran
  `command grep`.
- The stamp-ahead hook refused a local mtime I had written as Z (`11:47Z`). It was corrected to 2026-11-29
  10:47:24Z.
- The write guard refused an edit of a scratch copy under `target/`. It was re-issued in the scratchpad.
- `rec.py tree --outline` on the plan: exit 2, because the flag reads masters only. The read was not needed.
- Baseline entry 5 is red with exit 4 (`no tests to run`). This is predicted, vacuous until step 6.
- The FAIL-side control is red with exit 1 (`live=0`). This is predicted, and it is the measurement.

**UNPARSED / INDETERMINATE / NOT DERIVED:** none printed by any tool in this run.

**Where a letter was wrong or silent:**
- Silent: the fanout contract gives no per-master row-read re-run. A corrected scope re-runs all seven masters
  (`--repin`). It cost about 1 380 s of picker wall-clock and about 7.6 M subagent tokens, said here as
  inputs#I3 asked.
- Silent: a script-only rehearsal has no nextest `case`, so `gate.py control` cannot hold its fail side. That side
  is a hand run (plan step 13), measured at P4, the same form as the 2026-11-28 plan.
- Wrong at my own scope rev 4: it named a PTY seam change. The code read refuted it, and it was corrected at rev 5.

## Beyond the plan
none

Apply? (yes / review / cancel)
