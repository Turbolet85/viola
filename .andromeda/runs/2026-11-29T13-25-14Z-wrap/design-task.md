@task_prose part=session
An unnamed viola up after a reboot now reopens every instance that was live at the shutdown, parents first, and leaves out only an instance whose agent ended on purpose.
The wrapper now appends one new log-only event line, child-exited (source wrapper, data empty), when its child exits by itself with code 0; it prints nothing, opens no span and wakes no viola wait. The event kind set grows from 18 to 19 and the wake set stays at 6.
The gone reading of an instance is now decided by that child-exited line after the newest session-start alone; a session-end no longer decides it. A gone instance's ended field is renamed exited, and the session-end-after-last-start reader is retired.
A hook event of kind child-exited is refused: the hook kinds stay the five.
The test-only fake agent gains the argv option --session-end-on-term, and the R4b rehearsal now ends its fleet the way a shutdown does, with a new red precondition word no-session-end.
Measured after implement: a killed wrapper's endpoint can still answer while its leader reads gone, so the product's hook then logs a hook-decision server-verify-failed in place of channel-unreachable and still appends its session-end directly; a lost session-end changes no up reading.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: the normalised event kinds, their wire words and data keys, the full kind list and the kinds that wake viola wait; edited to add child-exited
@task_file n=2 path=crates/viola-state/src/board.rs
what: the board's one gone reader, the log pass that decides a gone instance's reading from its events log; edited so child-exited after the newest start decides it
@task_file n=3 path=crates/viola-state/src/replay.rs
what: the events log replay readers; edited to delete the reader of a session end after the last start
@task_file n=4 path=crates/viola-state/tests/state_events.rs
what: the check that every event kind round-trips through the state events log; edited to list one more kind
@task_file n=5 path=src/cmd/run.rs
what: the viola run wrapper, its child's pump and the end of a wrapped run; edited to append the child-exited line on a clean exit of its own
@task_file n=6 path=src/cmd/run/test_cases.rs
what: the viola run wrapper's unit checks; edited to add the clean-exit and refused-hook-kind checks
@task_file n=7 path=src/cmd/up.rs
what: the viola up verb, its selection of which gone instances an unnamed up opens and its plan; edited so an unnamed up takes a gone instance unless its child exited by itself
@task_file n=8 path=src/bin/viola-fake-agent.rs
what: the fake agent stand-in used by the tests and rehearsals; edited to add a session end fired on SIGTERM
@task_file n=9 path=src/bin/viola-fake-agent/test_cases_opts.rs
what: the fake agent's option parsing checks; edited to add the session-end-on-term case
@task_file n=10 path=scripts/r4-up.sh
what: the R4 up rehearsal script, its fleet ending and its red precondition words; edited to end the fleet as a shutdown does
@task_file n=11 path=tests/cli_up.rs
what: the viola up command-line checks; edited to add a shutdown end, an exit end and this boot's end
@task_file n=12 path=tests/run_cli.rs
what: the viola run command-line checks; edited to add the child-exited records and the fake agent's session end on SIGTERM
@task_file n=13 path=tests/contract_bounded_readers.rs
what: the bounded readers census, one boundary row per log reader; edited to drop the retired reader's row
@task_file n=14 path=src/human/fleet.rs
what: the human-mode fleet rendering over the board's gone instances; edited one line for the renamed exited field
@task_file n=15 path=src/console/mod.rs
what: the fleet console, its view over the board's gone instances; edited one line for the renamed exited field
@task_file n=16 path=tests/hook_events.rs
what: the viola hook event checks over the events log; edited for one more line after a stopped wrapper
@task_item n=1 part=touches
The viola up verb's output: which gone instances an unnamed up opens changed (taken unless the wrapper recorded its child's own clean exit after the newest start), so the up output rows, its line order, its dry-run and would-open lines may be read against the new selection.
@task_item n=2 part=touches
The viola up outcome words, live, not-live and not-taken among them: an unnamed up now takes an instance ended by a shutdown and leaves out one ended by its agent's own exit; check any row that says which instances an unnamed up names.
@task_item n=3 part=touches
The not-live hint of viola up output, where it names the reason an instance was not taken.
@task_item n=4 part=touches
The up command name and the CLI verb output row for viola up, where either says what an unnamed up reopens.
@task_item n=5 part=touches
The fleet console's gone row: the console reads the board's gone instances, whose ended field is renamed exited; the console reads no exited value.
@task_item n=6 part=touches
The viola list board and its stale or gone rows, where a row says what makes an instance read as ended or gone: a session-end no longer decides it.
@task_item n=7 part=touches
The rule that viola run prints nothing while wrapped: the new child-exited write prints nothing, so it holds over the wrapper's new end.
@task_item n=8 part=touches
The viola run and revive output after the child starts and at its end: the wrapper's end of a clean child exit now records one more log line and prints no more.
@task_item n=9 part=touches
The viola wait output event form: child-exited is not a waking kind, so wait never prints it; a row listing what wait prints stays true.
@task_item n=10 part=touches
The log detail code server-verify-failed: a real shutdown that leaves a killed wrapper's endpoint still answering makes the hook log that code in place of channel-unreachable.
@task_item n=11 part=touches
The hook verb's exit code and stderr: the hook now refuses a hook event of kind child-exited; it stays silent.
@task_item n=12 part=touches
Any row naming the count of event kinds (18 becomes 19) or the count of waking kinds (stays 6).
@task_item n=13 part=touches
The adopt and revive starts: they run through the same wrapper end, so a clean exit of their child also records child-exited.
@task_item n=1 part=untouched
Brand identity, colour palette, typography, spacing, depth, border radius and iconography: no colour, glyph, column or style changed.
@task_item n=2 part=untouched
The anti-patterns and the self-validation protocol: no output form, hint or confirmation text changed.
@task_item n=3 part=untouched
The send readback, readback box and viola send mirror rows: no send path changed.
@task_item n=4 part=untouched
The viola verify output and refusals, and the automatic-verify line of run and revive.
@task_item n=5 part=untouched
The viola link, unlink and focus outputs, the placement words and the focus exit-1 codes.
@task_item n=6 part=untouched
The CLI exit codes, the exit 21 causes, the revive json refusal codes and the run start refusals: no code, cause or refusal was added or moved.
@task_item n=7 part=untouched
The colour decision order, colour depth and colour tokens of the CLI, and the strict-modes refusals.
@task_item n=8 part=untouched
The fleet console keys and its one-action rule, and the absence of a web page surface or a console adopt action.
