@task_prose part=chunk
Part 2 of the agent adapter seam: hook events, dialog answers, pre-send gating and delivery confirmation, and the live-session listing are reached through the viola-agent contract instead of naming the Claude adapter crate directly.
The Agent trait grows hook, dialog, readiness, send and listing methods; the Claude adapter implements them and stays the only adapter, its parse, screen-signature and ledger code unchanged in behaviour.
The live-session listing reads a neutral row type in place of Claude's agents JSON row; the census test's allow-list names the Claude host half that stays outside the seam.
No behaviour changes for claude sessions; the proof is the whole existing suite green with no expectation edited.
It re-measures the remaining session-path names of the Claude adapter crate and the chunk's size, and re-reads the turn-end cause order test whose fork it carries.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent adapter contract crate, the one seam every agent-specific decision goes through — edits: the Agent trait (hook, dialog, readiness, send and listing methods), the neutral live-session row type
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter behind the contract, the only adapter for claude sessions — edits: its implementation of the new hook, dialog, readiness, send and listing methods
@task_file n=3 path=src/cmd/hook.rs mark=edits
what: the hook verb, parsing hook events into their normalised event kinds — edits: the event parse and dispatch now reached through the contract
@task_file n=4 path=src/run/dialog.rs mark=edits
what: dialog answers: the dialog hold, mapping and answer body — edits: the hold, mapping and answer body reached through the contract
@task_file n=5 path=src/run/gate.rs mark=edits
what: send gating, the pre-send readiness predicate and the local-command list — edits: the readiness predicate and local-command list reached through the contract
@task_file n=6 path=src/run/send.rs mark=edits
what: the send path and its delivery confirmation and post-conditions — edits: the confirmation reached through the contract
@task_file n=7 path=src/run/send/slot.rs mark=edits
what: the send path's slot step, part of send gating and confirmation
@task_file n=8 path=src/run/send/classify.rs mark=edits
what: the send path's classification step, part of send gating and confirmation
@task_file n=9 path=src/run/send/echo.rs mark=edits
what: the send path's echo step, part of delivery confirmation
@task_file n=10 path=src/run/send/test_support.rs mark=edits
what: the send path's test support, naming the Claude adapter crate
@task_file n=11 path=src/run/agents.rs mark=edits
what: the live-session listing read — edits: the listing read through the contract with the neutral row type
@task_file n=12 path=src/cmd/list.rs mark=edits
what: the viola list verb, the board of live sessions — edits: its read of the live-session listing rows
@task_file n=13 path=src/cmd/run.rs mark=edits
what: the viola run verb, the wrapped session path — edits: its remaining names of the Claude adapter crate
@task_file n=14 path=tests/contract_agent_seam.rs mark=edits
what: the census test of the adapter seam — edits: its allow-list constant naming the Claude host half
@task_file n=15 path=tests/hook_events.rs mark=re-reads
what: the hook events suite, holding the turn-end cause order check for each CLI error word
@task_item n=1 part=needs
Restructure invariant: the hook event parse into normalised kinds, the dialog hold, mapping and answer body, the pre-send readiness predicate and local-command list, the delivery confirmation and its post-conditions, and the live-session listing move behind the contract and each does for claude sessions exactly what it does now, held by the whole existing suite green with no expectation edited; a test whose place or expectation must move is named in the P3 block.
@task_item n=2 part=needs
The agent adapter seam (v3-01): every agent-specific decision a wrapped session makes is reached through the one contract, no crate outside the adapters names a Claude behaviour, the MCP server included, and the Claude adapter alone answers for claude sessions; claimed only on the provisional reading of OF-1, with what the strict reading would still not hold stated at P3.
@task_item n=3 part=needs
The Agent trait's new hook, dialog, readiness, send and listing methods: what each returns must carry every distinction the session path acts on today, so no caller needs to reach past the trait into the Claude adapter.
@task_item n=4 part=needs
The readiness answer through the contract must keep each not-delivered cause distinct (input not ready, turn running, unknown dialog, no prompt submitted, paste cut, control character, empty text), since each refusal hint is chosen by its cause.
@task_item n=5 part=needs
The delivery confirmation through the contract must still gate the send readback: nothing announces success before confirmation and no send is confirmed optimistically; an unconfirmable delivery stays unconfirmable.
@task_item n=6 part=needs
The dialog path through the contract uses the closed dialog kinds and answer behaviours already in viola-agent; a PermissionRequest question is still held for an answer and a dialog-pending session still reads as dialog-pending.
@task_item n=7 part=needs
The neutral live-session row type replaces Claude's agents JSON row; it must carry what the viola list board reads for its six fixed columns, STATUS, skip counts and a failed agents read, its design priced at P3.
@task_item n=8 part=needs
Hook events parsed through the contract: the Claude adapter alone parses Claude's event names and payload shapes; the hook verb's exit code and stderr stay as they are.
@task_item n=9 part=needs
The turn-end cause order fork: the hook notifies hook events fire-and-forget, and the chunk decides whether the hook waits for the append (a product behaviour change, naming the rows and latency bound it reaches) or the test reads a set (naming the order promise a row makes, if any); a row promising ordered events makes it the operator's fork.
@task_item n=10 part=needs
API-error turn ends: each CLI error word's turn-end cause is still shown as any turn end, and the cause each names stays the one it names now.
@task_item n=11 part=needs
The census allow-list: the Claude host half (the verify verb, the version gate and auto-verify, the trust record, the plugin marketplace, the test-only fake agent, the tracing target list) stays where it is, named in one allow-list constant on the provisional reading of OF-1.
@task_item n=12 part=needs
Claude stays the only adapter: nothing adds a second adapter, an agent selection flag, launch profiles or adapter diagnostics words.
@task_item n=13 part=needs
No live start: every proof runs without a real agent CLI, a window or a live script arm; the test-only fake agent stands in.
@task_item n=14 part=needs
Re-measure at P3 the remaining session-path names of the Claude adapter crate and the chunk's size against one implement window.
@task_item n=1 part=not_needed
The fleet console surface: its keys, view and actions are not touched by this chunk.
@task_item n=2 part=not_needed
The web surface and rendered-page absences: viola renders no page.
@task_item n=3 part=not_needed
viola verify output and refusals: the verify host half stays where it is and its output does not change.
@task_item n=4 part=not_needed
viola up outcome words and output, and viola link and unlink output and JSON: those verbs are not reached.
@task_item n=5 part=not_needed
viola focus exit codes and placement words: window placement is not reached.
@task_item n=6 part=not_needed
viola revive output, refusals and JSON codes: revive is not reached by this chunk.
@task_item n=7 part=not_needed
Colour palette, typography, spacing and iconography tokens and brand-identity styling: no output form, glyph or colour is added or changed.
@task_item n=8 part=not_needed
The self-validation protocol's design tests (squint, swap, domain): no new design is drawn.
@task_item n=9 part=not_needed
viola help verb groups and the command name register: no verb is added, renamed or hidden.
