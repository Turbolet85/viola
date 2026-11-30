@task_prose part=session
The chunk 2026-11-30-version-done-check closes viola-0.2.0: two audit items built, the carries disposed by name, and three capabilities (v2-28, v2-30, v2-31) read as implemented on the operator's own recorded words.
A switch now reads busy only from its request until the new child's session-start; a second switch after a started one is no longer refused turn-running for a late session-end screen, and a switch before the new child's start is still refused exit 13 turn-running.
The socket-directory negatives now run nine frame verbs with switch among them (8 to 9); the refusal order is unchanged, only the busy read narrows.
Tests added for the fleet console's answer keys (n reads deny on a permission, y reads allow on a plan, an answer key while an action runs reads busy and starts nothing), for up's refusal with no boot reading (boot-time-unread), for up of an instance whose terminal ends first (exit 1, gone not-live, its hint, the --json document with no hint), for a parked waiter whose main side panics, and for run's help naming the launch pair.
Measured: a plan approve is answered on the PreToolUse hook, never on PermissionRequest; the test-only stand-in terminal gains a mode file that makes it exit after its receipts; no dependency, schema, crate or spec master changed and nothing retired.
@task_file n=1 path=tests/cli_focus.rs
what: the viola focus integration tests; their spawned process trees now end through the shared terminal tree-ending helper instead of a raw kill
@task_file n=2 path=src/run/send/slot.rs
what: the send slot, which reads whether a send or a switch stands busy; its switch busy read narrowed to the window from a switch's request to the new child's session-start
@task_file n=3 path=src/run/switch.rs
what: the switch of a session's model and effort (the respawn), its refusal order and its busy read; two unit cases added
@task_file n=4 path=tests/cli_switch.rs
what: the viola switch integration tests; a case that two switches in a row both switch
@task_file n=5 path=tests/tui_console.rs
what: the fleet console tests; cases that the answer keys n and y answer a pending dialog deny and allow
@task_file n=6 path=src/console/mod.rs
what: the terminal fleet console, its keys and its action runs; a case that an answer key pressed while an action runs reads busy and starts nothing
@task_file n=7 path=src/cmd/up.rs
what: the viola up verb and its instance line; its boot-time reading passed in so the boot-time-unread refusal is tested
@task_file n=8 path=tests/cli_up.rs
what: the viola up integration tests; a case that up of an instance whose terminal ends first reads gone not-live with its hint and a --json document with no hint
@task_file n=9 path=src/run/wait.rs
what: the viola wait parked waiter; a helper scope and a case that the parked waiter ends when the main side panics
@task_file n=10 path=tests/cli_output_plain.rs
what: the plain CLI output tests (help and output discipline); a case that run's help names the launch pair
@task_file n=11 path=tests/security_negatives_socket_dir.rs
what: the socket-directory refusal negatives over the frame verbs; its verb list takes switch, nine verbs
@task_file n=12 path=src/bin/viola-fake-agent/foot.rs
what: the test-only fake agent's stand-in foot terminal; a mode file beside its exe makes it exit after its receipts with no child
@task_item n=1 part=touches
The frame-verb socket-directory refusal rows (frame verb refusals socket-dir-refused, instance-unreachable detail socket-dir-refused, MCP server frame tools socket-dir-refused): any count or list of the frame verbs reaching the socket directory now holds nine with switch; a cell saying eight or listing them without switch is stale.
@task_item n=2 part=touches
The server-verify-failed rows (frame verb refusals, instance-unreachable detail, MCP server frame tools): the same nine frame verbs with switch reach the server-verification refusal; a cell listing eight is stale.
@task_item n=3 part=touches
The strict-modes-failed rows: a strict-modes frame-verb count is a different set (seven frame verbs, beside link, unlink and focus); a cell reading six frame verbs is stale, but no cell should take nine from this chunk.
@task_item n=4 part=touches
Socket-directory refusal before any frame and exit 21 rows (CLI exit codes 21, exit 21 under --json): switch now proven to refuse at the socket directory before any frame like the other frame verbs.
@task_item n=5 part=touches
The switch rows (viola switch output result line, a switch's reap wait bound, CLI exit codes 13 turn-running, send refused while the human types): a switch is busy only from its request to the new child's session-start, so a second switch after a started one switches; the refusal order is unchanged.
@task_item n=6 part=touches
The dialog-answer critical path and console rows (critical path dialog pending then answer, console key labels, console has no key trap, console editing line exception): the console answer keys n and y now pinned to deny and allow, and an answer key while an action runs reads busy and starts nothing; a plan approve is answered on the PreToolUse hook.
@task_item n=7 part=touches
The viola up output instance line and the refusal pair rows (unable line, hint line, one --json document with no hint): up of an instance whose terminal ends first reads exit 1 gone not-live with its hint, and its --json document carries no hint.
@task_item n=8 part=touches
The boot-time-unread refusal of up and the faults or refusals with a hint: now tested that up with no boot reading refuses and spawns nothing; its exit and line unchanged.
@task_item n=9 part=touches
The viola --help rows (usage line, served verbs only, group labels): run's help now pinned to name the launch pair.
@task_item n=10 part=touches
The viola wait rows (waiting line, timed_out, time bounds fall on the driver only): the parked waiter is now proven to end when the main side panics; its bounds and output unchanged.
@task_item n=11 part=touches
The start refusal at the socket directory (viola run, revive start and verify refusals socket directory failure): adopt's start also refuses socket-dir-refused through the shared start, so a start list naming only run and revive lacks adopt.
@task_item n=12 part=touches
The TUI screen-reader target on foot and the boundary test rows (boundary tests sequenced on records, live readings never gate): the test-only stand-in foot gains a mode that exits after its receipts; no live reading gates.
@task_item n=13 part=touches
The CI and gate rows (no skips, zero flakiness, gate breach fails the build, gate requires coverage and doctest): the version's final HEAD read green on CI, 7 of 7 checks, zero panics, coverage merge 4691 passed; no threshold moved.
@task_fact n=1 slug=cognitive-accessibility
fact: A switch stands busy only from its request to the new child's session-start: a second switch after the first one started switches, and one before the new child's start is refused exit 13 turn-running.
@task_fact n=2 slug=5-keyboard-navigation
fact: A console answer key pressed while an action runs reads busy and starts nothing.
@task_fact n=3 slug=1-a11y-scope-summary
fact: viola up of an instance whose terminal ended first reads exit 1, gone not-live with its hint, and under --json one document with no hint.
@task_item n=1 part=untouched
Colour, SGR, dim, bold and amber rows, and the list board's caption, order and truncation: no output colour or board layout changed.
@task_item n=2 part=untouched
The TUI passthrough rows (entry, human keystrokes, focus mouse and resize sequences, vendor content, zero viola bytes on the terminal, vt100 feed panic): the passthrough is unchanged.
@task_item n=3 part=untouched
The revive rows (revive --json refusals, revive --list, revive human refusals): revive is unchanged.
@task_item n=4 part=untouched
The link and unlink rows (result line, exit 20 and 21, --json output) and plugin install rows: their verbs and output are unchanged.
@task_item n=5 part=untouched
The verify rows (step line, interrupted pair and exit): verify is unchanged.
@task_item n=6 part=untouched
The scope and absence rows (no WCAG claim, no compliance regime, no browser leg, internationalization, touch surface, web frontend, user time limit): no surface was added or removed.
@task_item n=7 part=untouched
Control-character escaping, log identity tags, the structured violation JSON rows and the config dialog hold: no escaping, log tag, artifact or config changed.
