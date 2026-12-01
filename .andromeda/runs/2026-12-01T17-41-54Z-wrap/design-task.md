@task_prose part=session
The session changed how the hook verb delivers a Claude hook event to its wrapper: once connected, a spine hook now always writes its frame, even when its 750 ms budget ran out before the request, and only the wait for the reply is bounded; a hook so cut fails open with the detail word deadline, meaning sent, no reply.
It added a send bound of 500 ms on the frame's write: each blocked send that moves no byte is cut at 500 ms (not 500 ms in total from the write's start; a slow but steady reader is not bounded in total, that total bound is owed to a later chunk); a write so cut fails open with the new hook-decision detail word send-deadline, for the spine hooks and the PermissionRequest dialog arm alike.
A SessionEnd can reach deadline and channel-unreachable (its direct append) but never send-deadline, its frame being tiny; send-deadline makes no direct append.
The diagnostics line schema's closed lists were made equal to what is emitted: the parser word list went from 11 to 9 (paste-text and prompt-submitted retired as parser words), the hook-decision detail list from 8 to 7 (strict-modes-failed and unverified-cli retired from it, send-deadline added), and the process role list was pinned to its 5 roles, unchanged.
A new channel error with a fixed message that interpolates nothing, channel frame could not be written in time, stands for a write cut at the send bound; no human-facing CLI line, hint, exit code or verb output changed.
@task_file n=1 path=crates/viola-channel/src/client.rs
what: the wrapper channel client: it writes the hook's request frame to the wrapper socket on the calling thread, bounds the write by the send bound and the reply wait by the deadline, and logs the channel request and response lines
@task_file n=2 path=crates/viola-channel/src/lib.rs
what: the wrapper channel's error kinds with their fixed messages, and the exported 500 ms send bound
@task_file n=3 path=src/cmd/hook.rs
what: the hook verb: the hook handler that delivers each Claude hook event to the wrapper and always fails open, its hook-decision detail words, and the PermissionRequest question held for an answer through the dialog arm
@task_file n=4 path=schemas/diag-line.v1.json
what: the diagnostics log line schema: the closed lists of process roles, parser words and hook-decision detail words a diagnostics line may carry
@task_file n=5 path=tests/contract_diag_schema.rs
what: the diagnostics schema contract check: each closed list in the schema equals the words the code writes, and every emitted parser word is listed
@task_item n=1 part=touches
The hook verb's contract (its exit code and its stderr): a hook whose frame write is cut at the send bound now fails open with the new detail send-deadline; check that the hook verb's always-exit-0, nothing-on-stderr rows still hold with this new path and whether any row lists the hook's fail-open causes.
@task_item n=2 part=touches
The PermissionRequest question held for an answer: the dialog arm now reads a write cut at the send bound as send-deadline and fails open; a row saying when a held question gives up or what it falls back to may need the new cause.
@task_item n=3 part=touches
Silent catch sites and the hook as a silent verb: the new channel error is caught silently inside the hook verb and leaves only a diagnostics line; rows on silent catch sites or silent verbs may name the hook's fail-open causes.
@task_item n=4 part=touches
The fixed error message rule (no internals in errors, fixed messages that interpolate nothing): the new channel error's message, channel frame could not be written in time, is fixed and names no path or value; a row listing the channel's fixed messages may need it.
@task_item n=5 part=touches
Log detail codes: a row family naming diagnostics detail codes (server-verify-failed, socket-dir-refused) may need to know the hook-decision detail list now holds 7 words with send-deadline added and strict-modes-failed and unverified-cli removed from it.
@task_item n=6 part=touches
The word unverified-cli: it left the hook-decision detail list (no hook arm wrote it) but still stands in the trust record; rows on the CLI verification state unverified-cli or its refusal hint are touched only if they say a hook decision carries that word.
@task_item n=7 part=touches
The word strict-modes-failed: it left the hook-decision detail list but still stands as an exit 21 cause, in process-exit and parse-rejected lines; rows on the strict-modes-failed exit 21 cause, its --json cause or the revive --json code are touched only if they say a hook decision carries that word.
@task_item n=8 part=touches
The word paste-text: it left the diagnostics parser word list (never emitted); a row on the not-delivered control-character refusal or control-character escaping is touched only if it says the paste-text parser writes a diagnostics line.
@task_item n=9 part=touches
viola wait's event form and the wait output: a spine hook whose budget ran out before its request now still sends its event, so wait sees the session-start and other spine events it used to lose; a row saying a hook may lose an event when its budget runs out is narrowed.
@task_item n=10 part=touches
The colour decision order for viola hook: the hook verb changed; confirm the row stating viola hook prints no colour still holds (no output was added).
@task_item n=11 part=touches
The name hook: the verb keeps its name; no command name taken or freed, the new word send-deadline is a diagnostics detail word, not a command or CLI word.
@task_item n=1 part=untouched
Brand identity, colour palette, typography, spacing, depth, border radius and iconography: no strip, glyph, colour token, column or separator changed.
@task_item n=2 part=untouched
The viola list board and table, the fleet console view and keys, and the console refusals: nothing drawn or bound changed.
@task_item n=3 part=untouched
The CLI exit codes, exit 21 causes and their --json causes, and the instance strict-modes refusal: no code, cause or refusal pair changed.
@task_item n=4 part=untouched
viola run, revive, up, adopt, verify, focus, link and unlink output, refusals and --json codes: none of these verbs changed.
@task_item n=5 part=untouched
The send readback words, the readback box and the viola send mirror, and the not-delivered refusal hints: no readback, mirror line or hint changed.
@task_item n=6 part=untouched
The wrapper fault --json detail and peer reply screening: no reply code or detail word a peer returns changed.
@task_item n=7 part=untouched
The anti-patterns and self-validation protocol: no human output rule was broken or excepted.
