@row_set n=1 row=decision/diag-schema-matches-event-enum cell=rule seen=1 detector=none
value: A hand-maintained JSON Schema of the process-log line is committed, and its event, process, parser and hook-decision detail enums must each equal the code's ObsEvent variants and closed literals, asserted by a tests-owned check.
basis: fct-jny43tnq, fct-tarftir4, fct-rjlfyw6p
because: The schema equality check now also holds the process, parser and hook-decision detail enums equal to the code's literals, so the decision grows from the event enum alone to all four.
@row_set n=2 row=contract/hook-decision-detail/fail-open-codes cell=promise seen=1 detector=D-obs-instrumentation
value: oversize-stdin, malformed-json, channel-unreachable, server-verify-failed, socket-dir-refused, deadline, send-deadline.
basis: fct-tarftir4, fct-rmrowrzk, fct-jny43tnq
because: The hook-decision detail enum gains send-deadline and loses the two words no hook arm writes, so the list gains the word and the clause about the unwritten pair goes.
@row_set n=3 row=contract/hook-decision-detail/deadline cell=promise seen=1 fact=F3 detector=none
value: Written by a spine or SessionEnd hook whose hook.event frame went out and got no reply by the hook's 750 ms deadline, beside the dialog hook's own use; once connected the frame is written whatever the deadline left, which bounds only the reply wait; the hook fails open, no SessionEnd direct append.
basis: fct-vegii25s, fct-uyh2sher, fct-uo5k5o5o
because: Once connected a hook now always writes its frame and the deadline bounds only the reply wait, so deadline reads sent with no reply by construction.
@row_set n=4 row=decision/unemittable-schema-words-removed cell=rule seen=1 fact=F4 detector=none
value: A closed word of the diag-line schema enters it only with its emitter, and one that no build can emit leaves the schema with its emitter; os is closed at linux.
basis: fct-jny43tnq, fct-m6w766mv, fct-rmrowrzk
because: The viola emit verb's process role, parser word and emitted-kind words were kept out of the schema until their emitter lands, so the convention now rules entry as well as removal.
@row_set n=5 row=contract/parse-rejected-detail/control-character cell=promise seen=1 detector=none
value: Never emitted on a parse-rejected line, no paste-text parser standing in the diagnostics schema: a control character in a paste is refused as send-refused not-delivered.
basis: fct-tarftir4, fct-rmrowrzk, fct-v3bwujfy
because: The paste-text parser word left the diag-line schema's parser enum, so the row can no longer say the detail is listed for it.
@row_set n=6 row=contract/dialog-spans/span-chain cell=promise seen=1 detector=D-obs-instrumentation
value: hook.handle › channel.request(hook.dialog) on the calling thread, its reply read on a helper → channel.dispatch › run.dialog_register › run.dialog_await; the decision is the hook-decision line inside hook.handle, not a span; driver side answer.client › channel.request(answer) → channel.dispatch.
basis: fct-vegii25s, fct-fxqguqln
because: The bounded request now writes its frame and carries the channel.request span on the calling thread, only the reply wait running on a helper thread, so the span no longer stands on a thread of its own.
@row_add n=1 row=contract/hook-decision-detail/send-deadline area=log-coverage fact=F1 detector=D-obs-instrumentation
boundary: hook-decision detail
item: send-deadline
promise: Written by a spine or dialog hook whose frame write is cut at the send bound; the hook fails open and makes no direct append; a SessionEnd hook never reaches it, its frame too small to block on an unread connection.
basis: fct-tarftir4, fct-vegii25s, fct-uyh2sher, fct-jny43tnq
because: The chunk adds send-deadline to the closed hook-decision detail enum, and the plan owes it its own row beside the other detail words.
@row_add n=2 row=decision/hook-frame-write-send-bound area=slo-invariants-telemetry-budgets fact=F2 detector=none
name: Hook frame write bounded per blocked send
rule: A hook's frame write is cut once a single blocked send moves no byte for 500 ms, a bound below the spine deadline; a wrapper that keeps reading slowly is not cut, the write having no total bound.
guard: client_request_until_bounds_its_write_to_a_wrapper_that_never_reads; send_deadline_is_below_the_spine_deadline
basis: fct-vegii25s, fct-k6ry7bn4, fct-uyh2sher, fct-uo5k5o5o
because: The chunk bounds the hook's frame write at 500 ms per blocked send, and no row of the plan states a send bound.
@row_none n=1 fact=F5 type=9
what: The non-Claude child subject entering the schema with its process-start fields is an owed item, the route's carry on Generic worker start.
