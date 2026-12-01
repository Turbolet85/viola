@task_prose part=session
Once connected, a hook now always writes its frame to the wrapper on the calling thread, and only the wait for the reply is bounded by the hook's deadline; the detail word deadline now means sent, no reply.
A new write bound SEND_DEADLINE (500 ms) is the socket's send timeout: each blocked send that moves no byte is cut at 500 ms; a slow but steady reader is not bounded in total, and that total bound is owed to a later chunk.
A write cut at that bound fails open under a new fixed code word send-deadline, on the spine hook arms and on the dialog arm, through a new channel error variant whose message interpolates nothing.
Measured: a SessionEnd's frame is about 150 B and never blocks, so a SessionEnd reaches deadline or channel-unreachable, never send-deadline, and makes no direct append on send-deadline.
The diagnostics-line schema was made equal to what is emitted: the hook-decision detail enum gains send-deadline and loses strict-modes-failed and unverified-cli (8 to 7 words); the parse-rejected parser enum loses prompt-submitted and paste-text (11 to 9 words); the process enum stays at its five roles, now pinned by an equality test.
No new process role, child subject or emitted-kind word was admitted to the schema; those are recorded as decisions with no schema word.
@task_file n=1 path=crates/viola-channel/src/client.rs
what: the IPC channel client between viola hook and the wrapper — the request with its deadline, now the frame write and its 500 ms send bound
@task_file n=2 path=crates/viola-channel/src/lib.rs
what: the IPC channel crate's public surface — its thiserror error enum, now with the send-deadline variant, and the send bound constant
@task_file n=3 path=src/cmd/hook.rs
what: viola hook, the event and dialog calls the agent's hooks make to the wrapper — their fail-open detail code words
@task_file n=4 path=schemas/diag-line.v1.json
what: the run diagnostics line schema — the closed enums of process roles, parser words and hook-decision detail words
@task_file n=5 path=tests/contract_diag_schema.rs
what: the diagnostics schema contract test — the census and equality checks of the schema enums against the emitted literals
@task_item n=1 part=touches
decision/thiserror-messages-interpolate-nothing: a new channel error variant for a cut write carries a fixed message, channel frame could not be written in time, interpolating nothing.
@task_item n=2 part=touches
decision/time-bounds-fall-on-the-driver and decision/time-bounds-never-on-human: a new 500 ms bound on a hook's frame write falls on the hook process, never on the human; the hook's reply wait keeps its own deadline.
@task_item n=3 part=touches
decision/no-unwarned-timeouts: the new send bound cuts a stalled write to the wrapper and fails open under a named code word rather than hanging the hook.
@task_item n=4 part=touches
contract/hook-call rows (viola hook event and dialog calls): the hook and dialog calls gain a failure outcome, send-deadline, when the frame write to the wrapper is cut; deadline now means the frame went out and no reply came.
@task_item n=5 part=touches
contract/hook-call/strict-modes-failed: strict-modes-failed left the hook-decision detail enum of the diagnostics schema (no hook arm writes it there); it still stands for process exit and parse rejections, so check the row names no hook-decision detail.
@task_item n=6 part=touches
contract/code-word/format, decision/codes-beside-plain-word and decision/unlisted-code-words-stay-visible: a new kebab-case code word send-deadline is taken; unverified-cli and strict-modes-failed are freed as hook-decision detail words only.
@task_item n=7 part=touches
decision/peer-replies-screened-to-code-words: the dialog arm now reads a write cut at the send bound as the code word send-deadline, its detail mapping moved into one method.
@task_item n=8 part=touches
decision/run-diagnostics-off-terminal and contract/tui-passthrough/run-diagnostics: the run diagnostics line schema changed its closed enums (hook-decision details 8 to 7, parser words 11 to 9); diagnostics still go to the diagnostics file, never the terminal.
@task_item n=9 part=touches
contract/log-identity/process: the process roles of a diagnostics line are now pinned equal to a five-role literal by a contract test; the five roles are unchanged.
@task_item n=10 part=touches
decision/error-bodies-have-writer-and-witness: every schema parser word and hook-decision detail word must now have an emitter in the source, checked by a census; words with no writer were retired.
@task_item n=11 part=touches
decision/dialog-hold-bounds-the-driver: the dialog call's frame is always written once connected and its write is bounded per blocked send at 500 ms, beside the reply wait the hold bounds.
@task_fact n=1 slug=cognitive-accessibility
fact: A hook's frame write to the wrapper is bounded at 500 ms per blocked send that moves no byte; the bound falls on the hook process, never on the human, and a cut write fails open under send-deadline.
@task_fact n=2 slug=a11y-scope-summary
fact: viola hook event and dialog calls: a frame write cut at the send bound fails open with the fixed code word send-deadline; a SessionEnd never reaches it and makes no direct append on it.
@task_item n=1 part=untouched
The viola list board, its captions, colour, SGR, dim, bold, amber and NAME truncation rows: no board or colour output changed.
@task_item n=2 part=untouched
CLI refusal layout, unable and hint lines, exit codes and --json failure documents: no CLI refusal or exit code changed.
@task_item n=3 part=untouched
TUI passthrough rows on human keystrokes, terminal bytes, focus, mouse and resize sequences, vendor content and the vt100 feed panic: the wrapper's terminal side did not move.
@task_item n=4 part=untouched
contract/send-refusal/no-prompt-submitted and the paste-text verb: the retired parser words prompt-submitted and paste-text are diagnostics parser words only; the viola send refusal and the paste-text verb are unchanged.
@task_item n=5 part=untouched
Revive, link, unlink, plugin install, verify, up, switch, wait and help output contracts: no such verb changed.
@task_item n=6 part=untouched
Screen-reader targets, manual keyboard and Orca passes, CI integration, SLO and the absences: no a11y harness, gate or capability changed.
@task_item n=7 part=untouched
The instance-unreachable detail rows: the CLI frame verbs' unreachable details are unchanged; send-deadline is a hook detail only.
