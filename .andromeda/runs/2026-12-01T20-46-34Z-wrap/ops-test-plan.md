@row_set n=1 row=decision/harness-boot-creates-stamps-and-starts cell=rule seen=1 detector=D-tests-obs-harness
value: The harness boot takes a fresh home under a new session folder, stamps it through viola verify where the booted adapter kind stamps, unless asked to leave it unstamped, then starts one wrapper per instance under a supervisor and waits until each is ready.
basis: fct-ycmg4dn2
because: The stamp step is now decided by the booted adapter kind (stamps per kind, claude stamping), so the row's unconditional stamp step must name the adapter's.
@row_add n=1 row=contract/harness-boot/agent area=5-command-implementation fact=F1 detector=D-tests-obs-harness
boundary: harness boot
item: --agent
promise: --agent takes a word from the closed adapter set, default claude; only claude boots, and generic or agy is a usage error with detail arguments, exit 2, before any build and with no session dir.
basis: fct-r4cbsjtq
because: The harness boot gains the --agent flag over the closed adapter set, and no row states its words, default or refusal.
@row_add n=2 row=contract/session-json/agent area=pid-file fact=F2 detector=D-tests-obs-harness
boundary: harness session.json
item: agent
promise: agent is the adapter kind's word, written in session.json and supervise.json alike; a missing agent reads claude, and a word outside the closed set fails the record's parse.
basis: fct-wy3e7oz6
because: The harness records gain an agent member that status and cleanup read, and no row of the record's members names it.
@row_add n=3 row=decision/agent-stand-in-census area=test-data-bootstrap fact=F4 detector=none
name: Stand-in census across the closed adapter set
rule: Every program name of every adapter kind in the closed set resolves to its stand-in in the session bin before the inherited PATH, held by one census over the whole set.
guard: every_kind_program_resolves_to_its_stand_in_before_the_inherited_path
basis: fct-4vdjgt2v
because: The stand-ins are now planted per adapter kind's program names, and the census that holds every kind to its stand-in has no row.
@row_add n=4 row=decision/readiness-and-status-per-agent-kind area=5-command-implementation fact=F5 detector=D-tests-obs-harness
name: Readiness and status derived per adapter kind
rule: Harness boot readiness and the status state are derived per adapter kind, status taking the kind from the supervise spec or else the session record, while the status document keeps one shape for every kind.
basis: fct-r4cbsjtq
because: Readiness and status now dispatch on the adapter kind with the document unchanged, a rule the generic and agy boot arms must follow.
@row_add n=5 row=decision/hook-frame-bound-asserted-two-ways area=10-quality-gates-coverage-targets fact=F6 detector=D-tests-coverage
name: Hook frame write bound asserted two ways
rule: The hook frame write's total bound is asserted against a slow steady reader on a real socket, for request and notify alike, ending send-deadline, and by unit cases over an injected clock: a cut inside the bound and one non-waiting attempt past the cap.
why: Linux arms the socket send timeout afresh for each buffer allocation inside one send, so a send timeout alone bounds no write against a steady reader.
guard: client_request_until_bounds_its_write_to_a_slow_steady_reader, write_frame_until_cuts_a_steady_writer_at_its_cut
basis: fct-4vdjgt2v
because: The hook frame write gained a total bound held by real-socket and injected-clock cases, and no row states how that bound is asserted.
@row_add n=6 row=contract/hook-line-order/channel-response area=log-format fact=F7 detector=D-tests-obs-harness
boundary: hook role file line order
item: channel-response
promise: A hook's client channel-response line is written before the reply returns to the hook, so it precedes that hook's hook-decision line in the role file.
basis: fct-ycmg4dn2
because: The client's reply thread now writes its channel-response line before handing back the reply, and no row states the order of a hook's channel-response and hook-decision lines.
@row_none n=1 fact=F3 type=4
relied: the harness wrapper argv carries --agent with the kind's word before --, its child the session bin's stand-in for the kind's first program name
