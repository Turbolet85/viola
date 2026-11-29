@task_prose part=chunk
After a host reboot, one unnamed viola up re-opens every instance that was live at the graceful shutdown, parents first in the existing lineage order, and still leaves out an instance its human ended on purpose in the session.
It adds a NEW signal: the wrapper writes one closed record to the instance's event log when its child exited by itself, cleanly, while the wrapper lived and was not itself ending it; an end with no such record is taken by the unnamed up.
The one gone reader of the board reads that record, the unnamed up selection rule reads it, and the replay helper with no product caller is retired onto that one reader.
The R4b rehearsal ends its fleet the way a shutdown does (wrapper gone first with no line, then the stand-in agent's recorded session-end by the hook's direct append), and its fail side is measured first: the old rule over the new ending reads red.
It claims no capability: v2-12 and v2-28 stay gated by the founder's-host record, whose frozen block keeps its old words.
@task_file n=1 path=src/cmd/up.rs mark=edits
what: the viola up verb, its unnamed selection rule over gone instances and its parents-first order — edits: the pick function's unnamed arm (the named arm stands)
@task_file n=2 path=crates/viola-state/src/board.rs mark=edits
what: the board, the one gone reader read by up and the fleet console alike — edits: the log pass, the gone instance's ended reading, the gone instances list
@task_file n=3 path=crates/viola-core/src/lib.rs mark=edits
what: the core event model, the event kinds the log carries — edits: the EventKind list (one new wrapper-written kind), its data keys, its pinned lists
@task_file n=4 path=src/cmd/run.rs mark=edits
what: the viola run wrapper, its pump over the wrapped child — edits: the write of the new record at the pump's end, after the child's own clean exit
@task_file n=5 path=crates/viola-pty/src/lib.rs mark=edits
what: the PTY seam, the child's exit status as the wrapper reads it — edits: the exit reading, so a signal death is told from a clean exit
@task_file n=6 path=crates/viola-state/src/replay.rs mark=edits
what: the event log replay helpers — edits: the ended-after-last-start reader, retired onto the one gone reader
@task_file n=7 path=tests/contract_bounded_readers.rs mark=edits
what: the bounded-readers contract check, the census of the log's readers — edits: the census witness for the retired replay reader
@task_file n=8 path=src/bin/viola-fake-agent.rs mark=edits
what: the stand-in agent the tests and rehearsals run in place of the real CLI — edits: a new option under which it fires its recorded SessionEnd on SIGTERM
@task_file n=9 path=scripts/r4-up.sh mark=edits
what: the R4b up rehearsal, its after --rehearse arm that ends the fleet before the boot — edits: the end-wrapper and end-pid steps, the order the fleet is ended in
@task_file n=10 path=tests/cli_up.rs mark=edits
what: the viola up CLI tests — edits: the test that the unnamed up leaves out ended or this-boot instances and the named form takes them
@task_item n=1 part=needs
The unnamed viola up selection rule changes: a gone instance with a beat before this boot is taken unless the new clean-exit record stands after its newest session-start; a session-end with no record (the shutdown shape) is taken.
@task_item n=2 part=needs
When the log cannot tell (a session-end and no record), up takes the instance; no new outcome word is added to the viola up outcome words, and an instance it takes reads the existing live or not-live words.
@task_item n=3 part=needs
An instance left out by the unnamed up because the record stands reads as the existing not-taken outcome, in the existing viola up output line order and under --dry-run as the existing would-open or its absence.
@task_item n=4 part=needs
The named form of viola up is not changed: a named instance is taken as before, whatever its last end.
@task_item n=5 part=needs
Parents first: the instances the unnamed up takes open in the existing lineage order.
@task_item n=6 part=needs
The new event kind is wrapper-written, its data closed with one cause only; no free text, no hook-payload field and no CLI reason crosses into the event log, and no boundary is widened.
@task_item n=7 part=needs
The record is written only for a child that ended while the wrapper lived and that the wrapper was not ending (no kill, no switch, no respawn), and only on a clean exit; a signal death or a non-zero exit writes none.
@task_item n=8 part=needs
viola run gains no signal handler, and the wrapper still prints nothing on the terminal while wrapped: the record goes to the event log only.
@task_item n=9 part=needs
The board stays the one gone reader: the new reading lands in its log pass, read by up and the console alike; the console's gone rows read the same list and no console code reads the ended reading.
@task_item n=10 part=needs
The other readers of the session-end kind keep their reading: wait wakes by kind alone, the wrapper's turn state and the switch's late-end screen are unchanged by the new kind.
@task_item n=11 part=needs
The PTY seam's exit reading tells a signal death from a clean exit, so the record can be withheld on a signal death.
@task_item n=12 part=needs
The R4b rehearsal ends its fleet in the measured shutdown order, so it reads red under the old rule (live=0) and can only read green under the new one.
@task_item n=13 part=needs
The stand-in agent's new option fires its recorded SessionEnd on SIGTERM; its default interactive exit stays as it is.
@task_item n=14 part=needs
The up tests pin the new rule: the shutdown shape (a killed wrapper and a direct-append session-end) is taken; the /exit shape (the record standing) is left out.
@task_item n=15 part=needs
Every test start runs under a test-owned home and the test-scoped PATH against fake agents only: no live start, no real claude, no live arm of any rehearsal script, no window opened, moved or closed.
@task_item n=16 part=needs
No capability is claimed: v2-12 and v2-28 stay claimed and gated; the gated record's frozen lines are never re-worded.
@task_standing n=1
convention: each new or changed test of viola up's output asserts the fixed outcome words and the fixed line order, in ASCII, never a new word
home: surface-cli
@task_item n=1 part=not_needed
Brand identity rows (strips, readback box, cocked strip, slots, expression level): the chunk draws nothing new.
@task_item n=2 part=not_needed
Color palette, typography, spacing, iconography and border-radius rows: no colour, type, glyph or column is added or changed.
@task_item n=3 part=not_needed
The web-spa surface: viola renders no page.
@task_item n=4 part=not_needed
Fleet console keys and console actions: no key, action or view of the console changes.
@task_item n=5 part=not_needed
Send readback, send mirror and refusal-hint rows for not-delivered causes: the chunk sends nothing.
@task_item n=6 part=not_needed
viola revive output, refusals and --json codes: revive reads only the session-start chain and is no session-end reader.
@task_item n=7 part=not_needed
viola verify output and refusals: no verify step, stamp or fixture changes.
@task_item n=8 part=not_needed
viola link, unlink, focus, answer, pause and release output and refusal rows: none of those verbs is reached.
@task_item n=9 part=not_needed
Wrapper fault --json detail and wrapper socket rows: the channel and its faults are unchanged.
@task_item n=10 part=not_needed
The hook verb's exit code and stderr: the SessionEnd hook path and its parse are not changed, the reason stays dropped.
@task_item n=11 part=not_needed
Self-validation protocol design tests (squint, swap, readback box signature): no rendered expression changes.
