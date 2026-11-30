@task_prose part=session
The session closes viola-0.2.0 as a version done check: test closures and two small code changes, no schema, config, dependency or harness change.
A switch now reads busy only from its request to the new child's session-start; before, any standing switch mark (one still screening a late session-end) refused a second switch with turn-running. The refusal order and its lines are unchanged.
viola up's boot reading is passed into its inner start step, so a missing boot reading is unit-tested to refuse with process-exit detail boot-time-unread, exit 1, and no terminal spawned.
The socket-directory negatives now run nine CLI frame verbs, switch joining answer, last, link, pause, release, send, unlink and wait (8 to 9); the strict-modes frame set stays seven.
Measured: a plan approve is answered on the PreToolUse hook; a PermissionRequest for a plan gets no decision body. New tests cover console answer keys, up of an instance whose terminal ends first (exit 1, not-live), and a parked wait whose main side panics.
Capabilities v2-28, v2-30 and v2-31 were read from the operator's own recorded words; CI green 7 of 7 with zero panics.
@task_file n=1 path=tests/cli_focus.rs
what: the viola focus integration tests; their spawned process trees now end through the shared test terminal tree-ender, with no direct kill signal
@task_file n=2 path=src/run/send/slot.rs
what: the wrapper's send slot, the busy read behind the turn-running refusal of a send or a switch while a turn or a switch stands
@task_file n=3 path=src/run/switch.rs
what: the wrapper side of viola switch (the switch slot and its refusal order) with its unit cases
@task_file n=4 path=tests/cli_switch.rs
what: the viola switch integration tests; two switches in a row both switch
@task_file n=5 path=tests/tui_console.rs
what: the console's integration tests for its answer actions (a permission denied by n, a plan approved by y)
@task_file n=6 path=src/console/mod.rs
what: the console view's key and action handling; an answer key while an action runs reads busy and starts nothing
@task_file n=7 path=src/cmd/up.rs
what: the viola up verb, its boot-time reading and its boot-time-unread refusal before any terminal spawn
@task_file n=8 path=tests/cli_up.rs
what: the viola up integration tests; an instance whose terminal ends first reads exit 1 not-live
@task_file n=9 path=src/run/wait.rs
what: the wrapper's wait handling (the parked waiter) and its unit cases, now run inside a scope that ends when the main side panics
@task_file n=10 path=tests/cli_output_plain.rs
what: the plain CLI output tests; run's help names the launch option pair
@task_file n=11 path=tests/security_negatives_socket_dir.rs
what: the socket-directory negatives, the guard test running every CLI frame verb against a refused socket directory, its verb list now nine with switch
@task_file n=12 path=src/bin/viola-fake-agent/foot.rs
what: the test-only fake agent's stand-in terminal (foot), gaining a mode file beside its exe that makes it exit at once after its receipts
@task_item n=1 part=touches
contract/socket-dir-refused-exit/codes says the eight CLI frame verbs; the socket-directory refusal now reaches nine, switch among them (count 8 to 9).
@task_item n=2 part=touches
contract/process-exit-detail/server-verify-failed says the eight CLI frame verbs; the server-verification refusal now reaches nine with switch, since switch connects through the same client connect.
@task_item n=3 part=touches
Any other obs-plan row whose cell lists the frame verbs reaching the socket-directory or server-verify refusal as eight, or as send, wait, last, answer, pause, release, link and unlink without switch (the exit-21 socket-dir-refused and server-verify-failed rows, the unreachable-cause rows, the frame-verb process-exit row, the MCP and hook refusal rows) is stale by the same fact.
@task_item n=4 part=touches
contract/process-exit/socket-dir-refused-on-start: a start list naming run and revive only lacks adopt, whose start also refuses with socket-dir-refused (pre-existing, read at this wrap).
@task_item n=5 part=touches
contract/strict-modes-refusal-exit/21 counts six frame verbs; the strict-modes frame set is seven with switch (pre-existing staleness, not this session's change); a frame-verb count reads two sets, nine at the connect refusals and seven at the strict-modes refusal.
@task_item n=6 part=touches
decision/instance-source-per-role lists the cli verbs that take the target argument without switch and focus, which take it too (pre-existing, read at this wrap).
@task_item n=7 part=touches
Rows whose guard cell names security_negatives_socket_dir: the guard keeps its name; its verb list grew to nine.
@task_item n=8 part=touches
contract/send-refused-detail/turn-running and contract/cli-log-file/switch: a switch's turn-running window narrows to its request until the new child's session-start; a refusal still writes send-refused and the switch's process-exit.
@task_item n=9 part=touches
contract/process-exit-detail/boot-time-unread and contract/process-exit-detail/exit-1-up: up with no boot reading refuses boot-time-unread, exit 1, writing no terminal process-start; up of an instance whose terminal ends first reads exit 1 with detail not-live.
@task_item n=10 part=touches
contract/diag-subject/terminal and contract/cli-log-file/up: the terminal process-start is absent on the boot-time-unread refusal.
@task_item n=11 part=touches
Console rows (decision/console-action-untraced, contract/diag-line-fields/console-action, contract/diag-line-fields/console-key): an answer key while an action runs reads busy and starts nothing; the console's deny and plan-approve answers are now tested.
@task_item n=12 part=touches
Hook decision-body rows (contract/hook-stdout/hook-event, decision/hook-stdout-decision-body-only, contract/dialog-log-fields/hook-lines): a plan approve's decision body is written on PreToolUse; a PermissionRequest for a plan gets an empty body.
@task_item n=13 part=touches
Rows ruling over the fake agent used in CI (decision/ci-verify-fake-agent-only): its stand-in terminal gains a test-only mode file seam, no env and no option.
@task_fact n=1 slug=span-trace-coverage
fact: A switch refuses with turn-running only from its request until the new child's session-start; a second switch after that start is not refused, even while the old child's late session-end is still screened.
@task_fact n=2 slug=obs-scope-summary
fact: A plan approval is answered on the PreToolUse hook, whose decision body carries permissionDecision allow; on PermissionRequest a plan approve writes no decision body.
@task_item n=1 part=untouched
The capability matrix flips (v2-28, v2-30, v2-31) and the version close live in the route and matrix, not in any obs-plan row.
@task_item n=2 part=untouched
Log line schema, field names, levels, targets, corr and conn propagation and service identity: no field, event or code was added or renamed.
@task_item n=3 part=untouched
Obs dependencies, the tracing stack, subscriber setup and the banned-dependency rules: no dependency changed.
@task_item n=4 part=untouched
PII scrubbing, redaction, secret scan and artifact upload rows: nothing logged or uploaded changed.
@task_item n=5 part=untouched
CI gates, the zero-panics and schema-conformance gates, perf budgets and their thresholds: unchanged; they ran green.
@task_item n=6 part=untouched
Metrics, SLO and absence rows (exporters, error reporter, OTel, network egress, database): no capability added or removed.
@task_item n=7 part=untouched
The late session-end screen on the appended hook line: unchanged.
@task_item n=8 part=untouched
Config.json keys, the heartbeat and liveness thresholds and the diagnostics file paths and modes: unchanged.
