@task_prose part=session
The close of viola-0.2.0: two audit items built, the carries disposed by name, and the capabilities v2-28, v2-30 and v2-31 flipped to implemented on the operator's own recorded words.
A switch is now busy only from its request to the new child's session-start, so a second switch after a started one with no late session-end switches instead of reading turn-running.
New tests: two switches in a row, console answer by n (deny) and plan by y (allow on the PreToolUse hook), the console answer key busy while an action runs, up refusing boot-time-unread with no boot reading, up of an instance whose terminal ends first reading not-live, a parked-wait scope that ends when the main side panics, run help naming the launch pair.
The socket-directory negatives now drive nine frame verbs, switch joining; the relied-row count stays 29; the focus tests end their stand-in terminal trees through the one shared teardown, with no direct SIGKILL.
The fake foot stand-in gained an end mode, read from a foot-mode file beside its exe; no env and no option.
Measured: a plan approve gets no decision body on PermissionRequest, only on PreToolUse; no file retired, no dependency, schema or spec master edited.
@task_file n=1 path=tests/cli_focus.rs
what: the focus verb's integration suite; its stand-in terminal trees now end through the shared terminal teardown
@task_file n=2 path=src/run/send/slot.rs
what: the wrapper's send slot, whose switch begin reads busy for a send or a switch standing until the new child's session-start
@task_file n=3 path=src/run/switch.rs
what: the wrapper's switch of a session's model and effort, its refusal order and unit cases
@task_file n=4 path=tests/cli_switch.rs
what: the switch verb's integration suite (two switches in a row)
@task_file n=5 path=tests/tui_console.rs
what: the console's outer-PTY integration suite (answer by n and plan approve by y)
@task_file n=6 path=src/console/mod.rs
what: the fleet console, its action keys and the answer key's busy refusal while an action runs
@task_file n=7 path=src/cmd/up.rs
what: the up verb, re-opening an instance's terminal; its boot-time-unread refusal
@task_file n=8 path=tests/cli_up.rs
what: the up verb's integration suite (an instance whose terminal ends first reads not-live)
@task_file n=9 path=src/run/wait.rs
what: the wrapper's wait method and its parked waiter, with the parked-wait unit cases under a bounded scope
@task_file n=10 path=tests/cli_output_plain.rs
what: the plain CLI output and help suite (run help names the launch pair)
@task_file n=11 path=tests/security_negatives_socket_dir.rs
what: the socket-directory security negatives, the frame verbs list driven against a loosened socket directory, now nine with switch
@task_file n=12 path=src/bin/viola-fake-agent/foot.rs
what: the fake foot stand-in terminal of the test-only fake agent, its receipts and spawn record, and its new foot-mode end mode
@task_item n=1 part=touches
The count of frame verbs driven by the socket-directory negatives moved from eight to nine with switch; any test-plan row whose cell names eight frame verbs or a frame-verb list without switch for the socket-dir-refused or server-verify-failed causes is stale (the rows already saying nine stand).
@task_item n=2 part=touches
Rows that name the socket-directory negatives as their guard keep that guard under the same name; its scope widened to switch.
@task_item n=3 part=touches
The instance-check-before-role-file decision lists the verbs that run the instance check without switch and focus, which run it too (a pre-existing staleness this session's sweep surfaced).
@task_item n=4 part=touches
The strict-modes refusal contract for exit 21 counts six frame verbs printing the instance pair; the strict-modes frame set is seven with switch (a pre-existing staleness, a different set from the socket-directory nine).
@task_item n=5 part=touches
The switch's running-turn refusal narrowed: busy reads only a standing send or a switch from its request to the new child's session-start; rows on turn-running exit 13, the send and switch refusal orders, or the late session-end screen are read against that window (the order itself unchanged).
@task_item n=6 part=touches
The plan-approve decision body: a plan approve is answered on the PreToolUse hook and PermissionRequest writes no body for it; rows on the hook decision body for plan or plan approve, and on the console answering a plan, are read against that.
@task_item n=7 part=touches
The fleet console's answer key while an action runs reads busy and starts nothing; rows on the console actions and their live proof are touched.
@task_item n=8 part=touches
The up verb: with no boot-time reading it refuses boot-time-unread (exit 1, one process-exit line) and spawns no terminal; an instance whose terminal ends first reads exit 1 gone not-live with its hint and process-exit detail not-live; rows on instance liveness gone and on window re-open proof are touched.
@task_item n=9 part=touches
The shared stand-in terminal tree teardown now holds for the focus suite too: no direct kill of a stand-in tree stands outside the shared teardown.
@task_item n=10 part=touches
The fake foot stand-in gained a mode read from a file beside its exe, not from argv or env; rows on the fake foot spawn record, fake-agent configuration by argv alone, and control-file gating of fake steps are read against it.
@task_item n=11 part=touches
The parked-wait unit cases now run inside a scope whose parked waiter ends when the main side panics, bounded by the park bound; rows on wait bounds, no sleep synchronisation and root waits below the kills are read against it.
@task_item n=12 part=touches
The run help now names the launch pair; rows on the help verb table and help literals are touched.
@task_item n=13 part=touches
The version gate's relied-row count stays at 29, each stamped pass on claude 2.1.330 to 2.1.332 with browser-tools-prompt absent; a row holding that count stands unchanged.
@task_item n=14 part=touches
Three capabilities, v2-28, v2-30 and v2-31, flipped to implemented on the operator's recorded words; rows that name a live reading as owed, or a live reading recorded as a reading rather than verification, for those capabilities are touched.
@task_fact n=1 slug=unit-test-strategy
fact: A switch reads busy only for a standing send or a switch from its request to the new child's session-start; a second switch after a started switch with no late session-end is not refused, one before the new child's start still is.
@task_fact n=2 slug=test-data-fixtures
fact: The fake foot stand-in exits 0 after its receipts (argv file, spawn record, foot-pid) and starts no child when a foot-mode file beside its exe holds end; the mode comes from that file alone, no env and no option.
@task_fact n=3 slug=unit-test-strategy
fact: Parked-wait unit cases run inside one scope helper whose parked waiter ends when the test's main side panics, so a failed case ends within the park bound and never hangs.
@task_fact n=4 slug=e2e-test-strategy
fact: The fleet console's answer key pressed while an action runs reads busy and starts nothing; a console plan approve is raised and answered on the PreToolUse hook, never PermissionRequest.
@task_fact n=5 slug=e2e-test-strategy
fact: up of an instance whose terminal ends first reads exit 1 gone not-live with its hint, a --json document with no hint, and a process-exit line with detail not-live; with no boot-time reading up refuses boot-time-unread and spawns no terminal.
@task_item n=1 part=untouched
CI integration rows: workflows, actions pinning, permissions, caches, artifacts and their retention, supply-chain and advisory gates; CI ran green unchanged.
@task_item n=2 part=untouched
Coverage floors, mutation gate thresholds and cadence, and performance budgets: no threshold, floor or budget moved.
@task_item n=3 part=untouched
The test harness contract rows: harness commands, session record, status document, gate breaches, pre-push stages and reasons, secret-scan and schema-check outputs.
@task_item n=4 part=untouched
MCP server and tool rows, revive rows, and the run start refusals: no MCP tool, revive path or start check changed.
@task_item n=5 part=untouched
Property, fuzz and proptest rows, log-format and log-line contracts, the pid-file rows, and the absences (browser suite, Windows and macOS, database, outbound HTTP, deploy stage).
@task_item n=6 part=untouched
Send confirmation, paste and typed-text rows, and the event-line and event-log contracts: the send path itself did not change, only the switch busy read on its slot.
