@task_prose part=session
An unnamed viola up after a reboot now reopens every instance that was live at the shutdown, parents first, and leaves out an instance whose child ended on its own.
The wrapper now writes one new log-only event line, child-exited (source wrapper, data empty), when its child exits cleanly by itself. It prints nothing, writes no process-log line and opens no span, and it wakes no wait.
The one gone reader now decides on child-exited after the newest session-start alone. A session-end no longer decides a gone reading, and the old end-after-last-start replay reader is retired.
The fake agent gains a test-only argv option, session-end-on-term, that fires its recorded SessionEnd on SIGTERM within a 12 s bound. The R4 rehearsal now ends its fleet the way a shutdown does, with a new precondition word no-session-end.
Measured: after a SIGKILL, a multi-threaded wrapper's leader reads as gone while its other threads still hold its listener, so a hook that reaches it reads server-verify-failed. The hook still appends its session-end directly, and no product line changed for this.
No refusal, hint, code word, exit code, colour or printed line format changed.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: edited; the shared core crate (an internal crate) holding the normalised event kinds list and the wait's wake set
@task_file n=2 path=crates/viola-state/src/board.rs
what: edited; the board's log pass, the one gone reader that viola up, the fleet board and the console read (internal crate)
@task_file n=3 path=crates/viola-state/src/replay.rs
what: edited; the events-log replay readers of the state crate (internal crate), one reader retired
@task_file n=4 path=crates/viola-state/tests/state_events.rs
what: edited; the state crate's test over every event kind
@task_file n=5 path=src/cmd/run.rs
what: edited; the viola run wrapper, its pump end and the events-log appends after its child exits
@task_file n=6 path=src/cmd/run/test_cases.rs
what: edited; the wrapper's unit cases, including the hook event kind refusal
@task_file n=7 path=src/cmd/up.rs
what: edited; viola up, its choice of which gone instances an unnamed up reopens
@task_file n=8 path=src/bin/viola-fake-agent.rs
what: edited; the fake agent, the claude stand-in the test suites and rehearsals drive
@task_file n=9 path=src/bin/viola-fake-agent/test_cases_opts.rs
what: edited; the fake agent's argv option cases
@task_file n=10 path=scripts/r4-up.sh
what: edited; the R4 rehearsal of viola up after a reboot, a live reading or a rehearsal
@task_file n=11 path=tests/cli_up.rs
what: edited; viola up's integration cases, driven under an outer PTY
@task_file n=12 path=tests/run_cli.rs
what: edited; viola run's integration cases, including a new case that waits for the killed wrapper's endpoint holder to be gone
@task_file n=13 path=tests/contract_bounded_readers.rs
what: edited; the bounded-readers census check, one boundary row removed
@task_file n=14 path=src/human/fleet.rs
what: edited; the human-mode fleet rendering that reads the board's gone instances, one field renamed
@task_file n=15 path=src/console/mod.rs
what: edited; the fleet console, one line where it reads the board's gone instances
@task_file n=16 path=tests/hook_events.rs
what: edited; viola hook event integration cases, which count the events-log lines after a stopped wrapper
@task_item n=1 part=touches
contract/viola-up-output/instance-line: an unnamed viola up now prints lines for instances that ended under a shutdown and leaves out one whose child exited on its own. The line's format is unchanged, and a named re-open of an exited instance reads live and unplaced.
@task_item n=2 part=touches
decision/run-diagnostics-off-terminal and contract/tui-passthrough/run-diagnostics: the wrapper's new child-exited append runs after its child ends. It prints nothing, writes no process-log line and opens no span.
@task_item n=3 part=touches
decision/zero-viola-bytes-on-the-terminal, contract/tui-passthrough/viola-terminal-bytes and contract/tui-passthrough/own-bytes: the wrapper's new write puts no byte on the terminal. These are rules over the wrapper's pump end, which changed.
@task_item n=4 part=touches
contract/event-line/dialog-expired: the event-line kind set grows by child-exited (source wrapper, data empty), from 18 to 19 kinds. It is log-only and not waking. A hook cannot append it.
@task_item n=5 part=touches
contract/viola-wait/waiting-line and contract/viola-wait/timed-out: the wake set stays at 6. A child-exited line does not wake a viola wait.
@task_item n=6 part=touches
contract/hook-call/server-verify-failed: measured, a hook that reaches a SIGKILLed wrapper whose threads still hold its listener reads server-verify-failed, not unreachable. The hook still appends its session-end directly, and no product line changed.
@task_item n=7 part=touches
contract/instance-unreachable-detail/server-verify-failed and contract/frame-verb-refusal/server-verify-failed: indirect, through the same measurement. A killed wrapper's endpoint can still accept while its leader reads gone.
@task_item n=8 part=touches
decision/time-bounds-fall-on-the-driver and decision/time-bounds-never-on-human: the fake agent gains a 12 s bound. With session-end-on-term it waits that long for an ended input. The bound falls on the test driver, not on the human.
@task_item n=9 part=touches
decision/live-readings-never-gate: the R4 rehearsal now ends its fleet as a shutdown does and gains the precondition word no-session-end. It still prints that it is a rehearsal, not a live reading.
@task_item n=10 part=touches
decision/zero-flakiness: one new case went red twice in CI and passed on the host. The cause was measured, and a wait for the endpoint holder fixed it with no retry.
@task_item n=11 part=touches
decision/boundary-tests-sequenced-on-records: the new run and up cases wait on records (endpoint holder gone, process start gone) before each next step.
@task_item n=12 part=touches
decision/no-assertions-for-internal-crates and decision/mutation-audit-covers-crate-invariants: the new event kind and the gone reader live in internal crates and are pinned by crate unit tests. Five remove-the-guard controls hold: record, clean-only, exit-read, up-rule, hook-kind.
@task_item n=13 part=touches
decision/a11y-runs-in-existing-test-suites and decision/a11y-inside-existing-suites: the new cases were added inside the existing unit, integration and e2e suites, and no new suite was made.
@task_item n=14 part=touches
contract/viola-list-board/order and decision/stale-row-dim: the human fleet rendering's gone reading was renamed from ended to exited. Its printed rows are unchanged.
@task_item n=15 part=touches
decision/console-no-key-trap and the fleet console's rows: the console reads the board's gone instances through the renamed reader. It reads no exited field, and its keys are unchanged.
@task_item n=1 part=untouched
The refusal families of revive, link and unlink, send, plugin install and the MCP frame tools: no refusal word, hint, reason code or exit code was added or moved.
@task_item n=2 part=untouched
The compositor and window bounds (hyprctl read 5 s, open live wait 30 s, respawn reap 10 s, window wait 5 s) and the dialog hold: no product bound moved.
@task_item n=3 part=untouched
Screen-reader targets and the manual Orca and keyboard passes: nothing they read changed.
@task_item n=4 part=untouched
The absences (web or graphical frontend, touch surface, internationalization, user time limit, rendered page): none gained or lost.
@task_item n=5 part=untouched
The a11y CI workflow, its artifact, its driver and the structured violation JSON: the gate shape and the report format are unchanged.
@task_item n=6 part=untouched
viola --help group labels, usage line and served verbs: no verb was added or removed.
@task_item n=7 part=untouched
--json failure documents and fault bodies: no document shape changed.
