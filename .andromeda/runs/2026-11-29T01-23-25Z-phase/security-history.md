@history_item n=1 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Input Validation) — added decision/console-key-reader-bounded: keys read raw from the console's own terminal in reads of at most 64 bytes, decoded into closed classes, no key byte on any log line. F2's below-floor dispatch (only q, Ctrl-C and a resize act, every other key read and dropped) sits on this reader. A dropped key must stay inside the closed classes and must not leak to a log.

@history_item n=2 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (Authentication & Authorization) — added decision/console-terminal-and-home-check and contract/strict-modes-refusal/console: stdin and stdout must be terminals, and the home's read rule is checked before any log, a refusal leaving no line. The floor-key change must not move these start checks or the refusal shape.

@history_item n=3 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Authentication & Authorization) — reworded contract/strict-modes-refusal/console: a home widened mid-run ends the console with exit 1, the home pair and one process-exit strict-modes-failed line. The mid-run re-check runs in the loop F2 edits (`run`'s size read ahead of the press), so a stretch below the floor must not skip or reorder it.

@history_item n=4 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** (Input Validation; Data Protection) — viola console joined decision/claude-agents-resolved-from-path (claude agents read bounded by MAX_FRAME), and decision/console-agents-child-outlives-quit was added (provisional on a delegate word). Quit (`q`) keeps acting below the floor, so this accepted residual on a quit still applies.

@history_item n=5 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Input Validation, 4 rows) — rewrote decision/console-key-reader-bounded: a read decodes into a sequence of closed key classes, and an escape sequence is bounded in its wait and its length. It also added decision/console-runs-verbs-as-children (each action a child of viola's own exe, `--home` plus verb plus name, no shell, one at a time, output under MAX_FRAME and escaped), decision/console-typed-text-as-data and decision/console-editing-line-bounded (at most MAX_FRAME bytes; Enter, Escape and Interrupt end the read). These rows bound the kept prompt and editing line F2 must carry across the stretch below the floor. They also bound `v`'s child `viola up <name> --json` that F8 now lets reach a gone row. All but the children row were provisional on a delegate word.

@history_item n=6 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Threat Model Summary, 2 entries) — decision/child-path-trust gained the exception that the console's action children are viola's own executable, never a PATH lookup. The row is still provisional. `v` running `viola up` stays inside this exception.

@history_item n=7 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Data Protection, 3 rows) — added decision/console-action-child-outlives-quit, decision/console-answer-reads-kind-and-id and decision/console-diagnostics-closed-words. The console-key line holds only a closed key word and a count. Keys dropped below the floor may be counted only as such, never by their bytes.

@history_item n=8 marker=2026-11-28-the-fleet-on-the-founder-s-host
**2026-11-28-the-fleet-on-the-founder-s-host** — decision/refusals-never-block-human gained the exception that the console shows a refused action's own refusal lines to the human who typed it, with no origin change. A named `up` reading `not-taken` for a name the scan does not hold is shown through this exception.

@history_item n=9 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — reworded decision/console-answer-reads-kind-and-id: the answer prompt reads only the dialog kind and id, and on a pending question it runs pause, then focus. This is the entry whose wrap forks (F2, F7, F8) this chunk builds. The answer prompt F2 keeps across the floor must still read the kind and id alone.

@history_item n=10 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Input Validation, 3 rows) — decision/open-terminal-direct-spawn now covers up: a direct spawn with a closed argv that starts only the pinned `viola revive <name> --origin` in the recorded cwd. revive's hidden `--origin` was added to decision/run-window-flags-checked and contract/revive-arguments/id. F8's named rule changes which gone instances `pick` takes, not this spawn. The spawn rows must stand unchanged.

@history_item n=11 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Threat Model Summary, 3 rows) — contract/cli-exit-codes/21 gained up's board-scan strict-modes refusal. decision/cwd-only-in-snapshot and decision/spawn-cwd-snapshot-only gained the recorded cwd as the working directory on up's terminal argv. A named up of any gone instance carries that instance's recorded cwd across the same crossing.

@history_item n=12 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Authentication & Authorization, 2 entries) — added contract/strict-modes-refusal/up (exit 21, no line, nothing spawned, `--json` instance-unreachable with detail strict-modes-failed) and decision/up-checks-before-log-and-spawn (the board scan before the log; the home tree check and a re-hash of the pinned copy before the first spawn). Widening the named arm must leave this check order and the refusal as they are.

@history_item n=13 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Threat Model Summary, state) — the two cwd rows were marked provisional because the recorded cwd crossing onto up's terminal argv is a boundary widening of its own, outside the operator's answer to U2. This is a precedent: a further crossing that up's selection widens would need its own word.

