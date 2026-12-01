@task_prose part=chunk
The `viola hook` event path stops notifying `hook.event` fire-and-forget: it sends it as a channel request bounded by the hook's 750 ms deadline and exits only once the wrapper answers after appending the event to the events log.
Two back-to-back hook events then land in the events log in the order their hooks ran, mending the product hook-order race.
Past the deadline or with no answer the hook fails open as today (exit 0, no stdout or stderr byte) and records a new, closed fail-open detail word on its hook-decision / delivery line.
It adds a deterministic test that forces the interleaving, failing on today's tree for the race's own reason and passing once the hook waits; the existing strict-order stop-failure case is kept unedited as the witness.
At P3 it re-reads the wrapper's existing null reply to a `hook.event` request, the dialog tiers' already-waiting path, the hook's time budget and the five standing wire rows it re-writes to the request form.
@task_file n=1 path=src/cmd/hook.rs mark=edits
what: the `viola hook` verb, the hidden hook entry the agent CLI calls on each event, its delivery to the wrapper over the channel and its fail-open floor — edits: the `deliver` path, its deadline and its fail-open arm
@task_file n=2 path=src/cmd/run.rs mark=re-reads
what: the wrapper's channel server reply to a `hook.event` request, `null` after the append to the events log, read back as the acknowledgement the hook waits on
@task_file n=3 path=tests/hook_events.rs mark=re-reads
what: the hook events test suite, its case `hook_stop_failure_names_the_cause_of_each_cli_error_word` kept with its strict order as the witness of the hook-order race
@task_item n=1 part=needs
The `viola hook` verb's event delivery: `hook.event` sent as a channel request in place of a notification, waiting for the wrapper's reply before the hook exits.
@task_item n=2 part=needs
The hook's deadline of 750 ms: the request is bounded by it, and the awaited append must fit under it and under the spine hook deadline and budget.
@task_item n=3 part=needs
A new fail-open arm of the hook: a request unanswered within the deadline, or no answer at all, exits 0 with no stdout or stderr byte; nothing else on the fail-open floor changes.
@task_item n=4 part=needs
A new closed fail-open detail word recorded on the hook's hook-decision / delivery log line for a hook past its deadline.
@task_item n=5 part=needs
The wrapper's existing `null` reply to a `hook.event` request, given after the append, as the acknowledgement the hook waits on; what the wrapper appends and the events log's line shape stay as they are.
@task_item n=6 part=needs
The boundary widening the operator's word covers: a reply now crosses back from the wrapper to the hook on the event path; any further widening is asked and stops.
@task_item n=7 part=needs
The order of two back-to-back hook events in the events log, which the wrapper's running-turn mark and fired-wake relabel of a wheel take read.
@task_item n=8 part=needs
Indirect, through the hook's fail-open floor: the hook is a CLI verb that never prints a refusal line, a hint, a `--json` document or a non-zero exit code; a wrapper gone, paused or unreachable still fails open rather than surfacing an instance-unreachable refusal.
@task_item n=9 part=needs
A deterministic order witness test that forces the interleaving of two hooks (never by luck), failing on today's tree for the race's own reason and passing once the hook waits.
@task_item n=10 part=needs
The test of the new fail-open word: a hook whose request goes unanswered past its deadline exits 0, writes no stdout or stderr byte and records the closed detail word.
@task_item n=11 part=needs
The five standing wire rows re-written to the request form: the channel methods' hook-event row, the hook-event notification row, the wrapper channel methods' hook-event row, the correlation-by-event channel row and the log-event correlation channel-request row.
@task_standing n=1
convention: each new test of a CLI verb's output asserts the exact bytes on stdout and on stderr and the exit code, since the verb's output is a contract.
home: surface-cli
@task_item n=1 part=not_needed
The web surface area: viola renders no page and this chunk adds none.
@task_item n=2 part=not_needed
The console surface area: the terminal fleet console's frame, keys, redraw and off-loop reads are untouched by the hook's delivery.
@task_item n=3 part=not_needed
The board and `viola list` rows (columns, BAY line, truncation, colour depth, links block, stale rows, list `--json`): the chunk changes no listing or what the board reads.
@task_item n=4 part=not_needed
The `viola send` output, readback mirror and send refusal rows: the chunk changes no send, its paste or its read-back.
@task_item n=5 part=not_needed
The `viola wait`, `viola last`, `viola answer` and wheel verb output rows, and the dialog tiers' `hook.dialog` path: none of their output changes.
@task_item n=6 part=not_needed
The `viola run`, `viola revive`, `viola open` and `viola up` start, refusal and `--json` rows: the chunk makes no live start and changes no start path.
@task_item n=7 part=not_needed
The MCP server and its tools and tool results, and `viola emit`: Epoch 3 builds on this delivery, not this chunk.
@task_item n=8 part=not_needed
The `viola verify`, `viola plugin install`, `viola link` / `unlink`, `viola switch` and `--help` output rows, and the CLI token rendering rows for colour, spacing, motion and roles.
