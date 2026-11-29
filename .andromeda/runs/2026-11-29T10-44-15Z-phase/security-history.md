@history_item n=1 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Authentication & Authorization, amd-4ldud76d) — added decision/up-checks-before-log-and-spawn: up runs its strict board scan before its log opens, then the home-tree check and a re-hash of the pinned copy before its first spawn. A new unnamed selection rule in `src/cmd/up.rs` `pick` has to keep this order.

@history_item n=2 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Authentication & Authorization, amd-xkcla76g; Threat Model Summary, amd-4g4366rn) — added contract/strict-modes-refusal/up (exit 21, no line, nothing spawned, `--json` `instance-unreachable`/`strict-modes-failed`) and widened contract/cli-exit-codes/21 to cover up's board-scan refusal. The new reading in the board's log pass sits behind this refusal and must leave it unchanged.

@history_item n=3 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Threat Model Summary, amd-4g4366rn and amd-jsdtpxb2) — decision/cwd-only-in-snapshot and decision/spawn-cwd-snapshot-only gained the crossing of the recorded cwd onto up's terminal argv. That crossing was its own boundary widening, landed PROVISIONAL as a separate fork. Precedent: whatever the new record carries must not add the cwd to a log line, error body or stdout.

@history_item n=4 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (Input Validation, amd-b4oqdioi) — decision/open-terminal-direct-spawn now covers up's direct terminal spawn of the pinned `viola revive <name> --origin`, and revive's hidden `--origin` was added to decision/run-window-flags-checked and contract/revive-arguments/id. Up re-opens through this path, so taking more instances widens no spawn surface.

@history_item n=5 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Threat Model Summary, amd-kp64tfg2) — moved decision/cwd-only-in-snapshot and decision/spawn-cwd-snapshot-only from provisional to standing, on the operator's W1 answer relayed by overseer1: the recorded cwd on up's terminal argv, as built. The rows this chunk rests on are ratified and must not be re-opened.

@history_item n=6 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (Data Protection, amd-u7rbht75; Threat Model Summary, amd-vj42vyj4) — added decision/window-record-kept-to-snapshot-and-event-log (no address, pid or workspace on a process-log line) and put `open` on decision/state-tree-strict-modes-before-use. Precedent for a new `events.ndjson` record: keep it to the snapshot and event log, and make it leave only through the named outputs.

@history_item n=7 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** (amd-dsrgnukp, amd-tui4x43l, amd-y3ds7qwn, amd-kan4en4s, amd-hdwtkge4, amd-kiqyc6dy, amd-nbp2hbo2) — the operator's own word ratified every PROVISIONAL mark: up-checks-before-log-and-spawn, switch-ends-only-its-own-child, switch-refusal-order, switch-method-behind-ipc-controls, window-record-kept-to-snapshot-and-event-log and the viola-up rows. These picked rows now stand, so changing any of them is a new decision that needs his word.

@history_item n=8 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — set what the events reader does: per read it counts `unknown_kinds`, `unknown_fields` and `torn_lines` without logging them, does not return an unknown kind, never writes, and the next append heals a torn last line with one `state-recovered` line. The new wrapper-written kind must be a known `EventKind` with closed data keys, or the one gone reader will drop it as unknown. Its append also takes the heal path (decision/events-reader-bounded-lines, decision/torn-last-line-healed-on-append, decision/readers-tolerate-torn-lines).

@history_item n=9 marker=2026-10-10-session-links
**2026-10-10-session-links** — the precedent for adding a wrapper-written kind: `link`/`unlink` became known kinds, so the reader returns them and stops counting them under `unknown_kinds`. A second pass of the one reader at the start appends and logs nothing, and the rule uses a line's data only when it holds the expected string shape. The new clean-exit kind should follow the same shape and say where its reading runs relative to the strict-modes check.

@history_item n=10 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — made `board::scan` a strict-modes entry point (home, `instances/`, then each instance, before anything opens; the first failure refuses the whole board, no line) and added `board::log_pass` as a pass of `events::read_from`. The new "ended on purpose" reading lands in that log pass (`crates/viola-state/src/board.rs`), so it runs only after the scan and stays a reader that never writes (decision/whole-board-refusal).

@history_item n=11 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (amd-ho4nohh4) — the board scan holds the home to the read rule (`check_read`), so a 0750 home is refused as `ScanRefused::Home`. The board-scan refusal that up inherits is this rule, so the chunk must not loosen it.

