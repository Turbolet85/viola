@task_prose part=session
The session closed viola-0.2.0: the audit's two items built, the carries disposed by name, three capabilities read from the operator's own recorded words.
The switch busy read narrowed: a switch now reads busy only while a send stands or another switch stands from its request to its new child's session-start; a standing switch mark still screening a late session-end no longer refuses a new switch, and the refusal order is unchanged.
The socket-directory negative test's frame-verb list grew from eight to nine verbs, switch joining (switch reaches the same client connect, so the same socket-directory and server-verify refusals).
viola up's private start step now takes the boot-time reading as an argument, so a missing reading is shown to refuse boot-time-unread and spawn nothing; behaviour unchanged.
The test-only fake agent's stand-in terminal gained a mode read from a file beside its exe (no env, no option) to end before starting a child; new tests cover console answers by key, a busy console answer key, parked wait scopes, two switches in a row, and up of an instance whose terminal ends first.
No dependency, schema, config, channel method, refusal code or log line was added, changed or retired.
@task_file n=1 path=tests/cli_focus.rs
what: the focus verb's integration tests; they now end the process trees they started through the shared test terminal helper instead of a kill signal of their own
@task_file n=2 path=src/run/send/slot.rs
what: the wrapper's send slot, holding the running-turn busy read that the switch method's refusal order consults
@task_file n=3 path=src/run/switch.rs
what: the wrapper's switch method — its refusal order, its running-turn rung, and its ending only of its own child
@task_file n=4 path=tests/cli_switch.rs
what: the viola switch verb's integration tests, now including two switches in a row
@task_file n=5 path=tests/tui_console.rs
what: the console's integration tests, answering a permission dialog by n and a plan dialog by y through the hook
@task_file n=6 path=src/console/mod.rs
what: the viola console — its key reader and its actions run as children of its own exe; a unit case that an answer key while an action runs reads busy and starts nothing
@task_file n=7 path=src/cmd/up.rs
what: viola up — its checks before its log and before a spawn, and its boot-time-unread refusal that spawns no terminal
@task_file n=8 path=tests/cli_up.rs
what: viola up's integration tests, now an instance whose terminal ends first reading not-live
@task_file n=9 path=src/run/wait.rs
what: the wrapper's wait method, parking a waiter until a line arrives; its parked-wait test scope now ends when the main side panics
@task_file n=10 path=tests/cli_output_plain.rs
what: the CLI's plain human-output tests, now run help naming the launch pair flags
@task_file n=11 path=tests/security_negatives_socket_dir.rs
what: the socket-directory security negatives, the guard over the frame verbs refused at a bad socket directory; its verb list now nine with switch
@task_file n=12 path=src/bin/viola-fake-agent/foot.rs
what: the test-only fake agent's stand-in terminal under the fake-agent feature, a test seam now reading a mode file beside its exe
@task_item n=1 part=touches
decision/switch-refusal-order: its running-turn rung now reads busy only for a send or another switch standing from its request to the new child's session-start; a switch whose new child has started, with a late session-end still screened, no longer refuses; the order of the rungs is unchanged.
@task_item n=2 part=touches
decision/frame-verb-check-order: its why says the guard test runs link and unlink alongside the other six frame verbs; the guard now runs seven others, switch having joined, nine verbs in all.
@task_item n=3 part=touches
Every row whose guard names security_negatives_socket_dir: the guard keeps its name, but the list it runs moved from eight to nine frame verbs with switch; a cell stating eight verbs or listing them without switch is stale.
@task_item n=4 part=touches
Socket-directory refusal rows (contract/ipc-client-refusals/socket-dir-refused, contract/socket-dir-refusal/cli-human, cli-json, decision/socket-directory-check, decision/one-socket-dir-check-for-bind-and-clients): any count or list of the CLI frame verbs refused at a bad socket directory is now nine with switch.
@task_item n=5 part=touches
Server-verify refusal rows (contract/ipc-client-refusals/server-verify-failed, contract/server-verify-refusal/cli-exit, cli-human, cli-json, decision/client-verifies-server-before-frame): any count or list of the frame verbs reaching the client connect is now nine with switch.
@task_item n=6 part=touches
contract/instance-unreachable-cause/socket-dir-refused and server-verify-failed, contract/instance-unreachable-detail/socket-dir-refused and server-verify-failed, contract/cli-exit-codes/21: any list of the frame verbs giving these causes lacks switch where it names eight.
@task_item n=7 part=touches
contract/socket-dir-refusal/run-and-revive-start: the start side of the socket-directory refusal also holds adopt, which starts through the same run start and its bind refusal; a start list naming only run and revive is short of adopt (pre-existing, read at this wrap).
@task_item n=8 part=touches
Strict-modes frame-verb counts (contract/strict-modes-refusal/cli-frame-verbs, decision/cli-frame-verbs-strict-modes-first): the strict-modes set is seven frame verbs (send, wait, last, answer, pause, release, switch) beside link, unlink and focus; a cell counting six is stale (pre-existing), and this set is not the nine of the socket-directory and server-verify set.
@task_item n=9 part=touches
decision/switch-ends-only-its-own-child and decision/switch-method-behind-ipc-controls: indirect, through the switch method whose busy read narrowed; ending only its own child and the IPC controls are unchanged.
@task_item n=10 part=touches
Test-seam rows (decision/test-seams-fake-agent-only, decision/test-seams-compiled-out, decision/release-build-no-test-binaries, decision/fake-agent-hook-panic-seam, decision/fake-agent-pump-delay-seam): the fake agent's stand-in terminal gained a new test-only seam, a mode file beside its exe, no env and no option.
@task_item n=11 part=touches
decision/up-checks-before-log-and-spawn and contract/strict-modes-refusal/up: indirect, through viola up, whose boot-time-unread refusal is now shown to spawn no terminal; behaviour unchanged.
@task_item n=12 part=touches
Console rows (decision/console-runs-verbs-as-children, decision/console-answer-reads-kind-and-id, decision/console-key-reader-bounded, decision/console-action-child-outlives-quit): indirect, through the console, whose answer key while an action runs reads busy and starts nothing, now tested.
@task_item n=13 part=touches
Dialog answer rows (contract/wrapper-channel-methods/answer, decision/answer-behavior-closed-enum, decision/dialog-answers-need-verify-stamp): a plan approve is answered on the PreToolUse hook, never the PermissionRequest hook, which writes no decision body for it; a row placing the plan approve on PermissionRequest is stale.
@task_item n=14 part=touches
contract/wrapper-channel-methods/wait: indirect, through the wait method, whose parked-wait tests now run in a scope that ends when the main side panics; the method itself unchanged.
@task_fact n=1 slug=input-validation
fact: The test-only fake agent's stand-in terminal takes a mode from a foot-mode file beside its own exe (end: exit 0 after its receipts, starting no child); the seam reads no env and no option and exists only under the fake-agent feature.
@task_item n=1 part=untouched
Dependency-security rows: no crate, toolchain, pin, advisory, licence or workflow changed.
@task_item n=2 part=untouched
Secret-management rows: no credential handling, environment strip, canary scan or live rig changed.
@task_item n=3 part=untouched
Data-protection rows on logs, fixtures, pinned copies, plugin files, the trust record and event-log growth: no log line, file mode, fixture or written file changed.
@task_item n=4 part=untouched
API-security and MCP rows (rmcp features, MCP tools, MCP stdin cap, MCP errors): the MCP server did not change.
@task_item n=5 part=untouched
Absences: no capability was added or removed; no network, account, secret or release surface appeared.
@task_item n=6 part=untouched
Channel frame and error contracts (frame caps, params, JSON-RPC error codes, refusal words): no frame, param, code or word changed; the switch busy refusal still writes turn-running through the existing lines.
@task_item n=7 part=untouched
revive, verify, list, open, plugin install and config rows: none of these verbs or files changed.
@task_item n=8 part=untouched
The stamps and relied-row count: the relied count stays 29 and the stamps rows are unchanged.
