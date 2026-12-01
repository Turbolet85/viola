@row_set n=1 row=decision/hook-connect-deadline cell=rule seen=3 detector=none
value: The connect deadline a hook passes to the channel client is 750 ms, kept below the spine deadline; once connected, the hook always writes its hook.event frame, and the same deadline bounds only the wait for the reply.
basis: fct-vegii25s, fct-jny43tnq, fct-uyh2sher
because: request_until now writes the frame on the calling thread before the bounded reply wait, so the deadline no longer bounds the write and the row must say it bounds the reply alone.
@row_set n=2 row=decision/spine-hook-loses-event-not-turn cell=rule seen=1 fact=F1 detector=D-arch-decisions
value: A spine hook that cannot reach its endpoint within the deadline, or whose frame write is cut at the send bound, records the failure in `diagnostics/` and exits 0, so the event is lost; a connected hook always writes its frame, and a reply missing at the deadline reads sent, no reply.
basis: fct-uyh2sher, fct-uo5k5o5o, fct-jny43tnq
because: Once connected a spine hook always writes its frame and the deadline word means sent, no reply, so the row's «cannot write within the deadline» no longer holds and is narrowed to the unreachable endpoint and the cut write.
@row_set n=3 row=decision/sync-hooks-wait-for-the-append cell=rule seen=1 detector=none
value: A spine-tier or SessionEnd hook writes hook.event as a request once connected and waits, inside its one hook deadline, for the wrapper's null reply written after the event line is appended, so sequential spine hooks land in order; an async-tier hook keeps the id-less unanswered notification.
basis: fct-vegii25s, fct-jny43tnq
because: The frame is now written before the bounded wait whatever the deadline left, so the request is no longer sent inside the deadline and only the reply wait is.
@row_set n=4 row=contract/hook-tiers/ordering-spine cell=promise seen=2 detector=none
value: SessionStart, UserPromptSubmit, Stop and StopFailure each write their `hook.event` and exit 0 within viola's spine deadline, below the 5 s `timeout` they get in `hooks.json`; a hook whose checks or frame write run past the deadline still writes its frame once connected.
basis: fct-jny43tnq, fct-uyh2sher
because: The plan's expected amendment adds the exception for a start whose checks or write run past the deadline, since the frame is now always written once connected.
@row_set n=5 row=decision/spine-deadline cell=except seen=1 detector=D-arch-decisions
value: A frame write that a wrapper reads slowly but steadily is bounded per blocked send, not in total, so such a hook can run past the deadline.
basis: fct-uyh2sher, fct-k6ry7bn4
because: The built send bound cuts only a blocked send that moves no byte, so a slowly reading wrapper can hold a spine hook past the 1 s deadline and the row must name that exception.
@row_set n=6 row=contract/hook-tiers/sync-spine cell=promise seen=2 detector=none
value: SessionStart, UserPromptSubmit, Stop and StopFailure run synchronously with no reply body within viola's spine deadline, a frame write a slow wrapper holds past it excepted; SessionEnd inside its 1.5 s budget, never raised.
basis: fct-uyh2sher, fct-k6ry7bn4
because: The write is bounded per blocked send, not in total, so a spine hook whose frame a slow wrapper reads can run past the spine deadline.
@row_set n=7 row=contract/hook-tiers/session-end cell=promise seen=2 fact=F3 detector=none
value: Sync within about 1 s: the channel, else, only when the frame was never sent, a direct try-lock append of the event, else nothing; its frame never blocks on the write, so it fails open as deadline or channel-unreachable, never send-deadline; `hooks.json` gives it no `timeout` key.
basis: fct-uyh2sher, fct-k6ry7bn4, fct-uo5k5o5o
because: A SessionEnd's frame never blocks on a never-read wrapper, so the tier reaches deadline or channel-unreachable and never send-deadline, and the row must say which arms a SessionEnd can reach.
@row_set n=8 row=contract/diag-line/format cell=promise seen=1 fact=F5 detector=D-arch-resources
value: Owned by obs and fixed by schemas/diag-line.v1.json, whose closed process, parser and hook-decision detail enums equal the literals the code emits; one line per write; folder 0700, files 0600.
basis: fct-tarftir4, fct-rjlfyw6p, fct-rmrowrzk
because: The schema's process, parser and hook-decision detail enums are now held equal to the emitted literals, unwritten words removed, so the format row says the schema matches what the code writes.
@row_add n=1 row=decision/hook-frame-send-bound area=established-decisions fact=F2 detector=D-arch-decisions
name: Hook frame write under a send bound
rule: A hook's frame write to its wrapper runs under a 500 ms send timeout, kept below the spine deadline, that cuts each blocked send moving no byte, never the write in total; a cut write fails open with the send-deadline detail and makes no direct append.
guard: send_deadline_is_below_the_spine_deadline
basis: fct-vegii25s, fct-uyh2sher, fct-uo5k5o5o
because: The chunk lands SEND_DEADLINE as the stream's send timeout with its own fail-open word, a new decision no standing row holds, stated as built per blocked send.
@row_add n=2 row=contract/hook-decision-detail/send-deadline area=occupied-resources fact=F4 detector=D-arch-resources
boundary: hook-decision detail
item: send-deadline
promise: One hook-decision line when the hook's frame write to its wrapper was cut at the send bound; the hook failed open and made no direct append.
basis: fct-tarftir4, fct-vegii25s, fct-iuh6widg
because: The hook-decision detail enum gains send-deadline, a new occupied word that the registry must list beside socket-dir-refused.
