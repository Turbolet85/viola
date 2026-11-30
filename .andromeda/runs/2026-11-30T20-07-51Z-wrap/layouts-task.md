@task_prose part=session
The session closes viola-0.2.0: it narrows when viola switch reads busy, adds tests the version audit owed, and resolves the carried items by name.
A switch now reads busy only from its request to the new child's session-start, the window a send already used. Before, any standing switch mark read busy, so a second switch right after a first could be refused with turn-running. The refusal order is unchanged.
New tests cover: two switches in a row; the console answering a permission by n and a plan by y; a console answer key read busy while an action runs; up refusing boot-time-unread when it cannot read the boot time; up of an instance whose terminal ends first reading not-live; a parked wait's scope ending on a panic; run --help naming the launch pair.
The socket-directory negative test's frame-verb list grows from 8 to 9 verbs, with switch added. The relied ledger count stays at 29.
Measured: a plan approve is answered on the PreToolUse hook, never on PermissionRequest, so a PermissionRequest plan gets an empty decision body.
Three capabilities flip to verified on the operator's own recorded words. Nothing is retired. No output text, hint, exit code, JSON document or verb changed.
@task_file n=1 path=src/run/send/slot.rs
what: the send slot of the wrapper, which holds the busy read a send and a switch share (turn-running refusal)
@task_file n=2 path=src/run/switch.rs
what: the wrapper side of viola switch, which restarts the child with a new model or effort, with its unit cases
@task_file n=3 path=src/cmd/up.rs
what: the viola up verb, which reads boot time and liveness and refuses boot-time-unread
@task_file n=4 path=src/console/mod.rs
what: the terminal fleet console, with its key loop, answer keys and busy reading while an action runs
@task_file n=5 path=src/run/wait.rs
what: the wrapper side of viola wait, which parks a waiter until a line, a dialog or the turn end
@task_file n=6 path=tests/cli_focus.rs
what: the integration check of viola focus, ending its process trees through the shared terminal helper
@task_file n=7 path=tests/cli_switch.rs
what: the integration check of viola switch output and refusals
@task_file n=8 path=tests/tui_console.rs
what: the integration check of the terminal fleet console, its keys and answers
@task_file n=9 path=tests/cli_up.rs
what: the integration check of viola up output, its not-live refusal, hint and --json document
@task_file n=10 path=tests/cli_output_plain.rs
what: the check of plain CLI output, including viola run --help naming the launch pair
@task_file n=11 path=tests/security_negatives_socket_dir.rs
what: the socket-directory negative check, its list of frame verbs refused with socket-dir-refused (now nine, switch added)
@task_file n=12 path=src/bin/viola-fake-agent/foot.rs
what: the test-only fake agent's stand-in terminal (foot), with a mode file making it exit at once without a child
@task_item n=1 part=touches
contract/cli-verbs/switch: a second switch soon after a first is no longer refused once the first's new child has started. turn-running still applies from a switch's request to its new child's session-start.
@task_item n=2 part=touches
contract/cli-exit-codes/13 (turn-running): the switch window that reads busy is narrower. The code and its meaning are unchanged.
@task_item n=3 part=touches
contract/viola-switch-output/switched and json-ok: now exercised for two switches in a row. Their text is unchanged.
@task_item n=4 part=touches
The frame-verb list at the socket-directory refusal (contract/frame-verb-hints/socket-dir-refused, contract/instance-unreachable-detail/socket-dir-refused): the verbs reaching the wrapper connect are nine with switch. Any row cell listing eight without switch, or counting eight, is stale.
@task_item n=5 part=touches
The frame-verb list at the server-verification refusal (contract/frame-verb-hints/server-verify-failed, contract/instance-unreachable-detail/server-verify-failed): the same nine verbs with switch. Any row cell counting eight is stale.
@task_item n=6 part=touches
The strict-modes frame-verb set (contract/frame-verbs/strict-modes-refused) is a separate set: seven frame verbs (send, wait, last, answer, pause, release, switch) beside link, unlink and focus. Read a count there against that set, not against the nine.
@task_item n=7 part=touches
contract/cli-verbs/up: the boot-time-unread refusal (exit 1, one process-exit boot-time-unread line, nothing spawned) and an instance whose terminal ends first reading not-live (exit 1, gone not-live, the hint, the --json document without the hint) are now tested. Their wording is unchanged.
@task_item n=8 part=touches
decision/permission-request-question-answerable and console answer keys: the console answers a permission with n (deny) and a plan with y (allow). A plan approve is answered on the PreToolUse hook, not PermissionRequest. Any row saying a plan approve is answered on PermissionRequest is wrong.
@task_item n=9 part=touches
Console rows about the key loop and action keys (decision/console-board-read-off-loop, decision/console-agents-read-off-loop): an answer key pressed while an action runs reads busy and starts nothing. This is now tested; the behaviour is unchanged.
@task_item n=10 part=touches
contract/run-revive-usage/pair-after-dashes and contract/viola-verb-help/usage: run --help naming the launch pair is now tested. The text is unchanged.
@task_item n=11 part=touches
contract/cli-verbs/wait and the viola wait output rows: a parked waiter's scope ending on a panic is a test seam only. No wait output or outcome word moved.
@task_item n=12 part=touches
contract/cli-verbs/focus: its test ends process trees through the shared helper. The verb's output is unchanged.
@task_item n=13 part=untouched
The CLI token rendering, SGR styling, colour depth and TTY detection rows: no style, token or colour moved.
@task_item n=14 part=untouched
The viola list board and BAY line rows (columns, widths, truncation, links block, stale rows): the board is not reached.
@task_item n=15 part=untouched
The viola send output, readback mirror and send refusal rows: send's issue, read-back and refusal text is not reached. Only switch's busy read narrowed.
@task_item n=16 part=untouched
The viola revive, viola verify and viola plugin install rows: none of these verbs moved.
@task_item n=17 part=untouched
The MCP tool and MCP result rows, and the link and unlink output rows: no tool, result or link output changed.
@task_item n=18 part=untouched
The console frame floor and key-line layout rows (80x24, key line within 80 columns, keys below the floor): no layout or floor moved.
@task_item n=19 part=untouched
The web surface absence and the deep-link absence: unchanged.
