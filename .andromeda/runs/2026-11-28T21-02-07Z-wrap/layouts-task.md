@task_prose part=session
The session shortened the terminal fleet console's key line from 98 to 79 columns so every binding shows whole at the 80x24 frame floor; the words of each binding were abbreviated, the bindings themselves unchanged.
It added a unit test pinning that the key line fits the 80-column floor, and renamed the console run test to say it draws the whole key line at 80 columns.
It added a test-only R4b after phase to the R4 rig: it reads the viola list board after a viola up restore and prints a verdict line of words and counts (live, placed, parents-first order, gone); its live arm refuses as its first act without a grant and refuses on a locked desktop.
It measured that the rig's gone count sees only stale board items, because the board omits gone instances, so an instance up never restored reads nowhere; no product output, verb, flag or exit code changed.
No dependency, schema, config, CI step or master row was edited, and nothing was retired.
@task_file n=1 path=src/human/console.rs
what: the console's key line, the fixed text naming every key binding the terminal fleet console draws, with its unit test
@task_file n=2 path=src/console/mod.rs
what: the terminal fleet console, its frame and key loop, and its run test drawing the frame at the 80x24 floor
@task_file n=3 path=scripts/r4-up.sh
what: the R4 test rig over viola up and the fleet's windows, its after phase reading the board after a restore; a test script, no product surface
@task_item n=1 part=touches
The console frame floor of 80x24: the key line now fits within 80 columns, so the floor draws every binding whole; a row stating what the floor must show, or a width the key line takes, is touched.
@task_item n=2 part=touches
The console fleet drawn as body lines: the key line drawn beneath the fleet body changed its text, so a row describing the frame's lines or the key line's place in it is touched.
@task_item n=3 part=touches
The terminal fleet console as its own surface: its visible key bindings line changed wording, the keys and actions unchanged; a row listing the console's bindings or their labels is touched.
@task_item n=4 part=touches
The viola console verb contract: a row whose cell names the console's keys, its key line or the floor it draws at is touched by the shortened key line.
@task_item n=5 part=touches
No persistent footer: the console's key line is a standing line of the console frame; a row stating that no footer stands, or naming the console as its exception, is reached by the key line's change.
@task_item n=6 part=touches
Words carry every state and plain output: the key line stays plain ASCII with no colour; a row on the console's styling or its colour depth is reached only to confirm it holds.
@task_item n=7 part=touches
Console re-read and redraw on a change: the key line is redrawn as part of the frame; a row on what each redraw writes is reached indirectly through the frame's text.
@task_item n=8 part=touches
The viola list --json document and its liveness: the R4b rig reads the board's live items and parent edges, and found that a gone instance is omitted from it, so the rig's gone count reads stale items only; a row stating the board omits gone instances is the premise read, and stays true.
@task_item n=9 part=touches
The viola list board tree: the R4b rig reads parents-first order from the board's parent edges after a restore; a row on how the tree orders a parent before its child is the order the rig reads.
@task_item n=10 part=touches
The viola up verb contract: the R4b rig judges a restore by reading the board after viola up, parents first; a row on what up restores and in what order is the behaviour the rig reads, unchanged in the product.
@task_fact n=1 slug=surface-console
fact: The console's key line names every binding within 80 columns, so the 80x24 frame floor shows it whole; a binding that would push it past 80 columns takes a shorter label, never a dropped key.
@task_item n=1 part=untouched
The web surface absence: viola still renders no page.
@task_item n=2 part=untouched
The viola send, readback mirror and send refusal contracts: no send output, word column or hint changed.
@task_item n=3 part=untouched
The viola revive and viola run start contracts, their refusals and --json error codes: no start, preflight or refusal changed.
@task_item n=4 part=untouched
The CLI exit codes, the refusal line form, hints and the internal error forms: no code, cause or hint moved.
@task_item n=5 part=untouched
The viola verify output and refusals, viola plugin install output, and viola link and unlink output: none reached.
@task_item n=6 part=untouched
The viola mcp tools and their results, and the hidden mcp verb: no tool changed.
@task_item n=7 part=untouched
The CLI token rendering, colour roles and spacing contracts: the key line takes no token and no colour.
@task_item n=8 part=untouched
The viola list board's human columns, widths, truncation, stale rows and LINKS block: the board's output did not change; only a test rig reads it.
@task_item n=9 part=untouched
The viola wait, viola last, viola switch and wheel verb outputs: none changed.
