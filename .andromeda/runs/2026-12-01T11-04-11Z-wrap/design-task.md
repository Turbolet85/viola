@task_prose part=session
The viola hook verb now waits for the wrapper to append its event before it exits, for the spine hooks and SessionEnd only: it sends hook.event as a request with an id and reads the wrapper's null reply, all inside the hook's one 750 ms deadline (the connect's).
The async-tier hooks (Notification, PostToolUse, PostToolUseFailure) still send the id-less notification and wait for no reply, as before; the channel client's notify call was kept, not retired.
Past the deadline the hook fails open with the hook-decision detail deadline, a word that already existed; a fault reply, a reply of another shape or a failed read fails open as channel-unreachable. On either path the SessionEnd direct append is skipped. Exit code and stderr behaviour are unchanged.
A delivered spine or SessionEnd hook now writes a channel-response diagnostics line beside its channel-request, and both carry the request id as corr.
Measured: the session-start hook's mean went from 2.11 ms to 13.2 ms (max 23.0 ms), still under every budget (750 ms, 1.0 s, 1.5 s). Two integration tests were changed to wait for a line they had raced, and no assertion moved.
No capability was claimed or flipped. No schema, dependency, CLI output line, exit code or verb was added or removed.
@task_file n=1 path=src/cmd/hook.rs
what: edited — the hidden viola hook verb, which delivers each agent hook event to the wrapper over the channel, fails open and silent with a hook-decision diagnostics line, and makes the SessionEnd direct append; now split by hook tier, a request awaited under the deadline for spine and SessionEnd, a notification for the async tier
@task_file n=2 path=tests/cli_open.rs
what: edited — the integration tests of the viola open verb and its placement words (window-unseen among them); the events read now waits for the start's window line
@task_file n=3 path=tests/hook_agent_kind.rs
what: edited — the integration test of the hook verb given an agent word outside the set, which exits silently and reads nothing; it now waits for the boot hook's hook-decision line before its baseline
@task_item n=1 part=touches
The hook verb's contract rows (exit code, stderr): the verb gained two new fail-open paths (deadline passed after the frame went out, fault or malformed reply). It still exits as before and prints nothing, so check that the rows hold and add nothing.
@task_item n=2 part=touches
The silent catch-site rules and the silent-verbs catch-site contract that cover viola hook: the new deadline and channel-unreachable paths are silent catches that write only a diagnostics line and nothing to stdout or stderr.
@task_item n=3 part=touches
The colour decision order item for viola hook: the verb still writes no human output, so nothing is styled. Check it only through the changed verb.
@task_item n=4 part=touches
The occupied name hook (the hidden hook command): it is unchanged, not renamed and not freed, and its behaviour widened only on the channel side.
@task_item n=5 part=touches
Nothing announces success before confirmation, and no optimistic send confirmation: the hook now reports a spine event as delivered only after the wrapper's reply confirms the append. This applies the rule's spirit to a silent verb and makes no exception to it.
@task_item n=6 part=touches
Peer reply screening and the wrapper fault detail rows: the hook now reads a wrapper reply, screened as closed values (a fault through the shared sanitised-fault screen, then a result member check). No reply text reaches any output line. Check that no screening row or fault-detail row has to name the hook.
@task_item n=7 part=touches
Log detail code rows: the hook-decision detail deadline is now also written by a spine or SessionEnd hook, and channel-unreachable also by a fault or malformed reply. No new detail word was added.
@task_item n=8 part=touches
No internals in errors or hints: the new fail-open paths put no reply content, path or pid into any line; the detail is a fixed word in the diagnostics log only.
@task_item n=9 part=touches
Placement word window-unseen and the viola open output rows: only the open test changed, to wait for the window line before it reads events; the assertions did not move and the words are unchanged.
@task_item n=10 part=touches
viola wait event-form output: spine hook events now reach the event log in the order the CLI fires them (the second waits for the first's append), so a waiter sees them in order. The output form is unchanged.
@task_item n=11 part=touches
The PermissionRequest question held for an answer: the dialog tier's own deadline use of the deadline detail word is unchanged. The spine tier now shares the word, and it is not a new dialog behaviour.
@task_item n=1 part=untouched
Brand identity, the flight-progress strip, the readback box and send readback rows: no strip, readback or send line changed.
@task_item n=2 part=untouched
Colour palette, typography, spacing, depth, border radius and iconography: no colour token, glyph, separator, column or font rule moved; the hook draws nothing.
@task_item n=3 part=untouched
The viola list board and table rows, the BAY line, the column widths and the skip counts: the board read is unchanged.
@task_item n=4 part=untouched
viola run, revive, up, verify, link, unlink, focus and last output rows, their refusal codes and their --json documents: none of these verbs changed.
@task_item n=5 part=untouched
CLI exit codes, exit 21 causes and refusal hints, including the not-delivered hints of send: no exit code, cause word or hint was added or moved.
@task_item n=6 part=untouched
The fleet console surface and its keys, view and refusals, plus the web surface and rendered-page absences: none was reached.
@task_item n=7 part=untouched
Strict-modes refusals, fixed refusal pairs and frame verb refusals: no home or socket check changed.
@task_item n=8 part=untouched
Anti-patterns and the self-validation protocol: no output convention was bent; no spinner, emoji, colour or wrapping was introduced.
