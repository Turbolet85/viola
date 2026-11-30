@task_prose part=session
A gated wrap of the fleet console's actions: no code, symbol, schema, dependency, config or gate surface changed; no file of the code was reached.
The operator read the console's actions live on the product release build, and the ledger item v2-15 (the console's actions) flips to implemented on that reading.
Read green live: open by o, a pending question by a (pause exit 0 then focus exit 0, the wheel taken by the human with cause manual-pause, then release by r), revive by v then y on a gone row (up exit 0, session-start cause resume on the same session id), the 66-column floor with keys unbound, no key lag; the console process exited 0.
Gates green on the first firing, among them the console-action probe (verb, exit_code) and the console-key probe (count, key) over the diagnostics lines; CI green 7/7 on the operator's push.
One wording is corrected outside obs-plan: v2-15's question clause (one line, no child run) is re-worded in the ledger to pause, then focus, then the wheel line; the sweep found no master site holding the stale clause.
@task_item n=1 part=touches
The console-action diagnostic line (its verb and exit_code fields, one line per action the console runs) was read live and probed green; no field, value or event word moved — a row holding it is confirmed, not changed.
@task_item n=2 part=touches
The console-key diagnostic line (key and count) probed green; no field moved.
@task_item n=3 part=touches
The decision that console actions have no span of their own stands: each action ran an existing verb (open, send, pause, focus, release, up) in its own cli process with its own process log.
@task_item n=4 part=touches
The wheel path's log events: a question answered from the console runs pause then focus, and the wheel line reads holder human cause manual-pause, then release; the pause-and-release events and the human-typing wheel line are exercised, unchanged.
@task_item n=5 part=touches
The CLI process-log file rows for viola focus, viola open and viola up: each was run by a console action and exited 0; the up run by revive re-opened a session with session-start cause resume; no detail code or exit code moved.
@task_item n=6 part=touches
The console role's diagnostics file and its process-exit line (exit_code 0 at the operator's exit) and the console's panic outcome by role: exercised live, no change.
@task_item n=7 part=touches
The console agents-probe log volume decision: the console ran on the operator's real home for about 26 minutes; no volume was measured and the decision stands as written.
@task_item n=8 part=touches
A test named console_answer_question_draws_one_line_and_runs_nothing does not exist; the standing case is console_answer_question_pauses_then_focuses — a row naming the old case as a guard is stale.
@task_item n=1 part=untouched
CI integration and its gates (secret scan, schema conformance, zero panics, perf jobs, artifact retention): no harness or gate surface changed.
@task_item n=2 part=untouched
SLO invariants and telemetry budgets (hook budgets, heartbeat staleness, error budget): no count, threshold or bound moved.
@task_item n=3 part=untouched
PII scrubbing and compliance rows (redaction, allow-lists, detail-file confinement, never-logged content): no logged field was added or widened.
@task_item n=4 part=untouched
Error capture and panic handling rows (anyhow boundary, panic hook, catch sites, fixed messages): no error path changed.
@task_item n=5 part=untouched
The channel, MCP server, hook, dialog, send, wait and last log and span contracts, and their exit-21 and refusal detail codes: no verb's code moved.
@task_item n=6 part=untouched
The logging stack, service identity, log file location, log format schema, trace context propagation and OTel absences: no dependency, config or schema changed.
@task_item n=7 part=untouched
Run start, revive preflight, adopt, verify and state-recovery rows: the revive read live ran the existing up verb unchanged; the gone row's drawn place is a design matter owed later, not an obs one.
