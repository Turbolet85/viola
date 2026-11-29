@history_item n=1 marker=2026-11-28-fleet-a11y-verification
**2026-11-28-fleet-a11y-verification** — (amd-h3eo6fsj, 2. Test Strategy) added `+ decision/pty-key-after-screen-stands`: a console PTY case gives each key only once the previous mode's screen stands, under a bounded deadline and never a sleep (a lone ESC read with the next key decodes as Alt). The new floor-key cases in `tests/tui_console.rs` (keys dropped below 80x24, a kept prompt redrawn once the frame fits) must use this key reader.

@history_item n=2 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — (amd-lxk443jp, amd-byufdewm, 6. E2E Test Strategy) widened `~ decision/tui-verdicts-from-records` so console verdicts come from console.ndjson lines, the terminal's line mode and the records of the verbs the console runs, never the screen, and marked it provisional; added `+ decision/console-actions-proven-live` (provisional): console actions are proven over the fakes only, their real halves gated on v2-15. A floor-key or `v`-revive case reads its verdict from console-key/console-frame lines and `viola up`'s records, and this chunk claims nothing of v2-15.

@history_item n=3 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — (amd-akcdh6jz, 2. Test Strategy) widened `~ decision/tests-never-read-host-sessions` to every start of a verb that reads the claude agents list in the background (the console's agents thread). Every new or edited console case here, `console_revive_reaches_an_ended_instance` included, starts with PATH set to one bin dir alone.

@history_item n=4 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — (amd-enlb46ez, amd-nj2ygtum, 5. Integration Test Strategy) `~ contract/strict-modes-refusal/no-line` now names only "viola console's start"; `~ decision/home-read-rule` and `~ contract/strict-modes-refusal/console` add a board scan refused mid-run: exit 1 with the home pair after the terminal is restored, plus one process-exit strict-modes-failed line (provisional on the delegate). A kept prompt below the floor must not change this mid-run refusal path or its terminal restore.

@history_item n=5 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (amd-kjinpspo, 1. Test Scope Summary) `~ decision/cli-tests-as-subprocess` except: viola console takes no --json; it is tested under its own outer PTY, its signal its exit code and its diagnostics lines. This is the tier the floor-key cases go in. The same entry's `~ decision/structured-json-process-logs` added the console role (provisional).

@history_item n=6 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (amd-i74nnjtl, 1. Test Scope Summary) `~ decision/cli-json-one-document` except: the console's two refusals are fixed stderr pairs with no document. No floor case asserts a --json document.

@history_item n=7 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (amd-gshzlqsw, 6. E2E Test Strategy) `~ decision/hint-names-its-cause` except gained: viola console's two exit-1 causes print no --json document, beside viola up's boot-time-unread being held by its unit pair alone. It bounds the exit-cause cases a named `viola up` may need; boot-time-unread stays unit-only. The same entry's `~ decision/home-readable-by-others-refused` adds the console's exit 1.

@history_item n=8 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (amd-shomicly, 6. E2E Test Strategy) added viola console to `~ decision/strict-modes-before-any-log`, set the console clause of `~ decision/tui-verdicts-from-records`, and added `+ decision/console-restore-read-on-own-terminal`: the planned master-fd read was measured unreachable, so restore is read on the console's own terminal. Any floor case that ends the console (`q`/Ctrl-C below the floor) reads the restore this way.

@history_item n=9 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (amd-kwxfjagh, amd-rtbhloai, 5./3. sections) `~ contract/strict-modes-refusal/21`: viola console exits 1, not 21. `~ contract/strict-modes-refusal/no-line` gained the console. `~ contract/log-line/process` and `~ decision/process-logs-via-tracing-subscriber` added the console role writing console.ndjson (provisional). These are the line kinds the floor cases assert on.

@history_item n=10 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (amd-eeqadykn, amd-p35d5u47, 5./2. sections) `~ decision/home-read-rule` and `~ decision/home-another-user-may-read-refused` added viola console's exit-1 home pair with no line; `+ contract/strict-modes-refusal/console`. These console refusal outcomes stand unchanged under this chunk's key-dispatch edit.

@history_item n=11 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — (amd-rseb4e6d, 10. Quality Gates) `+ decision/boot-paths-declared-once`, viola console's start passing through the entry point without the shared start (the operator's own answer). Not to be disturbed by the floor dispatch in `src/console/mod.rs` `run`.

