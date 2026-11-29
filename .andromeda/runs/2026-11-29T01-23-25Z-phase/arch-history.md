@history_item n=1 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Established Decisions: 2 row(s), amd-lxnfy53i) — added decision/up-selection-rule and decision/up-parents-first. Its Why already says a NAMED instance skips the session-end reading, the clause the proposer's first rule left out. F8 widens this same row: a named `viola up <name>` takes any gone instance whatever its heartbeat, and the unnamed rule (heartbeat before the boot, no session-end after the newest session-start) stays word for word. The row's rule cell has to be rewritten so that each half stays exact.

@history_item n=2 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Conventions: 6 row(s), amd-dbf2m7we) — added contract/cli-verbs/up ("a name not scanned reads not-taken") and contract/viola-up-exit-codes/0, /1 and /21, and named up in contract/cli-exit-codes/1. F8 keeps `not-taken` for a name the scan does not hold, and a named gone instance ended this boot now moves from not-taken (exit 1) to would-open or a success line. The exit-0 and exit-1 line sets are the register this chunk's tests in `tests/cli_up.rs` assert.

@history_item n=3 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Established Decisions: 2 row(s), amd-klbjvbrt) — amended decision/lineage-label-only (viola up reads the parent only to order its re-opens) and decision/revive-resumes-in-place (the hidden --origin replays the recorded workspace). A named up of an instance ended this boot goes through the same revive with --origin, so these rows bind what the console's `v` reaches.

@history_item n=4 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Occupied Resources: 6 row(s), amd-cf4bubag) — added name/command/up, contract/viola-cli-arguments/revive-origin and contract/process-exit-detail/boot-time-unread, and named up in not-live and terminal-not-found. These are the closed process-exit words up writes. The named rule adds no new word, so none of these registers grows.

@history_item n=5 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Standard Contracts: 1 row(s), amd-cwbqplt5; and amd-5j2lz4ky) — added decision/up-writes-no-state (no snapshot, event line or stamp of its own, closed words only, nothing spawned under --dry-run) and made up a reader of contract/instance-snapshot/cwd. The named arm must still write no state and print only closed words. R4b's `viola up --dry-run --json` (F7) relies on the spawn-free dry run.

@history_item n=6 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — ratified on the operator's own word every viola-up mark (the selection rule, the cli verb and exit codes, up-writes-no-state, up-parents-first set standing) along with the console's and revive's neighbouring rows. Precedent: the up rows F8 now amends stand ratified. A change to their rule is the operator's word, which F8 is (relayed verbatim), and is not a delegate's.