@history_item n=14 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Threat Model Summary, state) — decision/cwd-only-in-snapshot and decision/spawn-cwd-snapshot-only were set standing on the operator's relayed W1 answer (the recorded cwd on up's terminal argv, as built). The crossing a named up reuses is ratified.

@history_item n=15 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (Authentication & Authorization; Input Validation; the ratified 2026-11-24-viola-up entries) — the operator's own word set standing, among others: decision/up-checks-before-log-and-spawn, decision/open-terminal-direct-spawn, decision/run-window-flags-checked, contract/strict-modes-refusal/up, and the viola-up Threat Model and Input Validation rows. The up rows this chunk rests on are ratified, not provisional.

@history_item n=16 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (a stale holder's code at the collision check) — `collision_check` prints and logs `stale-heartbeat` for a stale holder and `already-live` for a live holder or a fresh replayed beat. A frame verb against a stale instance reads instance-dead. A named up now revives a gone instance whatever its heartbeat. The revive it starts still passes this collision check, so a fresh beat still refuses already-live.

@history_item n=17 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the collision check read through the replay) — the collision check takes one `read_snapshot_or_replay` read. It judges a parsed snapshot by pid, OS start time and heartbeat, and a replayed snapshot by the beat alone. revive's preflight reads once and hands that read to both its collision check and its cwd reading. This is the heartbeat logic the named arm of `pick` (`src/cmd/up.rs:120-129`, `reading.beat_before`) sits beside.

@history_item n=18 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the snapshot readers move onto `read_snapshot_or_replay`) — over a replayed snapshot, no endpoint is given and the collision check judges by the heartbeat alone (decision/replayed-snapshot-fallbacks). Up's gone reading relies on these replay semantics.

@history_item n=19 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the home tree checked at `run` and `revive`'s start, before the wrapper log) — introduced `check_home_tree` before the wrapper log, a refusal exiting 1 with no log, line or child (decision/start-checks-home-tree-before-log-opens). The revive that a named up spawns depends on it.

@history_item n=20 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (`ledger/stamps.json` checked before `ledger/` is made) — added the ban on running the strict-modes check after a create, a mode set or a log open that narrows the path it checks (decision/strict-check-before-narrowing). It is a trap for any reorder in up's or the console's start.

@history_item n=21 marker=2026-10-10-budget-governor
**2026-10-10-budget-governor** (the two instance checks ahead of any log) — revive's check was moved before the wrapper log. It had been measured that a log opened before or after a refused check narrows the home to 0700 and so erases the state the check refuses. This is the origin of decision/strict-refusal-leaves-no-trace.

@history_item n=22 marker=2026-10-20-t06-58-31-wrap
**2026-10-20-t06-58-31-wrap** (the founder's Epoch 5 batch) — the founder's own word accepted revive's refused strict-modes check writing no line, as built. The revive run by a named up keeps this no-line refusal.

@history_item n=23 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — made list's board scan a strict-modes entry point: home, `instances/` and every instance checked before anything opens, the first failure refusing the whole board with no line (decision/whole-board-refusal, decision/list-scan-checks-before-open). It also set escape_row for list rows. viola up refuses through the same board scan.

@history_item n=24 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (the board's one rule on the home) — `board::scan` holds the home to the read rule: a home another user may read is refused as `ScanRefused::Home`, with or without an instance (decision/board-home-read-rule, decision/list-home-read-rule). Up's board scan inherits this.

@history_item n=25 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the board's read rule confirmed) — the founder's own word removed the OPEN mark from the board's read rule. The scan up uses stands ratified.

@history_item n=26 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (a refused socket directory at a hook and at a start) — `socket_dir_ready` checks the socket directory before any snapshot, child or bind, creates it only when absent and checks again. A refusal is exit 1 with socket-dir-refused (decision/start-checks-socket-dir-before-bind, contract/socket-dir-refusal/run-and-revive-start). A named up's revive start passes through this check.

@history_item n=27 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (exit 21 names its cause in detail) — exit 21's detail became a closed set of cause words, strict-modes-failed among them, across CLI `--json` and MCP. Up's board-scan refusal under `--json` carries detail strict-modes-failed.

@history_item n=28 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (revive --json documents every refusal of its start) — revive's `--json` closed codes were widened (stale-heartbeat, pinned-hash-mismatch, squatted-name, internal-error and others). An anyhow error prints internal-error. These are the contract/revive-json rows a revive started by a named up reports through.

@history_item n=29 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (`socket-dir-refused`, the sixth cause and the eleventh code) — added socket-dir-refused to revive's `--json` codes (contract/revive-json/socket-dir-refused). The 2026-11-05 Linux-only cut removed batch-script-child, leaving the closed set at ten.

@history_item n=30 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — gave revive's `--json` its exact error document `{"v":1,"error":"<code>","detail":null}` and allowed only codes, closed words and session-shaped ids in revive's output, never a path or pid (contract/revive-json/error-document, contract/revive-json/output-fields).

@history_item n=31 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — ratified the recorded cwd as revive's spawn directory: read only after the strict-modes check, required to exist (cwd-missing otherwise). It added the session-id argv row: one element of a direct spawn, built only by `resume_args`. A named up of any gone instance relies on both. revive resumes the newest logged id whatever the log's end (`pick_session`, `src/cmd/revive.rs:293`).

@history_item n=32 marker=2026-10-10-statusline-pass-through
**2026-10-10-statusline-pass-through** (revive: the session id ratified) — the logged session id as revive's `--resume` value was ratified by the founder (decision/session-id-argv-closed-shape, decision/session-id-argv-no-shell). A named up reviving an instance ended this boot puts that instance's newest logged id on the child's argv.

@history_item n=33 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (Input Validation; Threat Model Summary) — decision/revive-recorded-cwd-spawn-dir and decision/revive-cwd-spawn-only gained a second use of the recorded cwd as the key of the start's trust record. decision/cwd-only-in-snapshot and decision/spawn-cwd-snapshot-only gained the Claude config. The start of a revive by up writes the trust flag for an untrusted spawn folder (decision/nothing-written-under-claude-home except).

@history_item n=34 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Authentication & Authorization, 3 rows) — added decision/adopt-signals-no-foreign-process (later ratified as W1). decision/start-checks-home-tree-before-log-opens and decision/start-checks-socket-dir-before-bind were widened to name adopt's start. This sets the shared-start precedent: when a verb (here up's revive) goes through run's start, the start's rows hold for it.

