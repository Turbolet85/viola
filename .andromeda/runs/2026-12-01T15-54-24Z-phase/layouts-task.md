@task_prose part=chunk
Admits the diagnostics vocabulary the adapter seam needs through Decisions Log entries and the diag-line schema: a new process role beside run, hook, mcp, cli and console; a child subject beside claude-child for an adapter child that is not Claude; emitted-kind words and parser words of the parse-rejected parser enum.
Adds a test that holds the code's event-kind enum equal to the schema's event enum; it adds no emitter, no verb and no new runtime path.
Re-measures the intermittent CI red in the viola wait case wait_human_lines_are_linear (timed out waiting for the session-start record, events 3): what the case waits for and how long, what writes the missing record, and whether the failed run's log names a hook fail-open, a deadline or a late append.
Closes with a cause named by a reading, a mend and a case that fails for that cause, or keeps the item OPEN as a residual naming what a later reading must capture.
@task_file n=1 path=schemas/diag-line.v1.json mark=edits
what: the diag-line schema, the closed word sets of every diagnostics line — edits: the process role enum, the diag-line subject enum, the event enum, the parse-rejected parser enum
@task_file n=2 path=schemas/diag-detail.v1.json mark=edits
what: the diag-detail schema, the detail shape of a diagnostics line — edits: the event enum where it carries the same enum as diag-line
@task_file n=3 path=tests/cli_wait_last.rs mark=re-reads
what: the viola wait and viola last integration cases — the case wait_human_lines_are_linear, the intermittent red the chunk measures, a check of viola wait's human output lines
@task_file n=4 path=tests/support/watch.rs mark=re-reads
what: the test support watcher that waits for the session-start record and reports the events it saw — its wait and its timeout, read to measure the red
@task_item n=1 part=needs
A new diagnostics process role word beside run, hook, mcp, cli and console, the role the hidden viola emit verb writes under; it is a word of the diagnostics lines, not a CLI verb, a help row or a word of any human output.
@task_item n=2 part=needs
A child subject word in the closed diag-line subject enum beside claude-child, naming an adapter child that is not Claude; whether it replaces or sits beside claude-child is left to P3.
@task_item n=3 part=needs
Emitted-kind words (the kinds an adapter's emitter reports) and parser words of the parse-rejected parser enum, the exact set left to P3.
@task_item n=4 part=needs
The equality rule: the code's event-kind enum and the schema's event enum stay equal, held by a new test.
@task_item n=5 part=needs
Indirect, through the diag-line schema: a closed schema word no build can emit leaves the schema with its emitter; only the claude adapter exists, so a word whose emitter is not built may not enter unless P3 closes otherwise.
@task_item n=6 part=needs
Indirect, through every diagnostics line: the NEVER-log floor and the default-deny field rule stand; a new word admits no new logged field.
@task_item n=7 part=needs
Indirect, through the adapter seam: no Claude shape leaves the claude adapter crate and the claude adapter is not widened; the new subject and kind words name no Claude shape.
@task_item n=8 part=needs
The viola wait human output the failing case checks: the waiting line and the lines that follow it written in order, appended and never redrawn, as viola wait prints them for a wrapped instance whose session has started.
@task_item n=9 part=needs
The session-start record viola wait depends on: written on the SessionStart hook, whose delivery since the hook-delivery chunk waits for the wrapper's reply; a hook fail-open detail, a deadline or a late append in the failed run's log is what the measure reads.
@task_item n=10 part=needs
The measure's bounds: never re-run CI for green; no live or loaded run on this host; a mend that only lengthens a wait is a fork for the overseer shown with its measurement; a case that fires the red keeps a failed home.
@task_item n=11 part=needs
Whether the red shares a measured class with the two earlier recorded intermittent reds, or nothing measured joins them.
@task_item n=12 part=needs
The host bound: no real claude, agy, pi or hermes, no live arm of a real-agent script, no window and no mutation run.
@task_standing n=1
convention: a new or changed case over a verb's human output asserts its lines as the contract they are, on stdout and stderr as the verb splits them
home: surface-cli
@task_item n=1 part=not_needed
The web surface: viola renders no page and this chunk adds none.
@task_item n=2 part=not_needed
The terminal fleet console surface — its frame floor, keys, redraw, fleet body lines and off-loop reads; the console stays one existing diagnostics process role and its screen is not touched.
@task_item n=3 part=not_needed
The viola list board and BAY line — columns, widths, truncation, stale rows, links block, colour depth, tree and its --json document; nothing here changes what the board shows.
@task_item n=4 part=not_needed
viola send output, the readback mirror and its vocabulary, and send refusals; no send path changes.
@task_item n=5 part=not_needed
viola run and viola revive start output, refusals, --json error codes and the launch pair usage; the adapter's launch and revive are other entries.
@task_item n=6 part=not_needed
viola verify output and refusals, viola plugin install output, viola link and unlink output, and viola switch output; no such verb changes.
@task_item n=7 part=not_needed
CLI token rendering, SGR styling, colour and TTY expression rules; the chunk adds no styled output.
@task_item n=8 part=not_needed
CLI exit codes, refusal lines, hints and the exit-21 hints and --json details; the chunk adds no refusal and no cause.
@task_item n=9 part=not_needed
The viola mcp tools and their results; no MCP tool is added or changed.
@task_item n=10 part=not_needed
viola --help output and per-verb usage, verb groups and the setup row; the hidden viola emit verb is not built here and adds no help row.