@history_item n=12 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (amd-trdsiny2, 6. E2E Test Strategy) `~ decision/hint-names-its-cause` except: boot-time-unread of viola up is held by its unit pair alone. Added `+ decision/window-reopen-proven-live`: a real re-open by viola up is proven only by the gated live reading R4, and R4b refuses first until granted; its rehearse form reads windows from the instance's own record. This chunk's F7 keeps R4b's live arm unfired, with its grant refusal first and its rehearsal green.

@history_item n=13 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (amd-xjvduabe, 6. E2E Test Strategy) `~ decision/window-placement-proven-live`: viola up's re-open on the snapshot's recorded workspace is proven over the fakes only, its live reading gated on R4. A named `viola up <name>` over the fakes proves words and window records alone.

@history_item n=14 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (amd-3276zmh4, amd-duln5oqr, 6./5. sections) added viola up's board scan to `~ decision/strict-modes-before-any-log` and `~ contract/strict-modes-refusal/no-line`: the scan refuses with exit 21 and no line, while the later home-tree check writes a process-exit. Same entry: `+ decision/child-fd-table-read-after-launch-settles` and `+ decision/live-rig-root-outside-repositories`. The named arm in `pick` runs after that scan and must keep this refusal order.

@history_item n=15 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (amd-ajzq5lzc, 7. Test Data & Fixtures) `+ contract/fake-foot/spawn-record`: the fake foot's spawn record, which the tests read. It is the oracle that `tests/cli_up.rs` and the console's `v` revive case read to see whether an instance ended this boot was re-opened.

@history_item n=16 marker=2026-11-24-viola-up
**2026-11-24-viola-up** — (amd-srhfftob, 10. Quality Gates) `+ decision/stand-in-terminal-tree-teardown`: one shared teardown ends a stand-in terminal's tree, since killing a fake agent mid-exit left cut-short coverage profiles. Up/console cases that open stand-in terminals must use it. This bears on the watch on the pre-push fake-agent truncated-profile red this chunk reads.

@history_item n=17 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — (amd-spdabyra, amd-dso4bgod, amd-4pge3xdu, 6./10. sections) ratified `decision/window-reopen-proven-live`, `decision/live-rig-clean-start`, `decision/live-rig-root-outside-repositories` and `decision/stand-in-terminal-tree-teardown` from provisional to standing on the operator's word. These are the R4/R4b and teardown rules this chunk rests on.

@history_item n=18 marker=2026-11-27T19-07-11Z-wrap
**2026-11-27T19-07-11Z-wrap** — (amd-kdqoxynq, amd-ffixlovl, amd-dupejh5f, amd-agpkzu4a, ratified the 2026-11-24-viola-up delegate marks) the viola-up rows (hint-names-its-cause boot-time-unread, window-reopen, placement, board-scan strict-modes, teardown) stand on the operator's own word. The named-up rule change here is an operator answer (F8) and is not a delegate mark.

@history_item n=19 marker=2026-11-27-epoch-5-cleanup
**2026-11-27-epoch-5-cleanup** — (amd-m4g63xof, 6. E2E Test Strategy) `+ decision/r2-refuses-before-anything-starts`: the gated R2 live-reading script refuses an unfit desktop or scratch with its own verdict line before any start. This is the precedent for `scripts/r4-up.sh after`'s grant refusal staying its first act (F7).

@history_item n=20 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — (amd-h4gpb7h6, 1. Test Scope Summary) `~ decision/real-claude-local-only` added "the gated live-reading scripts" as a local-only route to the real claude, never in CI. R4b's live arm is such a script: it is built and not fired here, and only its rehearsal and grant-refusal probe run.

@history_item n=21 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — (amd-s7tr7co2, amd-4e674c4h, amd-yyjvnoux, 7./5./8. sections) added foot, the terminal stand-in, to `~ decision/fake-agent-on-test-path`, `~ decision/fake-agent-as-claude` and `~ decision/fakes-for-external-services`: the fake agent serves foot by its own file name. `cli_up`'s named and unnamed cases re-open windows through this fake only.

