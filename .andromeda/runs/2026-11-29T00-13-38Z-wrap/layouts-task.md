@task_prose part=session
The session verified the built fleet console against SC 2.1.1, 2.1.2, 1.4.1, 2.4.7 and 3.2.4 with tests, each guard case green and its control holding; it claims no capability.
It mended three points of the operator's live reading: D1, D2 and D3.
D1: a on a question now runs viola pause and then viola focus on its exit 0, and the wheel line (name, wheel is yours - r returns it) replaces the console's question line, which is retired.
D2: the console draws gone rows (ended instances) after the wrapped rows and before the unwrapped separator, sorted by name, with cells gone, n/a three times, CLI or n/a, and LAST or unknown; the selection and the scroll count them and only v acts on them; viola list, list --json and the MCP list item are unchanged.
D3 (PROVISIONAL, a delegate's technical word): the board read runs on a thread of its own, the console takes the newest finished read at each poll and never waits for one, and a log grown in place is read from the kept offset; viola up's selection and the console now share one gone reader.
The R4b rehearsal verdict gains resumed=r/n (green needs r equal to n and gone=0), with gone widened to every gone instance up's rule takes; the operator's F1, F3, F5 and F6 answers land rows at this wrap, and F2, F7 and F8 go to a new entry.
@task_file n=1 path=crates/viola-state/src/board.rs
what: edited — the board read model: the strict instance scan, the per-instance read with its kept log offset, and the new one gone reader that lists ended instances
@task_file n=2 path=crates/viola-state/src/events.rs
what: edited — the event log line reader: its read position and its torn-tail flag
@task_file n=3 path=src/cmd/up.rs
what: edited — the viola up verb: its selection of gone instances now reads the shared gone reader, and its own gone classification is removed
@task_file n=4 path=src/console/fleet.rs
what: edited — the console's fleet source: the board plus gone instances, with each log re-read from its kept offset
@task_file n=5 path=src/console/mod.rs
what: edited — the fleet console's run loop: the board read on its own thread, the newest read taken at each poll, the key loop, and its unit tests (frame holds no SGR, running line stands across reads)
@task_file n=6 path=src/console/action.rs
what: edited — the console's action runner: the child verb spawned off the key loop, and the pause-then-focus pair for a on a question
@task_file n=7 path=src/console/view.rs
what: edited — the console view state: the selection and scroll over the fleet rows, gone rows included, and the gutter mark on a selected row
@task_file n=8 path=src/human/console.rs
what: edited — the console's human lines: the wheel line that replaces the question line
@task_file n=9 path=src/human/fleet.rs
what: edited — the console's fleet body lines: the row cells, and the gone rows drawn after the wrapped rows
@task_file n=10 path=src/human.rs
what: edited — the human output module: the gone state word
@task_file n=11 path=tests/tui_console.rs
what: edited — the end-to-end console tests in a PTY: Ctrl-C from a prompt left open and with a result shown, and revive of an ended instance
@task_file n=12 path=tests/tui_passthrough.rs
what: edited — the end-to-end TUI passthrough tests: a revive start adds no viola bytes to the child's terminal
@task_file n=13 path=tests/support/home.rs
what: edited — the shared test home and wrapper harness: a stop that drains the terminal
@task_file n=14 path=scripts/r4-up.sh
what: edited — the operator-fired R4 reboot rehearsal script: its verdict line grammar and its after-reboot read
@task_item n=1 part=touches
decision/console-fleet-body-lines takes the gone rows: drawn after the wrapped rows and before the unwrapped separator, sorted by name, cells gone, n/a three times, CLI or n/a, LAST or unknown, counted by the selection and the scroll; with no wrapped row they follow the empty-board line, which stays unchanged (operator's word, D2).
@task_item n=2 part=touches
decision/console-redraw-on-change is stale: the board is now read on a thread of its own, the console takes the newest finished read at each poll and never waits for one, and a log grown in place is read from its kept offset while a replaced log is read whole (D3, PROVISIONAL).
@task_item n=3 part=touches
decision/console-agents-read-off-loop stays as it is; the new board-read-off-the-loop decision stands beside it and does not replace it.
@task_item n=4 part=touches
decision/console-own-surface takes its guard cell: console_run_frame_holds_no_sgr, green, its control holding.
@task_item n=5 part=touches
contract/cli-verbs/console takes F3's addition: the hangup limit of the console, per the operator's answer F3 (keep and record).
@task_item n=6 part=touches
The console's question line is retired; any surface-console row that names the question line drawn in the fleet body is stale, and the wheel line (name, wheel is yours - r returns it) now stands in its place after a on a question.
@task_item n=7 part=touches
decision/console-key-line-fits-floor does not change; F6's label-prefix rule is a new row of another master and stands beside it.
@task_item n=8 part=touches
contract/cli-verbs/up: viola up's selection now reads the same gone reader as the console; its output and its rule for a named instance (taken only when its heartbeat predates the boot) are unchanged here, as F8's change to that rule belongs to a later entry.
@task_item n=9 part=touches
decision/no-spinner holds over the console: while a child runs, the running line stands still across board reads, witnessed by console_run_running_line_stands_across_board_reads.
@task_item n=10 part=touches
decision/words-carry-every-state is extended by the console's gone word: a gone row is told by the word gone and the gutter mark, with no colour.
@task_fact n=1 slug=surface-console
fact: The console reads the board on a thread of its own and takes the newest finished read at each poll, never waiting for one, so a key lands while a board read is held; a log grown in place is read from the kept offset and a replaced log is read whole (PROVISIONAL, a delegate's technical word).
@task_fact n=2 slug=surface-console
fact: Gone rows are drawn by the console alone: viola list, list --json and the MCP list item show no gone row, and on a gone row only v acts, starting viola up on that name.
@task_item n=1 part=untouched
The web surface absence: nothing in this session renders a page.
@task_item n=2 part=untouched
The viola list board and list --json contracts (columns, BAY line, widths, stale rows, links block, rack separator, document): their bytes are unchanged.
@task_item n=3 part=untouched
The viola mcp tools and tool results contracts: no tool, item or result moved.
@task_item n=4 part=untouched
CLI exit codes, the refusal line, internal-error forms, hints and the exit-21 detail and hint contracts: none moved.
@task_item n=5 part=untouched
viola send, wait, last, answer, switch, link, verify and plugin install output and refusal contracts: not reached.
@task_item n=6 part=untouched
viola run and viola revive start, refusal and --json contracts, including the revive refusal words: unchanged; the console only starts the existing viola up verb.
@task_item n=7 part=untouched
CLI token rendering, SGR styling, colour depth and TTY detection decisions: no token or style moved, and the console frame still holds no SGR.
@task_item n=8 part=untouched
decision/console-frame-floor: the 80x24 floor is unchanged; the Ctrl-C tests below the floor witness it and do not move it.
