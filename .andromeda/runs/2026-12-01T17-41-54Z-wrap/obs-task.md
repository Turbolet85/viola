@task_prose part=session
Once connected, a spine, session-end or dialog hook now always writes its channel frame, even when its 750 ms budget ran out before the request; the hook deadline bounds only the reply wait, so the deadline detail now means sent, no reply.
A new send bound of 500 ms on the frame write: each blocked send that moves no byte is cut at 500 ms (a stalled wrapper is cut; a slowly but steadily reading wrapper is not bounded in total, and that total bound is owed to a later chunk).
A write cut at the send bound fails the hook open with the new hook-decision detail word send-deadline, with no direct append; a session-end hook can reach deadline and channel-unreachable but never send-deadline, since its frame is tiny.
The diag-line schema was narrowed to what the build emits: the parse-rejected parser enum went 11 to 9 words (prompt-submitted and paste-text retired), the hook-decision detail enum went 8 to 7 words (strict-modes-failed and unverified-cli retired from it, send-deadline added); the process enum stays at 5.
The schema check now holds the process, parser and hook-decision detail enums equal to the code's literals, with a census that every parser word is emitted and every emitted parser word listed.
No schema word was admitted for the viola emit verb's process role, parser word or emitted-kind words, nor a subject for a non-Claude child; those are carried to later chunks.
@task_file n=1 path=crates/viola-channel/src/client.rs
what: the viola-channel client: the request with a deadline that hooks use, its frame write and bounded reply wait, its channel-request and channel-response lines and its channel.request span
@task_file n=2 path=crates/viola-channel/src/lib.rs
what: the viola-channel crate's public surface: its typed channel errors with fixed messages and the new send bound constant
@task_file n=3 path=src/cmd/hook.rs
what: the viola hook verb: spine, session-end and dialog hook handling, its fail-open path and its hook-decision detail codes
@task_file n=4 path=schemas/diag-line.v1.json
what: the diag-line v1 schema: the closed enums of the diagnostic line, among them process, the parse-rejected parser and the hook-invoked and hook-decision detail
@task_file n=5 path=tests/contract_diag_schema.rs
what: the diag schema contract check: the diag-line schema's event, process, parser and hook-decision detail enums held equal to the code's literals, with a census of emitted parser words
@task_item n=1 part=touches
The hook-decision detail fail-open codes contract: gains send-deadline, loses strict-modes-failed and unverified-cli, and loses its clause that no hook arm writes some of its words.
@task_item n=2 part=touches
The hook-decision detail deadline contract: deadline now means the frame went out and no reply came in time, by construction; a session-end hook to a wrapper that never reads ends on deadline with no direct append.
@task_item n=3 part=touches
The decision that the diagnostic line schema matches the event enum: it now also covers the process enum, the parser enum and the hook-decision detail enum, each equal to the code's literals.
@task_item n=4 part=touches
The parse-rejected detail control-character contract: it names the paste-text parser as in the schema but never emitted; paste-text has now left the schema's parser enum.
@task_item n=5 part=touches
The decision that schema words no build can emit are removed: applied again, four words removed (parser prompt-submitted and paste-text; hook-decision detail strict-modes-failed and unverified-cli).
@task_item n=6 part=touches
The additive-only schema decisions (diag schema, log schema, log fields additive only): the closed enums narrowed by removing unemitted words, under the unemittable-words exception.
@task_item n=7 part=touches
Any row whose cell holds the parse-rejected parser word list or its count (11 now 9), or names prompt-submitted or paste-text as a diag parser word: the per-parser parse-failure counts, the parse-rejected additive fields.
@task_item n=8 part=touches
Any row whose cell holds the hook-decision detail word list or its count (8 now 7): the hook-invoked and hook-decision additive fields, the hook decision line rows, the dialog hook lines.
@task_item n=9 part=touches
Rows that place strict-modes-failed or unverified-cli on a hook-decision line: those words now stand only in process-exit and parse-rejected, and in the trust-record line respectively.
@task_item n=10 part=touches
The hook latency and deadline rows (hook latency budget, spine hook budget, session-end hook budget, their perf gates): the 750 ms deadline now bounds only the reply wait; a 500 ms per-blocked-send bound is new and below the spine deadline; the spine hook's total time past a slow steady reader is not bounded.
@task_item n=11 part=touches
The hook fail-open rows (hook fails open silently, fail-open logged to the hook file, hook always exits zero, dialog hook fails open): a new fail-open cause, send-deadline, with no direct append.
@task_item n=12 part=touches
The hook-decision channel-unreachable rows: a session-end makes its direct append only on channel-unreachable (a frame never sent); send-deadline and deadline make none.
@task_item n=13 part=touches
The decision that send refusal is logged by each deciding side, which lists a hook-decision detail among send-refused causes.
@task_item n=14 part=touches
The channel line rows (channel-response always logged, channel-request and channel-response fields and corr): on the hook's request, channel-request is now logged on the calling thread and a failed frame write logs its channel-response there.
@task_item n=15 part=touches
The span rows over the channel and hook (the viola hook span chain, the IPC crate's sync instrumentation, the span not carried into threads): the channel.request span is now carried on the calling thread for the bounded request.
@task_item n=16 part=touches
The fixed error message rows (typed errors with fixed Display, error messages interpolate nothing): a new channel error variant for a write not made in time, with a fixed message interpolating nothing.
@task_item n=17 part=touches
The dialog hook rows (dialog log fields on the hook lines, the dialog hook-decision deadline_hit): the dialog arm now reads a write cut at the send bound as send-deadline.
@task_item n=18 part=touches
The process role rows (the diagnostic line process field, every log line process, one log file per role): the five roles unchanged, now held equal between both schemas and the code's role list.
@task_item n=19 part=touches
The schema conformance gate rows (G4, emitted lines schema-checked in integration and E2E tests): every test-home diagnostics line validates against the narrowed enums, green on CI.
@task_item n=20 part=touches
The diag-line subject enum rows: no subject added for a non-Claude child; the claude-child subject stays the only child subject.
@task_fact n=1 slug=log-coverage
fact: The hook-decision detail word send-deadline: a spine or dialog hook whose frame write is cut at the send bound fails open with send-deadline and makes no direct append; a session-end hook never reaches it.
@task_fact n=2 slug=slo-invariants-telemetry-budgets
fact: A hook's frame write is bounded at 500 ms per blocked send that moves no byte, below the spine deadline; a total bound on the write from its start is not given and is owed.
@task_fact n=3 slug=log-coverage
fact: Once connected, a hook always writes its frame whatever its deadline left; the hook deadline bounds only the reply wait.
@task_fact n=4 slug=log-coverage
fact: The diag-line schema holds no process role, no parser word and no emitted-kind word for the viola emit verb yet; each enters the schema with its emitter.
@task_fact n=5 slug=log-coverage
fact: The diag-line schema holds no subject for a non-Claude child yet; it enters with that child's process-start fields.
@task_item n=1 part=untouched
The events log, state-recovered and snapshot replay rows: no product event or state recovery changed.
@task_item n=2 part=untouched
Panic capture and panic outcome by role rows: no panic path changed.
@task_item n=3 part=untouched
PII, secret scan, artifact upload and detail-file line rows: no content field and no upload changed.
@task_item n=4 part=untouched
The viola run start rows: start spans, start exit-1 details, the version gate, pin copy and heartbeat liveness.
@task_item n=5 part=untouched
The paste-text verb's own rows and the wrapper send-refused details (paste-cut, turn-running, input-not-ready): they share the token paste-text but are not the diag parser word.
@task_item n=6 part=untouched
The viola verify, plugin install, console and terminal output rows.
@task_item n=7 part=untouched
Metric coverage rows and the OTel, exporter, reporter and network absences.
