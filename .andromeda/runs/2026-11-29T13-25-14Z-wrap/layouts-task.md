@task_prose part=session
The wrapper now appends one new log-only event line, kind child-exited with empty data, when its child exits by itself with code 0; a non-zero exit, a signal, the wrapper's own kill and a terminated wrapper append none.
The one gone reader of the fleet reads an instance as exited only for a child-exited line after its newest session-start; a session-end line no longer decides any gone reading.
An unnamed viola up now takes every gone instance whose heartbeat predates this boot and whose child did not exit by itself (the shape a graceful shutdown leaves), and leaves out the exit shape and this boot's; a named up takes both as before.
The normalised event kind set grows from 18 to 19; the wait wake set stays 6 and child-exited wakes no wait; a hook cannot append a child-exited kind.
The fake agent gained a test-only argv option that fires its recorded SessionEnd on SIGTERM, and the R4 rehearsal script now ends its fleet as a shutdown does (wrapper first, then the agent, then awaits its session-end); a retired replay reader and its bounded-readers census row are gone.
No human output, refusal word, hint, exit code, JSON document, colour or console key changed.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: the shared core types: the normalised event kinds, their wire words and data keys, the kind table and the wait wake set
@task_file n=2 path=crates/viola-state/src/board.rs
what: the fleet board reader: the one gone reader that reads each instance's events log into a gone instance (live, gone, exited) for viola up and the console fleet
@task_file n=3 path=crates/viola-state/src/replay.rs
what: the events log replay readers; one reader of the end after the last start deleted
@task_file n=4 path=crates/viola-state/tests/state_events.rs
what: the state crate's event-line tests over every kind
@task_file n=5 path=src/cmd/run.rs
what: the wrapper of viola run, revive and adopt starts: the pump that runs the child and records its process exit and the event lines it appends
@task_file n=6 path=src/cmd/run/test_cases.rs
what: the wrapper's unit cases, including the hook.event kind refusal
@task_file n=7 path=src/cmd/up.rs
what: the viola up verb: its plan of which gone instances to reopen, parents first, named and unnamed
@task_file n=8 path=src/bin/viola-fake-agent.rs
what: the fake agent stand-in for claude used by tests and rehearsals, its argv options and its exit triggers
@task_file n=9 path=src/bin/viola-fake-agent/test_cases_opts.rs
what: the fake agent's argv option parsing cases
@task_file n=10 path=scripts/r4-up.sh
what: the R4 up rehearsal script: starts a fake fleet, ends it, runs viola up and reads its green or red line
@task_file n=11 path=tests/cli_up.rs
what: the viola up CLI integration cases
@task_file n=12 path=tests/run_cli.rs
what: the viola run CLI integration cases; edited in implement and twice after it (a failure message, then a wait for the killed wrapper's endpoint)
@task_file n=13 path=tests/contract_bounded_readers.rs
what: the bounded-readers census check: the list of events log readers and their bounds; one row deleted
@task_file n=14 path=src/human/fleet.rs
what: the human fleet rendering that reads the board's gone instances; one line edited for the renamed field
@task_file n=15 path=src/console/mod.rs
what: the terminal fleet console; one line edited for the renamed gone-instance field, the console reads no exited value
@task_file n=16 path=tests/hook_events.rs
what: the hook event integration cases; an events log line count after a stopped wrapper moved
@task_item n=1 part=touches
The viola up verb row: the unnamed up's selection now takes a gone instance whose heartbeat predates this boot and whose child did not exit by itself, and leaves out one whose child exited cleanly on its own and this boot's; a named up takes both. Any cell describing which instances an unnamed up reopens, or naming session-end as the deciding mark, is stale.
@task_item n=2 part=touches
The viola run verb row: the wrapper now appends one child-exited event line after a child's own clean exit; no printed output, start line or exit code changed.
@task_item n=3 part=touches
The viola revive and viola adopt verb rows: their starts go through the same wrapper and append the same child-exited line on a clean own exit; their output and refusals are unchanged.
@task_item n=4 part=touches
The console fleet rows (fleet drawn as body lines, board read off the key loop, re-read and redraw on a change): the console's board read goes through the changed gone reader, a renamed field only; it reads no exited value and draws nothing new.
@task_item n=5 part=touches
The viola list board rows that render gone or stale instances (tree, stale row): the human fleet rendering reads the changed gone instance through a renamed field; no word, column or style moved.
@task_item n=6 part=touches
The viola wait output rows and the MCP wait tool: a new event kind exists but it wakes no wait; the wake set stays 6, so no wait output word changes.
@task_item n=7 part=touches
Any row that counts the normalised event kinds holds 18; it is now 19 with child-exited.
@task_item n=1 part=untouched
The web-spa surface and its absence: viola still renders no page.
@task_item n=2 part=untouched
CLI token rendering, SGR styling, colour depth, TTY detection, banner, spinner, footer and progress-glyph rows: no style or rendering changed.
@task_item n=3 part=untouched
viola send, readback mirror, readback vocabulary, answer and last output rows: no send or readback path changed.
@task_item n=4 part=untouched
CLI exit codes, refusal line form, hints, internal error and json-mode rows: no code, hint or refusal word was added or moved.
@task_item n=5 part=untouched
The frame verb exit-21 hints and instance-unreachable details, including server-verify-failed: the hook's handling of a killed wrapper's endpoint was measured but no product line changed.
@task_item n=6 part=untouched
viola verify, plugin install, link and unlink, switch, help and per-verb help output rows: untouched.
@task_item n=7 part=untouched
The console frame floor, key line and keys-below-the-floor rows: no console key or layout changed.
