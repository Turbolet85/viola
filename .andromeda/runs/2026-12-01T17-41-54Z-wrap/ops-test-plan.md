@row_set n=1 row=decision/hook-connect-deadline cell=rule seen=3 fact=F1 detector=none
value: The hook's own connect deadline is 750 ms, below the spine deadline the gate enforces; for a spine or SessionEnd hook it bounds the connect and the wait for the wrapper's reply after its append, not its frame's write, always made once connected; an Activity-tier hook awaits no reply.
basis: fct-vegii25s, fct-uyh2sher
because: Once connected the hook now always writes its frame, even past its budget, and the deadline bounds only the reply wait, so the row's claim that the deadline bounds the whole exchange no longer holds.
@row_set n=2 row=decision/hook-deadline-timing cell=except seen=1 detector=none
value: A spine hook's frame write once connected, cut per blocked send at SEND_DEADLINE and bounded in no total.
basis: fct-uyh2sher, fct-k6ry7bn4
because: The frame is now always written once connected and its write is bounded only per blocked send, so a spine hook can run past the spine deadline and the row must name that exception.
@row_set n=3 row=contract/viola-hook/deadline cell=promise seen=1 detector=none
value: Spine hooks finish within the spine deadline, and SessionEnd within about 1 s, save a frame write once connected, which each blocked send that moves no byte cuts at SEND_DEADLINE and nothing bounds in total.
basis: fct-uyh2sher, fct-k6ry7bn4
because: The built send bound cuts each blocked send, not the whole write, and the frame goes out whatever the deadline left, so the promise must state where it no longer holds.
@row_set n=4 row=decision/session-end-direct-append cell=rule seen=2 fact=F3 detector=none
value: A SessionEnd hook whose server check fails appends the session end directly; one whose hook.event request went out makes no direct append, whether its reply came late, as a fault or in another shape; a write cut at the send bound makes none, and a SessionEnd's frame never reaches that cut.
basis: fct-uyh2sher, fct-k6ry7bn4
because: The chunk adds the send-deadline cut, which makes no direct append, and measured that a SessionEnd's small frame can never reach it, so the row must say which arm a SessionEnd can and cannot reach.
@row_add n=1 row=decision/channel-send-deadline area=10-quality-gates-coverage-targets fact=F2 detector=D-leaf-figures
name: Channel send bound below the spine deadline
rule: The channel client's send bound SEND_DEADLINE sits below the spine deadline and cuts each blocked send of a frame that moves no byte; it is no total bound on the write, so a wrapper reading slowly but steadily can hold a write past it.
guard: send_deadline_is_below_the_spine_deadline
basis: fct-vegii25s, fct-uyh2sher, fct-k6ry7bn4
because: The chunk adds a bound on the channel write held below the spine deadline, and no row of test-plan states a send bound; the row names it by its constant in the built words.
@row_add n=2 row=decision/diag-schema-enums-held-to-literals area=6-e2e-test-strategy fact=F4 detector=D-tests-count-literals
name: Diagnostics schema enums held to literal lists
rule: The diag-line schema's process, parse-rejected parser and hook-decision detail enums are each held equal to a literal list of the product's words, and a census of the source tree holds every listed parser word emitted and every emitted parser word listed.
guard: the contract_diag_schema census suite
basis: fct-tarftir4, fct-rjlfyw6p, fct-cskyynqj
because: The chunk adds equality and census checks over three closed schema enums, a contract test decision no standing row says.
@row_none n=1 fact=F5 type=5
what: The removal of four words from closed schema enums is a change to the list itself, held by the diag-line schema and obs-plan's per-word rows; test-plan carries no row for any of the four as a diagnostics word.
@row_none n=2 fact=F6 type=4
relied: Every channel-request line is logged before its frame is written, and a failed write still logs its channel-response line at once.
