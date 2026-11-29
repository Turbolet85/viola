@task_prose part=session
The session verified the fleet console's a11y (SC 2.1.1, 2.1.2, 1.4.1, 2.4.7, 3.2.4) by new unit and PTY tests and mended three findings of the operator's live reading (D1, D2, D3).
D1: the console's answer key on a question now runs viola pause, then viola focus on its exit 0, and a wheel line replaces the retired question line; with a child running it reads busy.
D2: the console draws gone rows (instances on the board with no live row) after the wrapped rows, counted by selection and scroll, only the revive key acting; one gone reader of the board read model now serves both the console and viola up's selection, retiring up's own gone classification.
D3: the console's board read runs on a thread of its own, the newest finished read taken at each poll and never waited for; a log grown in place is read from the kept offset, a replaced log read whole.
The R4b rehearsal's verdict line gains resumed=r/n (green needs r equal n and gone=0), and gone widens to every gone instance viola up's rule takes, by each of its four dry-run words.
No event kind, log field, schema, config key, IPC method, socket or env var moved; viola list, list --json and the MCP list item are unchanged.
@task_file n=1 path=crates/viola-state/src/board.rs
what: the state crate's board read model: the strict board scan, the per-instance log pass and its kept offset, and the one gone reader of instances with no live row
@task_file n=2 path=crates/viola-state/src/events.rs
what: the state crate's events.ndjson line reader, its read position and its torn-tail flag
@task_file n=3 path=src/cmd/up.rs
what: the viola up verb: its instance selection rule, its dry-run plan and its exit-1 outcome words
@task_file n=4 path=src/console/fleet.rs
what: the fleet console's board source: the kept per-instance reads and the fleet of live and gone rows
@task_file n=5 path=src/console/mod.rs
what: the fleet console's run loop: the board read thread, the key and action dispatch, and its unit tests
@task_file n=6 path=src/console/action.rs
what: the fleet console's action runner: the child CLI verb spawned per action and the pause-then-focus pair
@task_file n=7 path=src/console/view.rs
what: the fleet console's view state: selection, scroll and the gutter mark
@task_file n=8 path=src/human/console.rs
what: the console's human-rendered lines: the wheel line that replaced the question line
@task_file n=9 path=src/human/fleet.rs
what: the console's fleet body lines: wrapped rows, gone rows and their cells
@task_file n=10 path=src/human.rs
what: the human-rendering module's shared words, the gone word among them
@task_file n=11 path=tests/tui_console.rs
what: the console's PTY end-to-end tests: Ctrl-C below the floor, revive of an ended instance, a booted wrapper and its end
@task_file n=12 path=tests/tui_passthrough.rs
what: the TUI passthrough PTY tests: the revive start adds no viola bytes to the child's terminal
@task_file n=13 path=tests/support/home.rs
what: the integration-test home and wrapper support helpers, a drained stop among them
@task_file n=14 path=scripts/r4-up.sh
what: the operator-fired R4 rehearsal script, test-only: its verdict line grammar (gone and resumed counts) and its header; after implement its header gained a paragraph defining gone by every outcome word of viola up's dry run
@task_item n=1 part=touches
The console-action diagnostic line: D1's answer on a question now spawns two children, pause then focus, one console-action line per child; a refused pause runs no focus.
@task_item n=2 part=touches
The console-frame diagnostic line: its shown and hidden counts now count the gone rows beside the wrapped rows.
@task_item n=3 part=touches
The console-key diagnostic line and its key set: the answer key on a question is now a pause-then-focus pair and only the revive key acts on a gone row; any other key there or with a child running reads busy.
@task_item n=4 part=touches
Console actions having no span of their own: the action runner gained a pair spawn on a thread of its own, still with no span.
@task_item n=5 part=touches
Span not carried into tasks and threads: the console now reads the board on a thread of its own and runs actions on spawned threads.
@task_item n=6 part=touches
Panics caught at every role's catch site and the console's panic outcome by role: the console role gained a board read thread whose panic reaches the run loop as an ended read.
@task_item n=7 part=touches
Reader never heals torn lines and the state crate's synchronous instrumentation: the log pass reads from a kept offset, exposes its position and torn tail, and reads a replaced log whole.
@task_item n=8 part=touches
The state-recovered line (scanned, snapshot-replayed): viola up's selection now reads the one gone reader, which keeps one snapshot read per instance, so a replayed instance writes no second state-recovered line.
@task_item n=9 part=touches
Product readers read the snapshot through replay and no endpoint over a replayed snapshot: the gone reader carries an instance's parent and cwd from the replayed read for viola up.
@task_item n=10 part=touches
viola up's exit-1 process-exit detail and its CLI process-log file: its gone classification was replaced by the one gone reader; its outcome words (would-open, no-session, cwd-missing, session-live) are unchanged.
@task_item n=11 part=touches
Heartbeat file as the liveness signal and the boot-time read: up takes a named instance only when its heartbeat predates the boot, so a gone row ended this boot reads not-taken on revive; named as the operator's fork, nothing built.
@task_item n=12 part=touches
The wheel product event as the audit record and the pause and release wheel path: the console's answer pair now raises the wheel through viola pause, one wheel record held by the human.
@task_item n=13 part=touches
The CLI process-log file of viola focus: the console now runs viola focus after a pause exits 0.
@task_item n=14 part=touches
Dialog text never logged and no telemetry from screen content: the answer pair reads no question or option text.
@task_item n=15 part=touches
No log-crate bridge: its guard name shares the token read_on with the new board read method; a true claim, no change.
@task_item n=16 part=touches
Console agents-probe log volume: the board read moved off the key loop onto its own thread, the newest finished read taken at each poll.
@task_fact n=1 slug=span-trace-coverage
fact: The console's board read thread and the one gone reader of the board read model write no log line of their own; viola up and the console read gone instances through that one reader.
@task_item n=1 part=untouched
viola list, list --json and the MCP list item and their liveness and stale threshold: their bytes are unchanged.
@task_item n=2 part=untouched
The IPC channel, JSON-RPC frames, sockets, endpoints and their refusal words: no method, endpoint, socket or env var added.
@task_item n=3 part=untouched
The event stream and the diagnostic line schema: no event kind, log field or schema key moved.
@task_item n=4 part=untouched
The hook's lines, latency budgets and fail-open rules, and the MCP server's stdout and tools.
@task_item n=5 part=untouched
Send, wait, last and verify paths, their spans, log fields and exit codes.
@task_item n=6 part=untouched
CI gates, secret scan, artifact uploads, perf budgets and the zero-panics gate: no CI step or status shape changed.
@task_item n=7 part=untouched
PII scrubbing, redaction, the detail file and error reporting, and the exporter, OTel and network absences.
@task_item n=8 part=untouched
config.json, log levels, home resolution and diagnostics file modes.
