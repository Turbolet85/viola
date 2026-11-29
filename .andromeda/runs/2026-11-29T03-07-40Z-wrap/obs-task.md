@task_prose part=session
The fleet console below its 80x24 frame floor now acts only on q in the list, Ctrl-C from every mode and a resize; every other key is dropped as the console-key word unbound, an open confirm, answer prompt or editing line kept with its text, the selection and shown result unmoved.
On the editing line below the floor the dropped keys fold into one unbound count line for the read; unbound stays of the closed console-key set, no new word, event or field.
A named viola up now takes any gone instance whatever its heartbeat and its log's end read, including one ended this boot; the unnamed rule is unchanged, a live instance still skips as already-live, a stale one as stale-heartbeat.
The not-taken outcome of viola up now comes only from a name the scan did not hold; its exit 1 and its word stand.
No IPC method, endpoint, event, env var, crate, schema or closed-set count moved; nothing retired; one PTY case renamed to the below-the-floor witness, the scroll window witnessed at the unit layer only.
@task_file n=1 path=src/cmd/up.rs
what: the viola up verb — the reboot re-open selection rule that picks which gone instances are candidates, and its outcomes already-live, stale-heartbeat and not-taken; edited
@task_file n=2 path=src/console/mod.rs
what: the fleet console — its key dispatch, its run loop reading the terminal size each poll, the frame floor and the console-key log words; edited
@task_file n=3 path=tests/cli_up.rs
what: the integration check of the viola up verb over the fake agent; edited
@task_file n=4 path=tests/tui_console.rs
what: the console PTY end-to-end checks — the frame floor, prompts and revive from the console; edited
@task_item n=1 part=touches
The console-key additive field contract: below the frame floor every key but q in the list and Ctrl-C now writes the word unbound, and on the editing line those are folded into one unbound count line per read — a row stating when unbound is written or what the editing-line count line counts is touched.
@task_item n=2 part=touches
The console-frame additive field and any row on the console frame floor: the floor now also gates key dispatch, not only drawing; the size is read ahead of each key read.
@task_item n=3 part=touches
Typed keys never logged and no typed keys in telemetry: still held — the below-the-floor drop writes a closed word, no key byte; a picker checks the row still reads true over the new drop path.
@task_item n=4 part=touches
The exit-1 detail from viola up in process-exit detail: not-taken now comes only from a name the scan did not hold, no longer from a named gone instance the rule left out.
@task_item n=5 part=touches
The CLI process-log file row for viola up and the exit-1 already-live and stale-heartbeat detail codes: unchanged words, but a named gone instance ended this boot is now placed rather than refused.
@task_item n=6 part=touches
Heartbeat staleness and liveness rows as they bear on re-open: a named up ignores beat-before and log-end for a gone instance; stale and live readings still skip it.
@task_item n=7 part=touches
Console log volume and console action rows: a below-the-floor key leaves the mode, its action and dialog as they were, so no console-action line is written for a dropped key.
@task_fact n=1 slug=6-log-coverage
fact: Below the console frame floor only q in the list and Ctrl-C act; every other key is logged as the console-key word unbound, folded on the editing line into one unbound count line per read.
@task_item n=1 part=untouched
Span and trace coverage: no span added, renamed or removed; span chains, span attributes and span kinds stand.
@task_item n=2 part=untouched
Channel, send, wait, dialog, hook and MCP log lines and their refusal codes: no method, cause word or field moved.
@task_item n=3 part=untouched
Error capture, panic lines and panic outcome by role: no catch site, panic record or exit decision changed.
@task_item n=4 part=untouched
PII scrubbing, secret scan, artifact upload and redaction rows: no field admitted, no scan or upload rule moved.
@task_item n=5 part=untouched
CI integration gates, perf budgets, SLO invariants and their thresholds: no gate, budget or count moved; the test total is no master figure.
@task_item n=6 part=untouched
Logging stack, log-file location, service identity, home resolution and diagnostics init order: no sink, path, mode or init step changed.
@task_item n=7 part=untouched
Run start process log, revive preflight and verify lines: the wrapper start path and its detail codes are unchanged.