@history_item n=12 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-24x45dat) — moved every snapshot reader onto `read_snapshot_or_replay` after the strict-modes check. Over a replayed snapshot, hook `connect` writes no frame, fails open as `channel-unreachable`, and a SessionEnd is appended directly through `append_session_end`. The collision check judges by the heartbeat alone. This direct append is how both shutdown `session-end` lines were written (scope fact on the hook log), so the new rule has to read that shape (decision/replayed-snapshot-fallbacks, contract/hook-decision-detail/channel-unreachable).

@history_item n=13 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (amd-4iuh7v3p, amd-xuzwgrgf, amd-jas4miib) — the hook's event and dialog paths run `check_instance` before obs init, and a refused instance does no SessionEnd append. `run` and `revive` check the home tree before the wrapper log. A new ban: never run the check after a create, mode set or log open that narrows the path. The scope keeps the hook's SessionEnd path unchanged. The wrapper's new write after the pump's end sits after these checks and must not reorder them (decision/hook-strict-modes-first, decision/strict-modes-at-start, decision/strict-check-before-narrowing).

@history_item n=14 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (amd-yrfueg5n) — a hook event whose server check fails writes no frame and exits 0 with empty streams, while a SessionEnd whose check fails still goes through `append_session_end`. This is why a `session-end` line reaches the log with no wrapper serving. The new record must leave that fail-open path as it is (decision/hook-refusals-write-no-frame, decision/hook-fails-open).

@history_item n=15 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — the wrapper serves `hook.event`, re-validated against the five hook kinds, and a hook stdin over MAX_FRAME is detected and fails open with detail `oversize-stdin`. The new clean-exit kind is wrapper-written and is not a hook kind. It must not become a sixth kind `hook.event` accepts, or a hook could forge the "ended on purpose" record (contract/hook-stdin/oversize, decision/hook-payload-is-content).

@history_item n=16 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** (Data Protection, Input Validation) — the precedent for a hook-payload value crossing into `events.ndjson`: the error text is dropped at the parse, only one closed cause word crosses, and the change was handled as a boundary widening on a fork. Under F3 option 1 the CLI's SessionEnd `reason` stays dropped at `hook.rs:238`. A new field from a hook payload into the log would be a widening of the same class, named with whose word it needs.

@history_item n=17 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** (amd-vzuvoiac, amd-irbphoes) — the precedent for a contained live capture of one hook payload: the rig's SF arm runs network-closed, the capture keeps closed words only, and it went ahead on the founder's own word. The scope's capped live capture of a signalled SessionEnd (fork F3, not taken) would need the same kind of own word and containment.

@history_item n=18 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (Authentication & Authorization, amd-5gt6hsrh; Threat Model Summary, amd-mhueqyr5) — added decision/switch-ends-only-its-own-child, decision/switch-refusal-order, contract/wrapper-channel-methods/switch and decision/switch-method-behind-ipc-controls. A switch ends the wrapper's own child and resumes it, and no refusal appends a line or ends the child. The new record must not be written on a switch, kill or respawn, because the scope's "wrapper not itself ending" clause rests on these rows. Under the standing rule, any new channel method needs its own IPC-controls entry.

@history_item n=19 marker=2026-09-26-local-linux-pre-push-gate
**2026-09-26-local-linux-pre-push-gate** — added the first test seam, `FAKE_AGENT_PUMP_DELAY_MS`: `fake-agent`-only, compiled out of release, configures nothing, disables no control. It also added the NEVER rule against another seam or env read without its own Decisions Log entry. The stand-in agent's new option to fire SessionEnd on SIGTERM (`src/bin/viola-fake-agent.rs`) falls under this rule if it reads the environment (decision/test-seams-fake-agent-only, decision/new-env-read-needs-log-entry, decision/test-seams-compiled-out).

@history_item n=20 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — the second test seam, `FAKE_AGENT_HOOK_PANIC`, was ratified as a boundary widening with its own entry, and the ban was reworded so that any further seam needs one. Precedent: a new fake-agent switch for the SIGTERM SessionEnd needs its own entry and stays behind `fake-agent`. The release check refuses test-only binaries (decision/release-build-no-test-binaries).

@history_item n=21 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Authentication & Authorization, amd-xigshwwf) — added decision/r5-adopt-script-ends-own-processes: a test-only live script ends only the process it recorded while its exe is the given viola (TERM, then 10 s, then KILL only if the start time is unchanged). This bounds the R4b rehearsal change in `scripts/r4-up.sh` (`end_wrapper`/`end_pid`, TERM to the wrapper): it may end only its own fleet.

