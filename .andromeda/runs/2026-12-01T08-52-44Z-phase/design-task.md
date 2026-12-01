@task_prose part=chunk
viola hook's event path stops notifying hook.event fire-and-forget: it sends hook.event as a channel request and exits only once the wrapper answers after appending the event to the events log, inside the hook's 750 ms deadline.
Two back-to-back hook events then land in the events log in the order their hooks ran; this mends the product hook-order race.
Past the deadline or with no answer the hook fails open exactly as today (exit 0, no stdout or stderr byte) and records one new closed fail-open detail word on its hook-decision / delivery line.
It adds a deterministic witness test of the order and re-reads the strict-order hook stop-failure case, which becomes the witness the product mends; the dialog tiers' hook.dialog path is re-read only to see what it shares.
@task_file n=1 path=src/cmd/hook.rs mark=edits
what: the viola hook verb, its event delivery to the wrapper over the channel and its fail-open floor — edits: the deliver path, its deadline and its fail-open arm
@task_file n=2 path=tests/hook_events.rs mark=re-reads
what: the hook events check hook_stop_failure_names_the_cause_of_each_cli_error_word, kept in its strict order and read as the witness of the mended order
@task_item n=1 part=needs
The hook verb's exit code: a hook whose request goes unanswered within its deadline still exits 0, the same exit as every other fail-open arm.
@task_item n=2 part=needs
The hook verb's stderr and stdout: the new fail-open arm writes no byte to either stream, so the hook verb stays silent toward the CLI that runs it.
@task_item n=3 part=needs
The hook verb as a silent catch site: a missed deadline or an absent reply is caught inside the verb, never surfaced as an error line, a hint, a stack trace or a non-zero exit.
@task_item n=4 part=needs
The new closed fail-open detail word recorded on the hook-decision / delivery log line for a hook past its deadline: one fixed word from a closed set, alongside the existing log detail codes.
@task_item n=5 part=needs
The hook's own colour decision: viola hook prints no styled output, so the CLI colour decision order for viola hook stays as it is with the new arm.
@task_item n=6 part=needs
The wait itself is bounded: the hook may wait on the wrapper's reply only inside its 750 ms deadline, under the spine hook deadline and budget, and never blocks the CLI past it.
@task_item n=7 part=needs
The wrapper's reply to a hook.event request is its existing null reply after the append; the chunk adds no new reply shape and changes nothing the wrapper appends or the events log's line shape.
@task_item n=8 part=needs
A deterministic witness of the order: a new test that forces the interleaving of two closely spaced hook events, fails on today's tree for the race's own reason and passes once the hook waits.
@task_item n=9 part=needs
A test of the new fail-open arm: a hook whose request goes unanswered past its deadline exits 0 with no stream byte and records the new detail word.
@task_item n=10 part=needs
The hook command name stays as it is: no new verb, flag or option is added to viola hook for the wait.
@task_standing n=1
convention: each new hook test drives viola hook as the CLI does and holds its exit code and its silent streams, with no live start of any real agent CLI
home: surface-cli
@task_standing n=2
convention: each new log detail word is a fixed code word from a closed set, never free text and never internals
home: surface
@task_item n=1 part=not_needed
The brand identity rows: flight-progress strips, the readback box, phraseology, session slots and expression level govern what the board and the send readback show, not how a hook delivers an event.
@task_item n=2 part=not_needed
The colour palette, typography, spacing and iconography rows: the hook prints nothing, so no colour token, accent, glyph or column rule reaches its delivery.
@task_item n=3 part=not_needed
The fleet console rows (surface-console): its keys, view and refusals are a separate surface the hook's delivery does not touch.
@task_item n=4 part=not_needed
The viola list board and list table rows: the board's columns, status, skip counts and row escaping are not changed by the order of appends.
@task_item n=5 part=not_needed
The viola send readback, send mirror and send refusal hint rows: the send path and its flight guard are not rebuilt by this chunk.
@task_item n=6 part=not_needed
The viola run, revive, up, verify, adopt, link and wait output, refusal and --json code rows: no verb but the hook changes its output.
@task_item n=7 part=not_needed
The exit-21 causes, strict-modes refusals and wrapper fault --json detail rows: the hook fails open and never reports an instance refusal or a wrapper fault.
@task_item n=8 part=not_needed
The self-validation protocol rows (squint, swap, readback box signature checks): they judge a visual design, not a delivery path.
