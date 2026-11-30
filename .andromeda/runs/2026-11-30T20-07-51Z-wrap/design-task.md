@task_prose part=session
The close of viola-0.2.0: the version's last audit items built, the carries disposed by name, and three capabilities (v2-28, v2-30, v2-31) flipped on the operator's own recorded words.
viola switch's busy read narrowed: a switch now stands only from its request to the new child's session-start, so a second switch after the first's new child started is no longer refused turn-running (exit 13); one before that start still is.
The socket-directory frame verbs reached at the instance connect are now nine with switch (was eight in the test list and in rows that list them); the strict-modes frame set stays seven.
viola up's boot reading is passed into its inner step, which refuses boot-time-unread and spawns nothing when no boot reading exists; an up whose terminal ends first reads gone not-live with its hint.
New tests only, no output change: the fleet console answers a permission with n (deny) and a plan with y (allow, on the plan's PreToolUse hook, never PermissionRequest), and an answer key while an action runs reads busy and starts nothing; the parked wait cases end when the main side panics; run --help names the launch pair.
No verb output, colour, glyph, column, hint wording or exit code was changed; no row's guard was renamed.
@task_file n=1 path=tests/cli_focus.rs
what: the integration tests of viola focus (window focus of a wrapped session); now ending its process trees through the shared terminal helper
@task_file n=2 path=src/run/send/slot.rs
what: the send slot of a running instance, the one-at-a-time gate whose busy read refuses a send or a switch with turn-running
@task_file n=3 path=src/run/switch.rs
what: the switch of a session's model and effort inside a running instance, and its refusal order
@task_file n=4 path=tests/cli_switch.rs
what: the integration tests of viola switch, now holding two switches in a row both switching
@task_file n=5 path=tests/tui_console.rs
what: the integration tests of the fleet console, now answering a permission question by n and a plan question by y
@task_file n=6 path=src/console/mod.rs
what: the fleet console (the terminal board, its keys and its one-action-at-a-time rule), with a new unit case for an answer key pressed while an action runs
@task_file n=7 path=src/cmd/up.rs
what: the viola up verb (opening terminals for not-live instances, its outcome words and its boot-time-unread refusal pair)
@task_file n=8 path=tests/cli_up.rs
what: the integration tests of viola up, now holding an instance whose terminal ends first reading not-live with its hint and --json document
@task_file n=9 path=src/run/wait.rs
what: the viola wait waiter inside a running instance (parking until an event or a timeout), its parked test cases now run through a bounded scope
@task_file n=10 path=tests/cli_output_plain.rs
what: the plain-output tests of the CLI's help and human output, now holding run --help naming the launch pair
@task_file n=11 path=tests/security_negatives_socket_dir.rs
what: the socket-directory refusal negatives over the frame verbs, its verb list now nine with switch
@task_file n=12 path=src/bin/viola-fake-agent/foot.rs
what: the test-only fake agent's stand-in terminal (foot), gaining a mode file that makes it exit at once
@task_item n=1 part=touches
contract/log-detail-codes/socket-dir-refused lists eight frame verbs without switch: switch now joins the list (nine), and its start list (run and revive) gains adopt, which also refuses socket-dir-refused at its start.
@task_item n=2 part=touches
contract/log-detail-codes/server-verify-failed lists the same eight frame verbs at the server-verification refusal: switch reaches the same connect, so the list is nine.
@task_item n=3 part=touches
contract/refusal-hints/server-verify says the eight frame-writing verbs: the count is now nine with switch.
@task_item n=4 part=touches
Any other row whose cell counts or lists the frame verbs reached at the socket directory or the server verification (exit-21 causes socket-dir-refused and server-verify-failed, their --json causes, frame verb refusals at the socket directory) is stale where it holds eight or omits switch; a row already saying nine stands. The strict-modes frame set is a different set (seven frame verbs) and does not move.
@task_item n=5 part=touches
Rows on the turn-running refusal (exit 13 and its not-delivered turn-running hint) as it applies to viola switch: a switch is busy only from its request to the new child's session-start; a standing switch whose new child already started no longer reads busy.
@task_item n=6 part=touches
Fleet console answer keys (answer, answer on a question): y on a plan question approves on the plan's PreToolUse hook and reads allow; n on a permission question reads deny; a row saying the plan approve is answered on PermissionRequest is wrong.
@task_item n=7 part=touches
decision/console-one-action-at-a-time: now pinned by a case where an answer key pressed while an action runs reads busy and starts nothing.
@task_item n=8 part=touches
contract/fixed-refusal-pairs/boot-time-unread: viola up with no boot reading refuses with this pair (exit 1, process-exit detail boot-time-unread) and spawns no terminal.
@task_item n=9 part=touches
viola up outcome not-live and its not-live hint: an instance whose terminal ends first reads exit 1, gone not-live, the hint in human mode and the --json document with no hint.
@task_item n=10 part=touches
The help verb groups rows: run --help names the launch pair, now pinned by a test.
@task_item n=11 part=touches
decision/permission-request-question-held: the PermissionRequest question is answered deny by n; a plan approve is not answered on PermissionRequest.
@task_item n=1 part=untouched
Brand identity, the readback box, the flight-progress strip and the send readback rows: no strip, box or readback wording moved.
@task_item n=2 part=untouched
Colour palette, typography, spacing, border radius and iconography rows, including the CLI colour tokens and glyphs: nothing drawn changed.
@task_item n=3 part=untouched
The viola list board and list table rows: the board's columns, widths, escaping and skip counts are unchanged.
@task_item n=4 part=untouched
viola verify output and refusals, and the browser-tools line: the stamps were read, not changed, and verify's output is the same.
@task_item n=5 part=untouched
viola revive --json refusal codes, its --list output and run start refusals other than the socket-directory start list: unchanged.
@task_item n=6 part=untouched
Wrapper fault --json detail, peer reply screening and wrapper socket refused-peer rows: no fault mapping changed.
@task_item n=7 part=untouched
The anti-patterns and self-validation protocol rows, and the web-spa surface absence: no rule there moved.
@task_item n=8 part=untouched
The strict-modes refusal rows and the seven-frame-verb strict-modes count: the strict-modes set is not the connect set and did not change.