@history_item n=7 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** (Infrastructure Patterns: 2 row(s)) — added decision/one-gone-reader (up's selection and the fleet console read gone instances through one gone reader of the board read model, with no gone classification of their own), PROVISIONAL on a delegate's word, and the board-read-model-shape exception that the gone instance carries cwd. F8's named arm belongs in `src/cmd/up.rs` `pick` on top of that shared reader. Trap: putting heartbeat or session-end logic into the reader would make the console's gone rows read differently.

@history_item n=8 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — registered name/command/console, named the console in contract/cli-exit-codes/1, added the console role to decision/codes-only-process-logs, and gave decision/cli-human-text-json-exit-codes, cli-output-conventions and new-capabilities-as-verbs the exception that viola console takes no --json and draws its own screen. F2's floor-key dispatch stays inside that surface: it adds no exit code, no --json and no new log role.

@history_item n=9 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — named viola console among the agents --json readers that are not gated on a ledger stamp (decision/agents-join-read-ungated). It also gave refused-check-writes-no-line and strict-modes-check-before-log the console's mid-run strict-modes-failed exception (exit 1, one process-exit line). Below the floor the console still has to honour this mid-run refusal and its board reads. Only the key dispatch changes.

@history_item n=10 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — added decision/unicode-width-column-widths (an exactly pinned direct dependency of the root bin, for the column widths of the console's editing line, PROVISIONAL). F2 keeps the editing line and its text across the stretch below the floor and redraws it once the frame fits, so the redraw goes back through this width rule. It must not add another width crate.

@history_item n=11 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — gave decision/human-key-never-held-behind-resize its reason (on Linux, real claude kept a key typed 0, 20 or 100 ms after a resize of its own pty) and folded the old no-key-held row into it. F2 drops keys below the floor in viola's own console and never in a wrapped session's pty. The floor rule must not be read as, or turn into, holding or queueing a human key behind a resize.

@history_item n=12 marker=2026-11-08T20-32-52-wrap
**2026-11-08T20-32-52-wrap** — the 0.2.0 version census replaced the deferred frontend with the keyboard-driven terminal fleet console tiled on Hyprland (decision/terminal-fleet-console), owed by «Console scaffold», «Fleet console view» and «Console actions». This is the decision the floor keys extend. The console stays the one view beyond `viola list`, with no graphical surface (absence/graphical-frontend).

@history_item n=13 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — added open's exit codes and the process-exit words not-live and terminal-not-found, and extended decision/no-start-over-live-instance to viola open. Up reuses these words and spawns its revive through the same terminal path. A named up of a live or stale instance must still skip it (live, already-live, stale-heartbeat lines), as up-selection-rule says.

@history_item n=14 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (`stale-heartbeat`, a stale holder's own code) — split the collision refusal into already-live and stale-heartbeat, and made a stale heartbeat exit 1's cause alone. Up's success lines `already-live` and `stale-heartbeat` come from this split. Under F8 the named arm must still read a stale instance as skipped, never as taken.

@history_item n=15 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** — set session liveness: pid plus start time decide `gone` whatever the beat, and the same process is `live` (5 s or less) or `stale`. This is the basis of decision/session-liveness-heartbeat-and-start-time and contract/session-liveness/gone. F8 says "any gone instance whatever its heartbeat", so the gone test stays pid plus start time, and only the unnamed arm reads the heartbeat against the boot time.

@history_item n=16 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — made board::read the replay fallback's second reader: a replayed snapshot is `live` only with a beat at most STALE_AFTER old, and never `stale`. This is decision/replayed-snapshot-liveness. A named up over a replayed snapshot meets this reading, and revive then refuses it cwd-missing (decision/revive-refused-without-cwd).

@history_item n=17 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the snapshot readers moved onto the replay) — moved every product snapshot reader onto read_snapshot_or_replay, so a replayed snapshot gives no endpoint, pid, started_at or cwd. Its sibling entries put the strict-modes check before any log. These are decision/snapshots-read-through-replay and replay-writes-no-file, which the gone reader and the named up both stand on.

@history_item n=18 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — registered revive: it resumes the gone instance in place, appends to its log with the earlier bytes unchanged, starts the wheel at driver, takes the recorded cwd as the second cwd source (decision/child-cwd-explicit), and refuses cwd-missing over a replayed snapshot. The scope's premise that revive resumes the newest logged id whatever the log's end (`src/cmd/revive.rs` pick_session) rests here. So `v` on a gone row ended this boot can revive once up stops filtering it out.

@history_item n=19 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** (revive refuses a session id live elsewhere) — added revive's session-live reading (fail open, skipped by --fork) and the agents --json read. These are decision/revive-refuses-live-session and agents-listing-never-errors. Taking an instance ended this boot by name makes it likelier that its session id is still open in another claude, and this refusal is the guard against that.

@history_item n=20 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — added decision/lineage-label-only (no wheel, link, send or answer path reads the parent or role, with a census guard) and made revive keep the recorded parent and role. Up orders by parent only. The named arm must not read the lineage to decide what to take.

@history_item n=21 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — narrowed decision/revive-resumes-in-place to "replays no launch spec but the recorded model and effort" and added revive-in-place's kept pair. The revive a named up spawns carries these replays unchanged. F8 touches up's selection, not the revive's argv.

@history_item n=22 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — added the one compositor seam and its closed errors (contract/hyprland-seam-errors/unsupported, unreachable and others). The chunk's boundary is that nothing is dispatched to the compositor. Tests of the named up and the console's `v` must go through the fakes, where an unsupported seam spawns nothing and writes no line.

@history_item n=23 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (Cross-cutting Patterns: 1 row(s), decision/viola-home-resolution) — the home resolves from --home, then VIOLA_DIR's grandparent, then ~/.viola. The claude child gets it only through VIOLA_DIR and the automatic verify child only through --home. Every test start in this chunk runs under a test-owned home (decision/test-isolated-viola-home), and the revive up spawns has to follow the same home.

@history_item n=24 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — added CLAUDE_CONFIG_DIR's kept value as an exception to decision/no-environment-configuration, read by verify, run and revive. Neither F2 nor F8 may add an environment read: the console's floor keys and up's named rule are configured by no variable.

@history_item n=25 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — added decision/bounded-readers, held by the census `tests/contract_bounded_readers.rs`: every product reader of external bytes is bounded in its own statement or named as an exception. Any key or terminal read touched in `src/console/mod.rs` for the floor dispatch has to stay bounded, or the census goes red.

@history_item n=26 marker=2026-10-03-mutation-scoring-completion
**2026-10-03-mutation-scoring-completion** (pre-push native on the Linux host) — moved the pre-push to a Linux-only host, running natively in the working tree with every child under an emptied environment (HOME from passwd, a fixed PATH), refusing pre-push-linux-only elsewhere. These are decision/pre-push-clean-environment, contract/pre-push/linux-only and contract/pre-push/passwd-home, the gate this chunk's pre-push runs under.

@history_item n=27 marker=2026-09-26-local-linux-pre-push-gate
**2026-09-26-local-linux-pre-push-gate** — set the local pre-push gate before every operator push, with a red pre-push stopping the pass and CI's run on the pushed sha staying the verdict of record. These are decision/local-pre-push-gate and pre-push-filter-not-verdict.

@history_item n=28 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (CI on the one `ubuntu-latest` leg) — CI runs on `ubuntu-latest` alone against the fake agent, and the test job runs `run --coverage` at the floors 85/95/80, which `viola-harness gate` enforces. These are decision/ci-linux-fake-agent, coverage-floors and coverage-floors-gate. The new floor-key and named-up cases must keep the coverage floors.

@history_item n=29 marker=2026-10-20-epoch-5-cleanup
**2026-10-20-epoch-5-cleanup** — added the profraw census's second form, `--case`, the witness that once named a truncated profile's killer (a hangup reaching the fake agent's hooks). This bears on the carried watch item: the pre-push coverage merge refusing a truncated fake-agent profile («file header is corrupt»). Per decision/profraw-census-dev-host-only, the census stays a dev-host witness that no CI, pre-push or harness stage runs.

@history_item n=30 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** — registered `scripts/profraw-census.sh` and its exit codes 0, 1 and 2 (contract/profraw-census-exit-codes), with no CI job, pre-push stage or harness command running it. It is the instrument the watch item would reach for if the truncated-profile red recurs at this chunk's pre-push.

@history_item n=31 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — raised the shared root test wait bound WITHIN from 7 s to 12 s and put test channel sockets under a short /tmp root. The PTY cases this chunk edits in `tests/tui_console.rs` and the cases in `tests/cli_up.rs` wait under this one bound. Trap: a case that ends up waiting on the real time of day will hit this bound.

@history_item n=32 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (Established Decisions, decision/test-isolated-viola-home) — narrowed decision/test-isolated-viola-home to "never share an endpoint or log" once budget.json was gone. Each new floor-key and named-up case runs in its own `--home`.
