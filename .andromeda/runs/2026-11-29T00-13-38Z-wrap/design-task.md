@task_prose part=session
The session tested the built fleet console against SC 2.1.1, 2.1.2, 1.4.1, 2.4.7 and 3.2.4 and the head's clauses, and wrote tests to witness each one. It claims no capability.
D1, the operator's own word: on a question, a runs viola pause and then viola focus on its exit 0. The wheel line, name followed by wheel is yours - r returns it, replaces the retired question line. A refused pause runs no focus.
D2, the operator's own word: the console alone draws gone rows. They come after the wrapped rows and before the unwrapped separator, sorted by name, and the selection and the scroll count them. Only v acts on one, and v runs viola up with the row's name.
D3, delegate technical and provisional: the board read runs on a thread of its own. The newest finished read is taken at each poll and never waited for, so a key is not blocked by a read. A log that grew in place is read from the kept offset.
viola up's own gone classification is retired. viola up and the console now read one gone reader of the board read model. The R4b rehearsal verdict line gains resumed counts and a widened gone count.
The operator's fork answers land here for F1 only (q narrowed to the list). F2, F7 and F8 are owed to a later entry, and an instance ended this boot still reads not-taken from viola up.
@task_file n=1 path=crates/viola-state/src/board.rs
what: the board read model - the strict board scan, the one gone reader of scanned instances with no row, and the log pass read from a kept offset
@task_file n=2 path=crates/viola-state/src/events.rs
what: the event log reader - a logged line's position and its torn tail
@task_file n=3 path=src/cmd/up.rs
what: viola up - its selection of the gone instances it brings back, now taken from the one gone reader
@task_file n=4 path=src/console/fleet.rs
what: the fleet console's board source - the fleet it reads, wrapped rows plus gone instances, a grown log read from its kept offset
@task_file n=5 path=src/console/mod.rs
what: the fleet console's run loop - its keys, the board read on its own thread, one action at a time, the running line
@task_file n=6 path=src/console/action.rs
what: the fleet console's actions - the CLI verbs a key runs, the pause-then-focus pair on a question
@task_file n=7 path=src/console/view.rs
what: the fleet console view - the selection, its gutter mark and the scroll over the rows
@task_file n=8 path=src/human/console.rs
what: the fleet console's human lines - the wheel line that replaces the question line
@task_file n=9 path=src/human/fleet.rs
what: the fleet console's body lines - the strip rows and the gone rows' cells
@task_file n=10 path=src/human.rs
what: the human output module - its shared words, the gone word among them
@task_file n=11 path=tests/tui_console.rs
what: the fleet console's end-to-end checks over a terminal - keys, Ctrl-C, revive of an ended instance
@task_file n=12 path=tests/tui_passthrough.rs
what: the TUI passthrough checks - the terminal belongs to the child, a revive start adds no viola bytes
@task_file n=13 path=tests/support/home.rs
what: the test home and wrapper support - a wrapper stopped with its terminal drained
@task_file n=14 path=scripts/r4-up.sh
what: the operator-fired R4 rehearsal - its verdict line with the resumed and gone counts
@task_item n=1 part=touches
contract/fleet-console-keys/question goes stale. On a question, a now runs viola pause and then viola focus on its exit 0, and a refused pause runs no focus. The wheel line, name followed by wheel is yours - r returns it, replaces the question line that named the session and no child.
@task_item n=2 part=touches
contract/fleet-console-view/selection goes stale. The selection and the scroll now count gone rows, and a selected gone row keeps its gutter mark. The gutter also holds on a selected row that runs past the columns.
@task_item n=3 part=touches
contract/fleet-console-keys/q goes stale. By the operator's F1 answer, q ends the console from the list. Ctrl-C ends it from every mode.
@task_item n=4 part=touches
contract/fleet-console-keys/ctrl-c is newly witnessed: Ctrl-C ends a prompt left open below the floor, and ends the console with a result shown. The claim stands unchanged.
@task_item n=5 part=touches
decision/console-one-action-at-a-time takes its guard cell, console_run_running_line_stands_across_board_reads. Its rule that any other action key reads busy while a child runs already covers a on a question, so the wording does not change.
@task_item n=6 part=touches
contract/fleet-console-keys/unbound and contract/fleet-console-keys/answer are reached by the gone row. On a gone row only v acts. Every other action key does nothing there.
@task_item n=7 part=touches
decision/console-actions-run-cli-verbs is reached indirectly. a on a question now runs two CLI verbs in turn, pause then focus. v on a gone row runs viola up with the row's name.
@task_item n=8 part=touches
contract/fleet-console-view/last and contract/flight-progress-strip/no-reading are reached by the gone row. Its LAST is the instance's last activity, or unknown. Its live-session cells read n/a, and its CLI reads the recorded version or n/a.
@task_item n=9 part=touches
contract/fleet-console-view/more-line is reached because the scroll and the hidden count now include gone rows.
@task_item n=10 part=touches
decision/wheel-as-words and contract/flight-progress-strip/wheel are reached indirectly. The console's wheel line states, in words, who holds the wheel after an answer to a question.
@task_item n=11 part=touches
decision/colour-only-as-second-cue and decision/colour-carries-meaning are reached indirectly. A gone row is marked by the word gone alone, with no colour. A console frame that holds a gone row, a stale row and a pending permission carries no SGR sequence.
@task_item n=12 part=touches
decision/no-auto-sorting-strips, decision/stable-session-slots and decision/one-strip-per-run-instance are reached indirectly. Gone rows have a fixed place after the wrapped rows, sorted by name. The wrapped rows keep their order.
@task_item n=13 part=touches
decision/stale-strip-dimmed-not-deleted is reached indirectly. A wrapper that ended now stays in the console as a gone row instead of leaving no row.
@task_item n=14 part=touches
contract/viola-up-outcome/not-taken is reached by the fork. A gone row whose session ended this boot reads not-taken when v runs viola up with its name, because up takes a named instance only when its heartbeat predates the boot. The outcome word stands, and F8 owes the change to a later entry.
@task_item n=15 part=touches
contract/viola-up-output/dry-run and the viola up outcome words would-open, no-session, cwd-missing and session-live are reached indirectly. up's selection now reads the one gone reader. A taken gone instance that up cannot open is listed by its refusal word, not would-open. The words themselves do not change.
@task_item n=16 part=touches
decision/fleet-console-not-verb-output is reached indirectly. The gone rows, the wheel line and the threaded board read are console rules, not verb-output rules.
@task_fact n=1 slug=surface-console
fact: The fleet console draws a gone row for each instance the one gone reader finds that has no row. Gone rows come after the wrapped rows and before the unwrapped separator, sorted by name. Their cells are gone in LIVE, n/a three times, the CLI version or n/a, and LAST or unknown. With no wrapped row they follow the empty-board line, which is unchanged. viola list, list --json and the MCP list item draw no gone row.
@task_fact n=2 slug=surface-console
fact: On a gone row only v acts, and it runs viola up with the row's name. No other action key does anything there.
@task_item n=1 part=untouched
The viola list board and table contracts, list --json and the MCP list item: their bytes do not change, and gone rows are the console's alone.
@task_item n=2 part=untouched
CLI exit codes, exit 21 causes, refusal hints, the stderr line forms and the fixed refusal pairs: no verb's refusal or exit code moved.
@task_item n=3 part=untouched
Send readback, the readback box, the send mirror, the auto-verify line and viola wait output: no send, verify or wait path changed.
@task_item n=4 part=untouched
The colour palette, typography, spacing and the CLI colour tokens and decision order: no token or colour was added.
@task_item n=5 part=untouched
decision/no-spinners-in-verb-output and decision/no-spinner: the operator did not take the F6 option that would have changed them, and verb output is untouched.
@task_item n=6 part=untouched
The name sheet's command names and the help verb groups: no verb was added, renamed or freed.
@task_item n=7 part=untouched
absence/console-adopt, absence/web-page-surface, absence/rendered-page and absence/cli-tape: all still hold.
@task_item n=8 part=untouched
viola run, revive, verify, link and unlink output contracts, and the wrapper fault detail: none of their output moved.
