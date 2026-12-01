@task_prose part=session
Once connected, a spine hook now always writes its frame to the wrapper, even when its 750 ms budget ran out before the request; only the reply wait stays bounded, and a cut-short reply still reads as the fail-open word deadline (sent, no reply).
A new write bound of 500 ms (SEND_DEADLINE) is set on the hook's channel write: each blocked send that moves no byte is cut at 500 ms, and a write cut that way fails open under a new hook-decision detail word send-deadline. A slow but steady reader is not bounded in total; that total bound is owed to a later chunk.
The channel gained a new error kind, a frame that could not be written in time, with a fixed message that interpolates nothing. Only the hook's deadline-bounded request produces it; the plain request the other verbs use is unchanged.
The diagnostics line schema retired four unwritten words: the parser words prompt-submitted and paste-text (9 parser words remain) and the hook-decision detail words strict-modes-failed and unverified-cli (7 detail words remain, send-deadline among them). The process role enum is unchanged at 5 roles.
New contract checks hold the schema's process, parser and hook-decision detail enums equal to the words the code writes. No CLI output, exit code, hint, verb or flag changed.
@task_file n=1 path=crates/viola-channel/src/client.rs
what: the channel client a hook uses to reach its wrapper: the deadline-bounded request, which now writes its frame first and bounds that write per blocked send
@task_file n=2 path=crates/viola-channel/src/lib.rs
what: the channel's public surface: its error kinds (one new, a frame not written in time) and the exported send bound
@task_file n=3 path=src/cmd/hook.rs
what: the hidden viola hook verb: hook delivery to the wrapper, its fail-open detail words and the dialog ask a PermissionRequest hook makes
@task_file n=4 path=schemas/diag-line.v1.json
what: the diagnostics line schema: its closed enums of process roles, parser words and hook-decision detail words
@task_file n=5 path=tests/contract_diag_schema.rs
what: the contract check that the diagnostics schema enums equal the process roles, parser words and hook-decision detail words the code writes
@task_item n=1 part=touches
A new channel error kind exists, a frame that could not be written in time, with a fixed message. Any row that lists the channel failures a frame verb maps to an exit-21 detail, a refusal word or a hint should be checked: only the hook produces this kind, the frame verbs' plain request does not, so no frame verb gains a cause.
@task_item n=2 part=touches
The name send-deadline is now taken as a hook-decision diagnostics detail word. Any row that reserves or lists a deadline-family word, a refusal word column or a closed set of failure words should be checked: it is a diagnostics word, never printed on the CLI.
@task_item n=3 part=touches
The words strict-modes-failed and unverified-cli left the hook-decision diagnostics detail enum only. Rows that hold strict-modes-failed as an exit-21, viola list or viola revive --json detail, or a strict-modes refusal, still stand; a picker should confirm none of them cites the hook-decision enum as its home.
@task_item n=4 part=touches
The parser word paste-text left the diagnostics schema (no emitter). Rows on the viola send control-character refusal should be checked only if they claim a parse-rejected diagnostics line with that parser word; the refusal itself is unchanged.
@task_item n=5 part=touches
Indirect, through hook delivery: a spine hook that ran out of budget before its request now still sends its frame, so the session-start record viola wait and viola last read is no longer lost on a slow start. Rows on viola wait output (waiting line, turn-ended, timed out) and viola last output stand as worded; a row that says a hook may drop its event when its budget ran out before the request is now stale.
@task_item n=6 part=touches
Indirect, through the dialog ask: a PermissionRequest hook whose write is cut at the send bound now fails open with send-deadline. Rows on a PermissionRequest question being answerable, viola answer output and the dialog lines of viola wait should be checked for a claim about when an asked dialog reaches the wrapper; the answer verbs themselves are unchanged.
@task_item n=1 part=untouched
CLI exit codes, the --json exit form and the internal-error output: no code, document field or wording moved.
@task_item n=2 part=untouched
The viola list board, the BAY line, the LINKS block, column widths, truncation, staleness and colour depth: no board output changed.
@task_item n=3 part=untouched
CLI token rendering, styling, SGR colour, TTY detection, banner, spinner, footer and progress-glyph decisions: nothing visual changed.
@task_item n=4 part=untouched
viola send output (issue line, read back, word column, unable, unconfirmable, paste-cut hint) and the readback mirror and vocabulary: no send outcome or word changed.
@task_item n=5 part=untouched
viola --help, per-verb usage, the verb groups, the flat-verbs and hidden-verb decisions: no verb, flag or help row added or removed.
@task_item n=6 part=untouched
The MCP tools and their results, viola link and unlink output, viola plugin install and viola verify output and refusals: none reached.
@task_item n=7 part=untouched
viola run and viola revive starts, their refusals, --json error codes, --list rows and launch-pair usage: no start path changed.
@task_item n=8 part=untouched
The console surface (frame floor, key line, redraw, off-loop reads) and the web surface absence: neither reached.