@history_item n=22 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — (amd-tveox2hq, amd-kmpo2mdb, amd-gjhi22be, 3. Test Harness Contract) `~ decision/root-wait-bound` moved root waits from 7 s to 12 s, below the 15 s mutants kill (was 10 s) and cargo-mutants' 20 s floor; `~ decision/within-7s-wait-bound` set WITHIN = 12 s; `~ decision/mutants-kill-below-cargo-mutants-timeout`. These bound every wait in the new floor and named-up cases.

@history_item n=23 marker=2026-09-29-h2-conpty-resize-probe
**2026-09-29-h2-conpty-resize-probe** — (amd-a37pb7qh, Module ↔ PTY) set the rule that a test writing a key after a resize sends it only once the child reports the new size; it is today's `decision/key-after-resize-waits-for-size`, with guard `spawn_runs_a_raw_child_that_sees_its_size_a_resize_and_its_own_exit_code`. The floor cases resize the console below 80x24 and then press keys, so each key waits for the resized screen, never a timer.

@history_item n=24 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — (amd-gmfayvoq, 5. Integration Test Strategy) `~ decision/key-after-resize-waits-for-size` except: only the live rig's KR arm types a key right after a resize, since that is what it measures. Every other test, the console floor cases included, waits for the new size.

@history_item n=25 marker=2026-11-13-rows-proposal-rule-work
**2026-11-13-rows-proposal-rule-work** — (amd-ciejjklm, 5. Integration Test Strategy) `~ decision/pty-tested-on-real-openpty`: a resize is read from the child's own size report alone, with no key written after it. PTY resize tests here follow this form.

@history_item n=26 marker=2026-09-26-local-linux-pre-push-gate
**2026-09-26-local-linux-pre-push-gate** — (amd-fowpbqhq, Module ↔ PTY) the pump's resize baseline is the spawn size, so a resize landing before the pump's first look still reaches the child; it is today's `decision/resize-baseline-is-spawn-size`. This is a trap for the console's own size read ahead of the press in `run`: a resize below the floor right at start must still be seen.

@history_item n=27 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (amd-con7cy2d, 6. E2E Test Strategy) a stale holder refuses a start exit 1 with `stale-heartbeat` (was already-live); a frame verb against a stale instance reads `instance-dead`; `Frozen` is the stale-case guard. These are the liveness readings (`contract/run-refusal/stale-heartbeat`, `contract/start-exit-1/stale-heartbeat`) that F8's named up must not override: it takes only gone instances.

@history_item n=28 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** — (amd-idgxwnez, §4 viola-state liveness) liveness is `classify(beat_age, same_process)`: a pid or start-time mismatch is gone at any age, and the same process is live at 5.0 s and stale at 5.1 s. This is the root of `contract/instance-liveness/gone` ("whatever the heartbeat's age"), which a named up now keys on alone.

@history_item n=29 marker=2026-11-04-linux-and-macos-parity
**2026-11-04-linux-and-macos-parity** — (amd-c7gfdhws, amd-pgmwvwfm, §5/§6) `Frozen` lives only in `tests/support/frozen.rs`, and the stale-row witness freezes the wrapper and back-dates its heartbeat 60 s. This is the precedent technique that `console_revive_reaches_an_ended_instance` used and now drops under F8; no test file keeps a local copy.

@history_item n=30 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — (amd-dtswm36t, 6. E2E Test Strategy) set `viola revive --json`'s closed exit-1 codes (already-live, no-session, session-live, stale-heartbeat, …) and the start refusals as table rows. The console's `v` and a named up revive through these paths; a gone instance ended this boot must now reach the start rather than a not-taken outcome.

@history_item n=31 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — (amd-3fwhzts6, 2. Test Strategy) a remove-the-guard control that lets a product process start needs a bounded witness spawned through `tests/support/cli.rs` `Running` under `WITHIN`, because one unbounded witness hung for 27 minutes. This applies to any guard-removal control for the floor dispatch or the named arm.

@history_item n=32 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** — (amd-fyqhu6pl, 6. E2E Test Strategy) `+ decision/live-rig-clean-start`: a live rig unsets every inherited VIOLA_* name, and its board reads run with no claude on PATH. R4b's after arm, whose one `viola up --dry-run --json` reads the board, is held to it.
