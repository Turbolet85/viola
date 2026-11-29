@task_prose part=session
After a reboot, one unnamed viola up reopens every instance that was live at the shutdown, parents first. It leaves out any instance whose child ended on purpose.
The wrapper now appends one log-only child-exited event line (source wrapper, data empty) when its child exits by itself with code 0, read on the process handle. A non-zero exit, a signal, the wrapper's kill, a worker panic or a terminated wrapper append none.
The gone reading now uses that line alone. An instance reads exited only for a child-exited after its newest session-start. A session-end alone decides nothing, and the replay reader of the end after the last start is retired.
The fake agent gains the argv option --session-end-on-term. On SIGTERM it fires its recorded SessionEnd, waits for its hook, drops its registry row and exits 0. An ended input waits up to TERM_WAIT (12 s). The R4b rehearsal now ends its fleet as a shutdown does and gains the red precondition word no-session-end.
After implement, two CI reds on the session-end-on-term case were fixed in the test alone. The case waits until the killed wrapper's endpoint answers no one: a SIGKILLed multi-threaded wrapper's leader reads gone while its threads still hold the listener.
Measured: unit, integration and e2e green; R4a and R4b rehearsals green; five remove-the-guard controls hold; final CI green. The old-rule red side was not re-measured (classifier refusal), and the earlier measured red stands.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: edited. The normalised event kinds and their kind table gain child-exited, so the kind list goes from 18 to 19 and its test is renamed to the nineteen kinds. The wait wake set stays at 6.
@task_file n=2 path=crates/viola-state/src/board.rs
what: edited. The board's log pass, the one gone reader, now reads exited from a child-exited after the newest session-start, and session-end no longer decides. It gains the unit case log_pass_reads_a_child_exit_after_the_newest_start.
@task_file n=3 path=crates/viola-state/src/replay.rs
what: edited. The snapshot replay module loses its reader of the end after the last start, along with that reader's two cases.
@task_file n=4 path=crates/viola-state/tests/state_events.rs
what: edited. The event-line round-trip integration test gets a row for the new kind, so every_kind goes from 17 to 18 rows.
@task_file n=5 path=src/cmd/run.rs
what: edited. The viola run wrapper's child pump end appends one child-exited line after a clean exit of the child on its own handle.
@task_file n=6 path=src/cmd/run/test_cases.rs
what: edited. Unit cases for the wrapper: a hook.event of kind child-exited is refused, and the clean-exit-on-own-handle table.
@task_file n=7 path=src/cmd/up.rs
what: edited. The viola up selection rule: an unnamed up takes a gone instance whose beat came before this boot and that did not exit. The named arm stands. Its up_plan unit cases are updated.
@task_file n=8 path=src/bin/viola-fake-agent.rs
what: edited. The fake agent stand-in for claude gains the argv option --session-end-on-term and its SIGTERM-driven SessionEnd exit, bounded by TERM_WAIT.
@task_file n=9 path=src/bin/viola-fake-agent/test_cases_opts.rs
what: edited. The fake agent's option-parsing unit cases gain the session-end-on-term case and its twelve-second bound.
@task_file n=10 path=scripts/r4-up.sh
what: edited. The R4 live-rig and rehearsal script for re-opening the fleet. It ends its fleet as a shutdown does, gains the precondition word no-session-end, and its instance close also ends the recorded stand-in.
@task_file n=11 path=tests/cli_up.rs
what: edited. The viola up CLI integration suite. An unnamed up takes the shutdown shape and leaves out the own-exit shape and this boot's. An instance whose child exited is started under an outer PTY and ended by Ctrl-C.
@task_file n=12 path=tests/run_cli.rs
what: edited (also after implement). The viola run CLI integration suite. It gains the run_records cases and fake_agent_fires_its_session_end_on_term_after_its_wrapper_ends, which now waits for the killed wrapper's endpoint holder to be gone. A wrapper-terminated case gains an assertion.
@task_file n=13 path=tests/contract_bounded_readers.rs
what: edited. The bounded-readers census of external readers loses one Boundary row, the retired reader of the end after the last start.
@task_file n=14 path=src/human/fleet.rs
what: edited. The human fleet board, a companion: its reading of a gone instance takes the renamed exited field.
@task_file n=15 path=src/console/mod.rs
what: edited. The console, a companion: its reading of a gone instance takes the renamed exited field.
@task_file n=16 path=tests/hook_events.rs
what: edited. The hook events integration suite, a companion: the events log after a stopped wrapper whose child exited by itself holds one more line (4 to 5, then 5 to 6).
@task_item n=1 part=touches
contract/fake-agent-cli/argv-only-options: the fake agent's modes and options gain --session-end-on-term, an argv-only flag.
@task_item n=2 part=touches
contract/fake-agent-exit/exit-triggers: a new exit trigger. Under the option, SIGTERM fires the recorded SessionEnd, waits for its hook, drops the registry row and exits 0. An ended input waits up to TERM_WAIT (12 s) before exiting as before.
@task_item n=3 part=touches
decision/fake-agent-exit-ignores-sighup: under the new option the fake agent also blocks SIGTERM from its first step and takes it on a sigwait thread, alongside ignoring SIGHUP.
@task_item n=4 part=touches
decision/fake-agent-argv-only: the new behaviour is configured by argv alone, which keeps the rule and extends it.
@task_item n=5 part=touches
contract/viola-wait/non-waking-records: child-exited is a non-waking record. Add it beside the activity and wheel records.
@task_item n=6 part=touches
contract/wait/wake-kinds and contract/channel-wait/wake-kinds: the wake set stays at 6 kinds and child-exited is not among them. Any cell that lists the kinds or counts the whole kind set (now 19) moves.
@task_item n=7 part=touches
contract/event-line/round-trip and contract/event-line/source: the event-kind set grows by child-exited, which is written with source wrapper. The round-trip every_kind table goes from 17 to 18 rows.
@task_item n=8 part=touches
contract/event-line/keys and the Event data keys rows: child-exited carries data {} (no data keys). It is a new data-key entry beside link, unlink, question and turn-ended.
@task_item n=9 part=touches
decision/session-end-direct-append: the hook's direct SessionEnd append is now exercised by the fake agent after its wrapper is gone. That append can be lost (lock held, or a dying wrapper takes the frame), but the gone reading no longer reads session-end at all.
@task_item n=10 part=touches
decision/child-exit-read-on-the-process-handle, decision/exit-detected-on-handle and decision/child-exit-by-wait: the new child-exited line is written only for a code-0 exit read on the handle (HandleWait), never on EOF.
@task_item n=11 part=touches
contract/viola-run/child-on-wrapper-kill: a killed or terminated wrapper appends no child-exited. run_child_ends_when_its_wrapper_is_terminated gains that assertion.
@task_item n=12 part=touches
decision/killed-wrapper-endpoint-wait: measured, a SIGKILLed multi-threaded wrapper's leader reads gone by process start while its threads still hold the listener, which still accepts. The session-end-on-term case now waits for holder_gone on the endpoint before it TERMs the stand-in. Its hook then logs channel-unreachable, where the earlier red had server-verify-failed.
@task_item n=13 part=touches
contract/hook-decision/server-verify-failed and contract/unreachable-log-cause/server-verify-failed: after a real shutdown, a hook that reaches a zombie wrapper's still-held listener logs server-verify-failed in place of channel-unreachable, and still appends session-end directly.
@task_item n=14 part=touches
decision/bounded-readers and decision/bounded-readers-keep-the-cap: the census of external readers loses one row, the retired reader of the end after the last start. The board's log pass stays the one gone reader.
@task_item n=15 part=touches
decision/board-on-the-read-rule and decision/snapshot-read-through-replay: the board's gone reader changed its rule (exited from child-exited), and the replay module lost a reader.
@task_item n=16 part=touches
decision/window-reopen-proven-live: the R4 rehearsal now ends its fleet as a shutdown does. Its after phase reads green: live=3, placed=2/2, parents-first, resumed=3/3. It gains the precondition word no-session-end.
@task_item n=17 part=touches
decision/stand-in-terminal-tree-teardown and decision/pid-start-time-verified-kill: the rehearsal's instance close also ends the recorded stand-in after its wrapper. Otherwise a revived stand-in would outlive its TERMed wrapper by up to TERM_WAIT.
@task_item n=18 part=touches
decision/wrapper-drop-guard: Wrapper::stop drops its stamped home and removes it, so a case that reads the events log after a stop must use stop_keep.
@task_item n=19 part=touches
decision/root-wait-bound and decision/within-7s-wait-bound: the fake agent's new TERM_WAIT bound is 12 s. Name it where a row holds the wait bounds.
@task_item n=20 part=touches
decision/bounded-remove-the-guard-witness: five controls (record, clean-only, exit-read, up-rule, hook-kind) each hold. The per-entry timeout key wins over a fired --timeout.
@task_item n=21 part=touches
decision/hook-instance-check-first and decision/hook-tests-real-binary: the hook refuses a hook.event of kind child-exited, because the hook kinds stay five and only the wrapper writes the new kind.
@task_item n=22 part=touches
decision/human-layouts-pinned-by-literal and decision/console-actions-proven-live: the human fleet board and the console read the renamed gone field. They read no exited value, and their output does not change.
@task_fact n=1 slug=7-test-data-fixtures
fact: The fake agent option --session-end-on-term ignores SIGHUP and blocks SIGTERM from its first step. On SIGTERM it fires the recorded SessionEnd, waits for its hook, closes the hooks, drops its registry row and exits 0. An ended input waits up to TERM_WAIT (12 s) for it.
@task_fact n=2 slug=6-e2e-test-strategy
fact: The R4b rehearsal ends each instance as a shutdown does: the wrapper is TERMed and gone, then the stand-in is TERMed and its session-end awaited. If that session-end does not come, it reads red with precondition=no-session-end.
@task_fact n=3 slug=integration-test-strategy
fact: A case that reads an instance's events log after stopping its wrapper takes stop_keep, because a plain stop removes the test home.
@task_fact n=4 slug=unit-test-strategy
fact: A hook-sent event of kind child-exited is refused and never appended. Only the wrapper writes that kind.
@task_fact n=5 slug=5-command-implementation
fact: A SIGKILLed multi-threaded wrapper's leader can read gone by its start time while its other threads still hold an accepting listener. A test that acts on a killed wrapper's absence first waits until its endpoint's holder is gone.
@task_item n=1 part=untouched
The test harness's five commands, status shape, session record and log format do not change.
@task_item n=2 part=untouched
CI workflows, coverage floors, mutation gates, perf budgets and supply-chain gates do not move. No threshold, kill line or tool pin changed.
@task_item n=3 part=untouched
MCP tools, send, answer, release, dialog and wheel contracts are not reached.
@task_item n=4 part=untouched
Strict-modes, socket-directory, home-read and server-identity refusals and their exit codes are unchanged.
@task_item n=5 part=untouched
Recorded claude fixtures, the verify recorder, scrub and hygiene walks, and stamps are not reached. No fixture was recorded.
@task_item n=6 part=untouched
Process log lines and their corr fields are not touched. The new line opens no span and writes no process-log line.
@task_item n=7 part=untouched
The revive and adopt refusal codes and documents are unchanged. Their starts only pass through the same pump end.
