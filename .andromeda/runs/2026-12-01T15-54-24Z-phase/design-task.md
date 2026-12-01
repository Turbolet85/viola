@task_prose part=chunk
Admits the diagnostics vocabulary the adapter seam needs through Decisions Log entries of the masters that own it: a new process role beside run, hook, mcp, cli and console; a child subject for a non-Claude adapter child in the closed diag-line subject enum; emitted-kind words and parser words of the parse-rejected parser enum.
Carries those words into the diag-line schema, and the diag-detail schema where it carries the same enum, and adds a test that holds the code's event-kind enum equal to the schema's event enum.
Adds no emitter and no runtime path; whether a word may enter ahead of its emitter is left to P3.
Folds in the intermittent red of the last CI run: research measures why the viola wait human-lines case timed out waiting for the session-start record, and either names a cause with a mend and a case that fails for it, or keeps the item open as a residual.
@task_file n=1 path=schemas/diag-line.v1.json mark=edits
what: the diag-line schema, the closed vocabulary of the diagnostics log line — edits: the process enum, the subject enum, the event enum, the parse-rejected parser enum
@task_file n=2 path=schemas/diag-detail.v1.json mark=edits
what: the diag-detail schema, the detail words a diagnostics line may carry — edits: the event enum, where the detail schema carries the same enum
@task_file n=3 path=tests/support/watch.rs mark=re-reads
what: the test watch helper that waits for the session-start record, the site of the timed-out panic the CI red is read from
@task_item n=1 part=needs
The diagnostics log line's closed vocabulary gains words (a process role, a child subject, emitted kinds, parser words); any log detail code the plan lists as a contract stays as it is unless a Decisions Log entry admits a word beside it.
@task_item n=2 part=needs
A word written to the diagnostics log is never shown on stdout or stderr of a verb: a new role, subject or kind adds no line, hint or refusal to any human or --json output.
@task_item n=3 part=needs
No internals in errors or hints: a diagnostics word such as a process role, a child subject or a parser name never reaches an unable or hint line.
@task_item n=4 part=needs
The viola wait output's event form and its timed-out and waiting lines, which the intermittent case reads as linear human lines; any mend of the session-start wait keeps those lines as the contract states them.
@task_item n=5 part=needs
The hook verb's exit code and its stderr, since the session-start record's delivery runs through the SessionStart hook that waits for the wrapper's reply; a mend there keeps the hook silent and its exit code as contracted.
@task_item n=6 part=needs
viola run prints nothing while wrapped: a mend of the session-start path adds no line from the wrapper to the terminal the child holds.
@task_item n=7 part=needs
Nothing announces success before confirmation: a wait that times out on a missing session-start record reports the timeout, never an event that was not seen; a mend that only lengthens a wait is a fork for the overseer, shown with its measurement.
@task_item n=8 part=needs
ASCII-only human output and control characters escaped: any new word admitted to the vocabulary that a human view may later print is plain ASCII.
@task_item n=9 part=needs
Unwrapped and non-Claude children: a new child subject sits beside the Claude child subject; whether it replaces it is closed in P3, and no board column, status word or strip is added for it by this chunk.
@task_item n=10 part=needs
The equality test between the code's event-kind enum and the schema's event enum is a new test; it reads the schema and the enum, runs no real agent, no window and no live script.
@task_item n=11 part=needs
Flat CLI verbs and the hidden-verb rule: the new process role names the role a hidden emit verb will write under, but this chunk adds no verb, no help-output line and no verb group.
@task_item n=1 part=not_needed
Brand identity, the strip-board expression, readback box and flight-progress strip rows: the chunk changes no session display.
@task_item n=2 part=not_needed
Colour palette, typography, spacing and iconography rows: the chunk adds no styled or printed element.
@task_item n=3 part=not_needed
The web surface and the rendered-page absence: viola renders no page.
@task_item n=4 part=not_needed
The fleet console's keys and view rows: the chunk touches no console action or view.
@task_item n=5 part=not_needed
Self-validation protocol tests (squint, swap, readback signature): they judge a visual design, which the chunk does not change.
@task_item n=6 part=not_needed
Refusal-code and exit-code rows of revive, run, up, verify, focus, link and adopt, and the send readback words: the chunk adds no refusal, no exit code and no send outcome.
