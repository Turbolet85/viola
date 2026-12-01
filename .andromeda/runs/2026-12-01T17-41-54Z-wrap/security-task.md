@task_prose part=session
Once connected, a spine hook now always writes its channel frame, even when its 750 ms budget ran out before the request; only the reply wait is bounded, so the hook-decision detail deadline now means sent, no reply.
A new send bound of 500 ms (SEND_DEADLINE, the socket send timeout) cuts each blocked send that moves no byte; a write cut there fails open under the new hook-decision detail word send-deadline, with no direct append, on the spine and dialog arms.
Measured: the bound is per blocked send, not 500 ms in total from the write's start; a slow but steady reader is not bounded in total. A SessionEnd frame is about 150 B and never reaches send-deadline: it reaches deadline or channel-unreachable only.
The diagnostics line schema's hook-decision detail enum went from 8 to 7 words: send-deadline in, strict-modes-failed and unverified-cli out (no hook arm writes them); the parse-rejected parser enum went from 11 to 9 words, prompt-submitted and paste-text out (no emitter).
A new channel error variant SendDeadline carries a fixed message that interpolates nothing; tests now hold the schema's process, parser and hook-decision detail enums equal to the product's literals.
No dependency, config key, crate, socket or permission check was added or removed.
@task_file n=1 path=crates/viola-channel/src/client.rs
what: the channel client — its request with a reply deadline used by viola hook, now writing the frame on the calling thread under a per-send write bound and logging the channel-request and channel-response lines
@task_file n=2 path=crates/viola-channel/src/lib.rs
what: the channel crate's public surface — the channel error enum with its fixed display messages, and the re-exported send-bound constant
@task_file n=3 path=src/cmd/hook.rs
what: viola hook — the hook's fail-open delivery to the wrapper and its dialog ask, mapping each undelivered cause to a closed hook-decision detail word
@task_file n=4 path=schemas/diag-line.v1.json
what: the diagnostics line schema — the closed enums of the process role, the parse-rejected parser words and the hook-decision detail words
@task_file n=5 path=tests/contract_diag_schema.rs
what: the diagnostics schema contract test — the schema's closed enums held equal to the product's emitted literals, with a census of emitted parser words
@task_item n=1 part=touches
The hook-decision detail deadline row: its meaning narrows to sent, no reply — once connected the frame is always written, and a SessionEnd reaches deadline with no direct append.
@task_item n=2 part=touches
The hook-decision detail family under error handling gains a word, send-deadline: a write cut at the 500 ms per-send bound; the family's closed set is now seven words.
@task_item n=3 part=touches
Any row naming strict-modes-failed or unverified-cli as a hook-decision detail: neither is a hook-decision detail any more; strict-modes-failed stays in process-exit and parse-rejected, unverified-cli stays in trust-record.
@task_item n=4 part=touches
Hook fails open to the human and hooks fail open: a new fail-open cause, a stalled wrapper that never reads, now ends the hook at the send bound instead of holding it.
@task_item n=5 part=touches
A refused hook writes no frame: still true for refusals before connect, but a connected spine hook whose budget ran out now writes its frame anyway; a row reading deadline as no frame written is stale.
@task_item n=6 part=touches
viola hook is silent and always exits 0, security refusals never block the human: the new send-deadline arm stays silent with exit 0 and bounds a stalled wrapper per blocked send, but not a slow steady reader in total.
@task_item n=7 part=touches
Fixed error display messages, error messages interpolate nothing, named exceptions to the error-enum convention: the channel error enum gains a SendDeadline variant with a fixed message interpolating nothing.
@task_item n=8 part=touches
Channel-response log line detail: a failed write now logs its channel-response line on the calling thread, carrying the closed send-deadline cause.
@task_item n=9 part=touches
Hook dialog reply read bound: the dialog ask now reads a write cut at the send bound as send-deadline before its reply wait.
@task_item n=10 part=touches
Client verifies the server before any frame, only a Matches verdict lets a frame out: the frame write moved onto the calling thread after connect; the order of the checks before the write is unchanged.
@task_item n=11 part=touches
Security checks sit at the seams, not the channel client: the channel client changed (write bound, frame write ordering) but took on no security check.
@task_item n=12 part=touches
Trust record closed words and the unverified CLI gate: unverified-cli now lives only as a trust-record word, not as a hook-decision detail.
@task_item n=13 part=touches
MCP stdin refusal log parse-rejected: the diagnostics schema's parse-rejected parser enum dropped prompt-submitted and paste-text; a row listing the parser words or their count (11) is stale, now 9.
@task_item n=14 part=touches
Full error detail only in diagnostics, user content only to diagnostics: the new send-deadline lines hold codes only, no payload content.
@task_fact n=1 slug=error-handling
fact: hook-decision detail send-deadline — once connected, a hook whose frame write is cut at the 500 ms send bound (each blocked send that moves no byte, the socket send timeout) fails open, silent and exit 0, with no direct append; a SessionEnd never reaches it, its frame being too small to block.
@task_fact n=2 slug=error-handling
fact: once connected, a spine hook always writes its frame even past its 750 ms budget; only the reply wait is bounded, and deadline means the frame went out with no reply.
@task_fact n=3 slug=error-handling
fact: the hook-decision detail words are a closed set of seven, equal to the words the hook writes; strict-modes-failed and unverified-cli are not hook-decision details.
@task_item n=1 part=untouched
Paste text character set, control-character set and reject-don't-strip rows: they hold the paste-text verb, not the retired diagnostics parser word of the same token; none changes.
@task_item n=2 part=untouched
Dependency security: no crate, version pin, feature, licence or advisory moved; the send timeout comes from an already pinned crate.
@task_item n=3 part=untouched
Socket directory, socket mode, peer euid and strict-modes checks under authentication and authorization: none moved, and their refusal words keep their places.
@task_item n=4 part=untouched
Secret management and the CLAUDE environment strip: no environment variable, credential or child environment touched.
@task_item n=5 part=untouched
MCP tools, MCP isError and CLI exit code rows: no tool, exit code, JSON document or refusal word of the CLI or MCP changed.
@task_item n=6 part=untouched
Data protection rows on pinned copies, plugin files, fixtures, verify probes and the Claude home: no file mode, rewrite, hash or probe changed.
@task_item n=7 part=untouched
Threat model absences and the channel method list: no listener, channel method, network call or secret was added.
@task_item n=8 part=untouched
The channel frame cap and JSON depth limit: the frame size cap and reader bounds are unchanged.
