@task_prose part=session
The session verified the built fleet console against SC 2.1.1, 2.1.2, 1.4.1, 2.4.7 and 3.2.4 and the head's clauses through new tests: the gutter mark on a selected row past the columns, a console frame that holds no SGR, a running line that stays put across board reads (no spinner), Ctrl-C ending the console from a prompt left open below the floor and with a result shown, and no viola bytes on the terminal when a revived child starts.
It mended three findings from the operator's live reading. D1: on a question, the a key now runs viola pause and then viola focus, and the line naming the session that holds a question is retired in favour of the wheel line (name, then wheel is yours - r returns it).
D2: the console draws gone rows after the wrapped rows and before the unwrapped separator, sorted by name. Each shows the word gone, takes part in selection and scrolling, and responds only to v. viola up and the console now read a single shared reader of gone instances.
D3: the console reads the board on a thread of its own and takes the newest finished read at each poll without waiting, so keys are never blocked by a read. A log that has grown in place is read from the kept offset. D3 is provisional on a delegate's technical word.
The R4b rehearsal verdict gains resumed=r/n, and green needs gone=0 and r equal to n. gone now also counts every gone instance that viola up's rule takes, whichever of its four dry-run words it gets.
The operator's answers F1, F3, F5 and F6 land as rows at this wrap. F5 moves the console's no-key-trap decision from provisional to standing. F6 adds a label-prefix rule with no guard. No capability is claimed, the record goes complete, and the list output, the list --json document and the MCP list item are unchanged.
@task_file n=1 path=crates/viola-state/src/board.rs
what: edited; the board read model, which now holds the single reader of gone instances and reads a log from a kept offset
@task_file n=2 path=crates/viola-state/src/events.rs
what: edited; the event log line reader, which now reports its position and a torn tail
@task_file n=3 path=src/cmd/up.rs
what: edited; the viola up verb's instance selection, which now classifies gone instances through the one shared reader
@task_file n=4 path=src/console/fleet.rs
what: edited; the fleet console's board source, which holds the wrapped rows and the gone instances and re-reads a grown log from its offset
@task_file n=5 path=src/console/mod.rs
what: edited; the fleet console's run loop, with the board read on its own thread, the key handling, and the unit cases for no SGR, the steady running line and keys landing during a held read
@task_file n=6 path=src/console/action.rs
what: edited; the fleet console's one action at a time, including the pause-then-focus pair run on a question
@task_file n=7 path=src/console/view.rs
what: edited; the fleet console's view and selection, which carries the gutter mark and moves over gone rows
@task_file n=8 path=src/human/console.rs
what: edited; the fleet console's fixed human lines, where the wheel line replaces the question line
@task_file n=9 path=src/human/fleet.rs
what: edited; the fleet console body lines, including the gone row's cells (the word gone, n/a, CLI and LAST)
@task_file n=10 path=src/human.rs
what: edited; the human output module that exports the console's gone word and wheel line
@task_file n=11 path=tests/tui_console.rs
what: edited; the fleet console PTY suite, with the Ctrl-C (no key trap) cases and the case reviving an ended instance
@task_file n=12 path=tests/tui_passthrough.rs
what: edited; the viola run TUI passthrough boundary suite, with the case checking that a revive start adds no viola bytes
@task_file n=13 path=tests/support/home.rs
what: edited; the shared test harness's wrapper runner, which gains a stop that drains the terminal output
@task_file n=14 path=scripts/r4-up.sh
what: edited; the operator-fired R4 rehearsal script, whose verdict line and header grammar gain resumed and the widened gone count
@task_item n=1 part=touches
decision/console-selection-by-gutter-mark: its guard cell takes view_selected_row_past_the_columns_keeps_its_gutter (SC 2.4.7). A selected gone row also carries the gutter mark.
@task_item n=2 part=touches
decision/tui-terminal-belongs-to-child: its guard cell takes tui_revive_start_adds_no_viola_bytes, which checks that a revive start writes no viola bytes on the child's terminal.
@task_item n=3 part=touches
decision/console-no-key-trap: the operator's F5 answer moves its state from provisional to standing, with its words kept. F1 leaves it true, since Ctrl-C works from every mode. It is witnessed by the new SC 2.1.2 cases, where Ctrl-C ends the console from a prompt left open below the floor and with a result shown.
@task_item n=4 part=touches
decision/no-spinners: F6 option 2 was not taken, so its words do not change. The steady running line now has a witness, console_run_running_line_stands_across_board_reads. The new label-prefix rule stands beside it.
@task_item n=5 part=touches
decision/human-keystrokes-never-blocked: indirect, through D3. The console's board read runs on its own thread and is never waited for, so a key lands while a read is held. This is provisional on a delegate's word.
@task_item n=6 part=touches
decision/critical-path-dialog-answer: D1 changes how a question is answered from the console. The a key runs viola pause, then viola focus on its exit 0. With a child running, a reads busy.
@task_item n=7 part=touches
decision/critical-path-human-takes-wheel: after the pause-then-focus pair, the console shows the wheel line (name, then wheel is yours - r returns it) in place of the question line. End to end over the fakes, the focus exit 0 is witnessed only by a unit case.
@task_item n=8 part=touches
decision/fixed-cli-strings-pinned, decision/fixed-cli-strings-pinned-by-literal and decision/fixed-copy-from-design: the console's question line and its literal pins are retired. The wheel line is a new fixed string from the operator's own word.
@task_item n=9 part=touches
decision/colour-second-cue-only, decision/no-information-by-colour-alone and decision/state-carried-by-printed-word: a gone row carries its state by the printed word gone with no colour. The console frame holds no SGR over a gone row, a stale row and a pending permission (SC 1.4.1, console_run_frame_holds_no_sgr).
@task_item n=10 part=touches
decision/word-beside-every-sgr, decision/sgr-beside-its-word and decision/stale-row-dim: indirect. The console's frame was measured to hold no SGR at all, including on a stale row, while the dim on stale rows stays a viola list rule.
@task_item n=11 part=touches
decision/live-readings-never-gate: the operator's live re-readings of D1, of D2 and of D3's feel on a release build are owed at a moment he names. They gate nothing, and the record goes complete without them.
@task_item n=12 part=touches
decision/a11y-inside-existing-suites and decision/a11y-runs-in-existing-test-suites: the session's SC witnesses landed as unit and PTY cases inside the existing console and passthrough suites, with no a11y suite of their own.
@task_item n=13 part=touches
decision/boundary-tests-sequenced-on-records and decision/zero-flakiness: indirect. The new console cases send each key only once the previous mode's screen stands, bounded with no sleep. A lone ESC read together with the next key decodes as one Alt sequence.
@task_item n=14 part=touches
contract/viola-up-output/instance-line: indirect. viola up's gone classification is replaced by the one shared reader. Its dry run reports a taken gone instance as would-open, no-session, cwd-missing or session-live. An instance that ended this boot still reads not-taken, a fork owed to a later entry.
@task_item n=15 part=touches
The 5-keyboard-navigation overview hands the terminal console's keyboard reach to the route entry Fleet a11y verification. That entry is this session: SC 2.1.1 is now witnessed by the console and passthrough suites passing whole, and SC 2.1.2 by the Ctrl-C cases.
@task_fact n=1 slug=11-a11y-anti-patterns-never-do-these
fact: The fleet console's label-prefix rule (the operator's F6 answer, option 1, his own word, not provisional) stands as its own row beside the no-spinners decision. It states what is built and names no guard, because the prefix case was not built.
@task_fact n=2 slug=6-visual-design-verification
fact: The fleet console's frame holds no SGR sequence at all, even over a gone row, a stale row and a pending permission (SC 1.4.1). Every state on the console is carried by its printed word.
@task_fact n=3 slug=6-visual-design-verification
fact: A gone row on the fleet console is marked by the printed word gone, with n/a in the cells it cannot fill and no colour. When selected, it carries the same gutter mark as any other row.
@task_fact n=4 slug=5-keyboard-navigation
fact: Board reads never block the fleet console's keys: the board is read on its own thread, and the newest finished read is taken at each poll without waiting (SC 2.1.1). This is provisional on a delegate's technical word until the operator's own.
@task_fact n=5 slug=5-keyboard-navigation
fact: On a gone row of the fleet console, only v acts, starting viola up for that name. Every other action key does nothing there, while selection and scrolling still count the row.
@task_item n=1 part=untouched
The CLI refusal, exit-code, code-word, fault-body and --json failure contracts: no refusal word, hint, exit code or failure document changed.
@task_item n=2 part=untouched
The viola list board contracts and decisions (caption, order, colour, empty board, unwrapped separator, stale-row escape sequences, NAME truncation): the bytes of list, list --json and the MCP list item are unchanged.
@task_item n=3 part=untouched
The viola revive --json and revive human refusal contracts, the start-refusal and holder-refusal contracts, and the revive --list output: none of their words or documents moved.
@task_item n=4 part=untouched
The hook-call, frame-verb, MCP frame-tool and instance-unreachable detail contracts, along with the plugin, IPC and socket rules: no IPC method, endpoint, event kind, socket, port or env var was added.
@task_item n=5 part=untouched
The CI integration and SLO budget decisions (GitHub Actions workflow, coverage suite, no artifact of its own, gate breach fails the build, no retries): no CI step, gate threshold or status shape changed, and CI ran green 7 of 7.
@task_item n=6 part=untouched
The screen-reader targets and setups (Orca with GNOME Terminal, Orca with foot) and the manual keyboard and Orca passes: no manual pass ran and none was redefined.
@task_item n=7 part=untouched
The absences (web or graphical frontend, rendered page, touch surface, internationalization, user time limit) and the WCAG conformance and compliance-regime decisions: still true, and no capability is claimed.
@task_item n=8 part=untouched
The time-bound decisions (dialog hold, hyprctl read, open live wait, window wait, respawn reap) and config.json dialog_hold_s: no bound or value moved.
@task_item n=9 part=untouched
The viola link, unlink, switch, verify and wait output contracts and the plugin install output: those verbs were not changed.