@history_item n=22 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (Error Handling, amd-3mh5uf3b) — added adopt's start to decision/home-tree-strict-modes-before-log, to the socket-dir refusal, and to the starts that stay silent at the internal-error catch site (contract/cli-json-error/internal-error). This is the list of starts whose check-before-log order the new wrapper write must keep.

@history_item n=23 marker=2026-11-24-viola-focus
**2026-11-24-viola-focus** (amd-3w3vmtkj) — a trap: decision/state-tree-strict-modes-before-use was first widened to name `focus` and then corrected, because focus runs the instance check, not `check_home_tree`. Name a verb in this row only if it runs the home-tree check, and read the code before adding `up` or the wrapper's new write to a strict-modes row.

@history_item n=24 marker=2026-10-10-budget-governor
**2026-10-10-budget-governor** (amd-hje724bm) — measured that a log opened before or after a refused check narrows the home to 0700 and erases the state the check refuses. This set that a refused check writes no line (decision/strict-refusal-leaves-no-trace). Any new line the wrapper writes must come after the checks.

@history_item n=25 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (Input Validation, amd-vzhwfuz2 and amd-p7254a3f) — trimmed decision/replayed-snapshot-fallbacks to: no endpoint, hook connect fails open as `channel-unreachable`, collision check by heartbeat alone. It also trimmed the consumer list of decision/max-frame-shared-cap. These are the current texts of two picked rows. ndjson lines, the new kind's included, stay capped at MAX_FRAME.

@history_item n=26 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (amd-o677no2k) — added the census `tests/contract_bounded_readers.rs` (`product_readers_are_each_bounded_or_named`, `BOUNDARIES`, `EXCEPTIONS`). The scope retires `replay::ended_after_last_start` onto the one reader and touches its census witness at `:279-286`, so the census must still read every product reader as bounded or named (decision/bounded-readers-census).

@history_item n=27 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** (Data Protection, amd-e4fxmjmx) — widened decision/logs-owner-only: the event-log append open is 0600 inside 0700, never follows a symbolic link, and sets the mode through the handle. The wrapper's new append to `events.ndjson` goes through this open.

@history_item n=28 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — added decision/board-lineage-and-links-name-checked (a parent is shown only when it re-parses as a viola name) and decision/lineage-parent-authenticates-nothing. The parents-first order of the unnamed up reads this lineage, which must stay a display and ordering fact and never an authority.

@history_item n=29 marker=2026-10-18-plugin-precedence-live-readings
**2026-10-18-plugin-precedence-live-readings** (amd-3oiym264) — the founder ratified the `VIOLA_DIR` step and the canonicalisation of decision/cli-home-resolution-order. Up resolves its home this way, so every test start under a test-owned home relies on this order (contract/cli-state-root/home-flag, contract/cli-state-root/viola-dir).

@history_item n=30 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** (amd-g3esiqyy) — set that `revive --json` prints a document for any refusal of its start and prints `internal-error` for an anyhow error of the start path. The catch site still logs the error chain, and a child-pump error prints no document. Up re-opens through revive, so this contract (contract/revive-json/internal-error) must hold over the new pump-end write.

@history_item n=31 marker=2026-11-28-console-actions
**2026-11-28-console-actions** (Threat Model Summary, amd-qegtos6q and amd-pnhxubzy) — added decision/child-path-trust's except: the console's action children are viola's own exe, never a PATH lookup. The row is provisional. The scope's test starts run under the test-scoped PATH, so this provisional row still bears on them.

@history_item n=32 marker=2026-11-28-the-fleet-on-the-founder-s-host
**2026-11-28-the-fleet-on-the-founder-s-host** — added decision/refusals-never-block-human's except for the console. This is the gated entry whose v2-12 and v2-28 claims this chunk leaves claimed, and whose frozen block no door re-words.

@history_item n=33 marker=2026-11-17-first-readings-on-the-standing-rig
**2026-11-17-first-readings-on-the-standing-rig** (amd-bqtrjts2) — the current rule of decision/live-round-rig-keys-own-pty: the founder's word anew per chunk binds the live rig's closed argv grant, and its stop needs no word. This chunk makes no live start, so no grant is drawn, but any live re-reading of R4b falls under this row.

@history_item n=34 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (Data Protection, amd-6zv27qi7) — added decision/viola-format-fixtures-hygiene: committed viola-format fixtures pass the hygiene walk (no path, user or email). Any committed `events.ndjson` fixture of the shutdown or `/exit` shape for `tests/cli_up.rs` falls under it, and the real `~/.viola` lines read at P3 must not be copied into the tree.
