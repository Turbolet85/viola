@task_prose part=session
The session verified the fleet console against keyboard, focus, colour and no-trap clauses by tests, and mended three findings of the operator's live reading.
D1: on a question the console's a key now runs viola pause, then viola focus on its exit 0, and a wheel line replaces the retired question line; no question or option text is read.
D2: the console draws gone rows (instances with no live wrapper) after the wrapped rows, counted by selection, with only v acting, which starts viola up for that name as a child.
D3: the console's board read runs on a thread of its own, the newest finished read taken at each poll; a log grown in place is read from the kept offset, a replaced log read whole.
viola up's selection and the console now read one gone reader of the board read model; up's own gone classification is retired.
The R4b rehearsal script's verdict gains a resumed count and a widened gone count read through one up dry run; no IPC method, endpoint, event kind, socket, env var, dependency or config key was added.
@task_file n=1 path=crates/viola-state/src/board.rs
what: the board read model and strict board scan of the state crate; gains the one gone-instance reader and a log pass that resumes from a kept offset
@task_file n=2 path=crates/viola-state/src/events.rs
what: the event log reader with bounded lines and torn-line tolerance; exposes the read position and whether the tail is torn
@task_file n=3 path=src/cmd/up.rs
what: the viola up verb, its selection of instances to revive; now reads gone instances through the board's one gone reader
@task_file n=4 path=src/console/fleet.rs
what: the console's fleet source that reads the board and each instance's event log, now keeping offsets and gone instances
@task_file n=5 path=src/console/mod.rs
what: the viola console run loop, key handling and board read, now on its own thread
@task_file n=6 path=src/console/action.rs
what: the console's action runner that spawns viola verbs as children of its own exe, now the pause-then-focus pair
@task_file n=7 path=src/console/view.rs
what: the console's view state, selection and scroll, now counting gone rows
@task_file n=8 path=src/human/console.rs
what: the console's human-mode lines, the wheel line replacing the question line
@task_file n=9 path=src/human/fleet.rs
what: the fleet body lines of the console in human output, now drawing gone rows and their cells
@task_file n=10 path=src/human.rs
what: the human-mode output module
@task_file n=11 path=tests/tui_console.rs
what: the console's PTY end-to-end tests, Ctrl-C ends and revive of an ended instance
@task_file n=12 path=tests/tui_passthrough.rs
what: the TUI passthrough tests, the terminal belonging to the child, a revived start adding no viola bytes
@task_file n=13 path=tests/support/home.rs
what: the shared test home and wrapper support helpers, a drained stop
@task_file n=14 path=scripts/r4-up.sh
what: the test-only operator-fired R4 rehearsal script for viola up, its verdict grammar and counts only, no id printed
@task_item n=1 part=touches
The console's actions run as children of its own exe: on a question a now runs two children in sequence, viola pause then viola focus only on pause exit 0; on a gone row v runs viola up for that name.
@task_item n=2 part=touches
The console answer prompt reads the dialog kind and id only: the question path no longer prompts, runs pause then focus, and reads no question or option text.
@task_item n=3 part=touches
The console's diagnostics lines hold closed words and counts: one console-action record per child of the pause-then-focus pair.
@task_item n=4 part=touches
A console action child may outlive a quit: the pause and focus children and the up child of a gone row are such children.
@task_item n=5 part=touches
The board holds the home to the read rule and viola list refuses the whole board: the new gone reader reads the strict board scan's own reads, and both viola up and the console read it.
@task_item n=6 part=touches
Readers tolerate torn lines and the event log reader holds bounded lines: the log reader now reports its position and a torn tail, and a log pass resumes from a kept offset.
@task_item n=7 part=touches
Event log rotation keeps modes and offsets: a replaced log (another inode) is read whole, a log grown in place from the kept offset.
@task_item n=8 part=touches
State file readers never write: the gone reader and the offset log pass are new readers of the state tree.
@task_item n=9 part=touches
Every product reader bounded or named: the gone reader and the kept-offset log pass are product readers of the board and the event log.
@task_item n=10 part=touches
viola up checks before its log and before a spawn, and its strict-modes refusal: up's selection now runs through the one gone reader in place of its own gone classification.
@task_item n=11 part=touches
Recorded cwd kept to the snapshot and spawn directory kept in the snapshot only: the gone-instance record carries the recorded cwd and parent in memory for up's selection.
@task_item n=12 part=touches
Self-reported parent authenticates nothing and board lineage shown only when it re-parses: the gone-instance record carries the recorded parent.
@task_item n=13 part=touches
Replayed snapshot runs nothing and frames nothing: up keeps one snapshot read per instance through the gone reader, no second state-recovered line for a replayed one.
@task_item n=14 part=touches
Focus raises only a window of the session's ancestry: the console's answer on a question now runs viola focus; over the fakes a wrapper outside a stand-in terminal reads window-not-found.
@task_item n=15 part=touches
pause and release take from from VIOLA_NAME: the console now runs viola pause on a question.
@task_item n=16 part=touches
Human typing takes the wheel and the wheel event: the console holds the wheel record and draws the wheel line after pause and focus.
@task_item n=17 part=touches
Terminal colour facts choose SGR only and human output escapes controls: the console frame, with a gone row, holds no SGR sequence; gone rows draw recorded CLI version and names.
@task_item n=18 part=touches
Console key reader bounded and closed: keys are no longer blocked by a board read; Ctrl-C ends a prompt left open below the floor and ends with a result shown.
@task_item n=19 part=touches
The terminal belongs to the child and the screen feed is isolated from passthrough: a revived start adds no viola bytes.
@task_item n=20 part=touches
revive and up refusal words cwd-missing, no-session and session-live: the rehearsal's gone count takes every outcome word up's dry run gives a taken instance, would-open among them.
@task_item n=21 part=touches
Refusals hold no paths, pids or ids and tests use their own home: the rehearsal script reads session-start lines as counts only and prints no id.
@task_item n=22 part=touches
Unwrapped agent names are no targets: gone rows are viola's own instances, only v acting, never an unwrapped name.
@task_fact n=1 slug=input-validation
fact: viola up's selection and the console read one gone-instance reader of the board read model, over the strict board scan's own reads, with no second read rule.
@task_fact n=2 slug=data-protection
fact: On a question the console's answer key runs viola pause, then viola focus on its exit 0, reading no question or option text; the question line is retired for a wheel line naming the session.
@task_fact n=3 slug=input-validation
fact: The console reads each instance's event log grown in place from its kept offset, and a replaced log (another inode) whole.
@task_fact n=4 slug=authentication-authorization
fact: On a console gone row only v acts, running viola up for that name as a child of the console's own exe; every other action key does nothing there.
@task_item n=1 part=untouched
The IPC channel, its methods, frames, error codes, peer euid checks and socket directory: no method, endpoint, socket or frame moved.
@task_item n=2 part=untouched
The MCP server, its tools, stdin cap and isError results: the MCP list item is unchanged.
@task_item n=3 part=untouched
The hook contract, hook payload parsing and hook refusals.
@task_item n=4 part=untouched
Dependency security, pins, cargo-deny, zizmor, toolchains and CI workflows: no dependency, tool or CI step moved.
@task_item n=5 part=untouched
Secret management, credential stripping and the live rig rows.
@task_item n=6 part=untouched
viola verify, its probes, stamps and fixture hygiene; viola send and paste text character sets.
@task_item n=7 part=untouched
viola list in human form and under --json and the list document: their bytes are unchanged.
@task_item n=8 part=untouched
Pinned binary placement, plugin install and the Claude home: nothing written there.
