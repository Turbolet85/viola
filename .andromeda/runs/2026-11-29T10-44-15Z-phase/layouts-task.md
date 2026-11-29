@task_prose part=chunk
After a host reboot ONE unnamed viola up re-opens every instance live at the shutdown, parents first, and still leaves out one its human ended on purpose.
The wrapper writes a new event kind when its child exited by itself, cleanly, while the wrapper lived; the one gone reader reads it, and a session-end without it is taken.
The PTY seam's exit tells a signal death from a clean exit; the unused replay reader is retired onto the one gone reader.
The R4b rehearsal and the stand-in agent end a fleet the way a shutdown does, and the rehearsal's fail side is measured red first.
@task_file n=1 path=src/cmd/up.rs mark=edits
what: the viola up verb, its unnamed selection rule over gone instances in lineage order — edits: pick
@task_file n=2 path=crates/viola-state/src/board.rs mark=edits
what: the one gone reader, read by up and the console alike — edits: log_pass, GoneInstance.ended, gone_instances
@task_file n=3 path=crates/viola-core/src/lib.rs mark=edits
what: the event kinds of the events log, their data keys and pinned lists — edits: EventKind, its data keys, its pinned lists
@task_file n=4 path=src/cmd/run.rs mark=edits
what: the viola run wrapper and its pump over the child — edits: the pump's end, where the new record is written
@task_file n=5 path=crates/viola-pty/src/lib.rs mark=edits
what: the PTY seam, its child exit status — edits: try_wait and exit_code
@task_file n=6 path=crates/viola-state/src/replay.rs mark=edits
what: the replay reader of the events log — edits: ended_after_last_start, retired
@task_file n=7 path=tests/contract_bounded_readers.rs mark=edits
what: the census check of the bounded log readers — edits: its witness of ended_after_last_start
@task_file n=8 path=src/bin/viola-fake-agent.rs mark=edits
what: the fake agent standing in for claude in tests — edits: a new option firing its recorded SessionEnd on SIGTERM
@task_file n=9 path=scripts/r4-up.sh mark=edits
what: the R4b up rehearsal script, ending its fleet as a reboot would — edits: end_wrapper, end_pid
@task_file n=10 path=tests/cli_up.rs mark=edits
what: the viola up CLI check — edits: up_unnamed_leaves_out_ended_or_this_boot_and_named_takes_them
@task_item n=1 part=needs
The unnamed viola up takes every gone instance live at the shutdown (a beat before the boot and no clean self-exit record), parents first in the existing lineage order, and leaves out one whose clean self-exit record stands.
@task_item n=2 part=needs
The named form of viola up is unchanged: a named instance is taken as today.
@task_item n=3 part=needs
When the log cannot tell (a session-end and no record), up takes the instance; no new outcome word joins the up output or its --json document.
@task_item n=4 part=needs
A new wrapper-written event kind, its data closed, one cause only: its child exited by itself while the wrapper lived.
@task_item n=5 part=needs
The record is written only for a clean exit (status 0) of a child the wrapper was not itself ending: no kill, no switch, no respawn; a child dead by a signal or exiting non-zero writes none.
@task_item n=6 part=needs
viola run gains no signal handler; its start, output and refusals stay as they are.
@task_item n=7 part=needs
The PTY seam's child exit tells a signal death from a clean exit, where today a signal death is lost to code 1.
@task_item n=8 part=needs
The one gone reader carries the new reading for up and the console alike; no second gone reader is added, and the unused replay reader is retired onto it with the bounded-readers census updated.
@task_item n=9 part=needs
The viola hook SessionEnd path and the Claude adapter's parse are not changed: the CLI's reason stays dropped and no hook-payload field crosses into the events log.
@task_item n=10 part=needs
The other readers of the session-end kind keep their reading: viola wait wakes by kind alone, the wrapper's turn state and the switch's late-end screen; the new kind is not a session-end and not a turn-ended outcome.
@task_item n=11 part=needs
The fake agent gains an option under which it fires its recorded SessionEnd on SIGTERM; its interactive exit stays as it is.
@task_item n=12 part=needs
The R4b rehearsal ends its fleet in the measured order: the wrapper gone first with no line, then the stand-in's recorded SessionEnd by the hook's direct append with the channel unreachable, beats set before the boot; the old rule over this ending reads red (live=0) before the new rule is written.
@task_item n=13 part=needs
The up CLI check: the shutdown shape (killed wrapper, direct-append session-end) is TAKEN; the /exit shape (the record standing) is left out.
@task_item n=14 part=needs
Every test start runs under a test-owned home given by the --home global flag and the test-scoped PATH, against fake agents only: no live start, no real claude, no window opened, nothing of the real home read.
@task_item n=15 part=needs
The chunk claims no capability: v2-12 and v2-28 stay gated by their record, whose frozen lines are not re-worded.
@task_standing n=1
convention: a new or changed check of a verb's human output pins its exact lines, as a contract
home: surface-cli
@task_standing n=2
convention: each new CLI test runs the verb under a test-owned home passed by --home
home: surface-cli
@task_item n=1 part=not_needed
The web surface: viola renders no page.
@task_item n=2 part=not_needed
The console's frame floor, keys, key line, q handling and redraw rows: the chunk changes no console drawing or key.
@task_item n=3 part=not_needed
The CLI token rendering, styling, SGR, colour and glyph rows: no output styling changes.
@task_item n=4 part=not_needed
viola send output, readback mirror and readback vocabulary rows, and the send refusals: no send path changes.
@task_item n=5 part=not_needed
viola revive contracts, refusals and --json codes: revive reads only the session-start chain and is not changed.
@task_item n=6 part=not_needed
viola list board and list --json rows, the BAY line: the board's drawing is not changed.
@task_item n=7 part=not_needed
viola mcp tools and tool results, and the MCP hiding rows: no MCP verb changes.
@task_item n=8 part=not_needed
viola verify output and refusals: verify is not reached.
@task_item n=9 part=not_needed
viola link and unlink output, wheel verb output (pause, release), switch output, answer output and plugin install rows: none of those verbs changes.
@task_item n=10 part=not_needed
viola --help and per-verb help rows: no verb, flag or usage line is added.