@history_item n=35 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** (Authentication & Authorization) — narrowed contract/instance-unreachable-detail/unwrapped-name to an instance path that is absent or a regular file, because a symlink now reads strict-modes-failed. A name the scan does not hold reads not-taken at up, which is a different word from the frame verbs' unwrapped-name.

@history_item n=36 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — added decision/live-round-rig-keys-own-pty: the rig types only into its own pty, under the founder's word per chunk. This chunk fires no live arm (F7's R4b arm is kept unfired), so this grant is not invoked.

@history_item n=37 marker=2026-11-17-first-readings-on-the-standing-rig
**2026-11-17-first-readings-on-the-standing-rig** (Authentication & Authorization) — reworded decision/live-round-rig-keys-own-pty: the founder's word per chunk binds only the closed argv grant, and its stop (Ctrl-C into its own pty, or a no-key group kill) needs no word. Ratified at 2026-11-22T17-29-41Z-wrap. Re-running R4b's rehearsal and its grant-refusal probe must leave the grant refusal as the live arm's first act.

@history_item n=38 marker=2026-10-17-cli-output-discipline
**2026-10-17-cli-output-discipline** — set decision/no-width-or-colour-override-env: COLUMNS, CLICOLOR, CLICOLOR_FORCE and CI are not read, and width comes from `viola_pty::host_size()`. The 80x24 floor test must read the real terminal size, never an env override. Any new environment read needs its own Decisions Log entry.

@history_item n=39 marker=2026-09-26-local-linux-pre-push-gate
**2026-09-26-local-linux-pre-push-gate** — sets the precedent that a test seam (`FAKE_AGENT_PUMP_DELAY_MS`) exists only under fake-agent, is capped, and configures or disables nothing. Any further seam or environment read needs its own Decisions Log entry (decision/new-env-read-needs-log-entry, decision/test-seams-fake-agent-only). The floor-key and named-up cases must drive the behaviour through PTY size and back-dated or absent heartbeats, adding no seam.

@history_item n=40 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** — recorded that vt100 0.16.2 panics are reachable at real small sizes, so vt100 is fed only under catch_unwind (decision/vt100-inside-catch-unwind). This is a trap if any console path below the 80x24 floor (e.g. an 80x5 test) ever feeds vt100.

@history_item n=41 marker=2026-09-27-epoch-2-cleanup
**2026-09-27-epoch-2-cleanup** — `release-check` refuses test-support and fake-agent artifacts (decision/release-build-no-test-binaries, decision/release-build-without-test-features). The new floor-key and named-up tests run under fake-agent and must stay test-only.

@history_item n=42 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** (MAX_FRAME consumers extended, verify's CI split) — the real CLI runs only locally, and CI runs only the fake agent (decision/real-cli-local-only, decision/ci-no-secrets-no-real-claude). This matches the chunk's boundary: no real claude, fake agents only under a test-owned home.
