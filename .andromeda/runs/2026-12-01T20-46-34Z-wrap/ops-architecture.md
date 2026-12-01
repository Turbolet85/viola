@row_set n=1 row=decision/hook-frame-send-bound cell=rule seen=1 detector=D-arch-decisions
value: A hook's frame write to its wrapper is bounded in total, ending by SEND_DEADLINE from its start or, for a hook.event, by the spine deadline from the hook's start if sooner, then one attempt that does not wait; a cut write fails open with the send-deadline detail and makes no direct append.
basis: fct-sj4ex7bl
because: The hook frame write's bound moved from a send timeout per blocked send to a total bound capped at the spine deadline with one non-waiting attempt past it, so the row's per-send clause is false.
@row_set n=2 row=decision/spine-deadline cell=except seen=2 detector=none
value:
basis: fct-m5kyxu2k
because: Every tier's frame write is now capped at the spine deadline from the hook's start, so the exception for a slow but steady reader no longer holds and the row returns to its wording before it.
@row_set n=3 row=contract/hook-tiers/sync-spine cell=promise seen=3 detector=none
value: SessionStart, UserPromptSubmit, Stop and StopFailure run synchronously with no reply body within viola's spine deadline; SessionEnd inside its 1.5 s budget, never raised.
basis: fct-m5kyxu2k
because: A frame write a slow wrapper holds is now cut at the spine cap, so the excepted case is gone and the promise returns to its wording before the exception.
@row_set n=4 row=contract/hook-tiers/ordering-spine cell=promise seen=3 detector=none
value: SessionStart, UserPromptSubmit, Stop and StopFailure each write their `hook.event` and exit 0 within viola's spine deadline, below the 5 s `timeout` they get in `hooks.json`; a hook whose checks run past the deadline still attempts its frame once connected, in one attempt that does not wait.
basis: fct-ycmg4dn2
because: A frame write no longer runs past the spine deadline: a connected hook past its cap makes one non-waiting attempt, so the promise that it still writes its frame past the deadline must say so.
@row_set n=5 row=decision/spine-hook-loses-event-not-turn cell=rule seen=2 detector=none
value: A spine hook that cannot reach its endpoint within the deadline, or whose frame write is cut at the send bound, records the failure in `diagnostics/` and exits 0, so the event is lost; a connected hook always attempts its frame, and a reply missing at the deadline reads sent, no reply.
basis: fct-sj4ex7bl
because: The frame write is now cut at its total bound, so a connected hook attempts its frame rather than always writing it whole.
@row_set n=6 row=decision/agent-contract-crate-direction cell=rule seen=2 detector=D-arch-resources
value: viola-agent, the agent adapter contract crate, is sync and std-only and depends only on viola-core and third-party crates; the root bin, viola-agent-claude, viola-mcp and the test-only viola-e2e depend on it.
basis: fct-xer6dwwn
because: viola-e2e gained a workspace path dependency on viola-agent, so the row naming the crates that depend on the contract crate must name it.
@row_add n=1 row=decision/total-write-bound-own-deadline area=established-decisions fact=F1 detector=D-leaf-figures
name: A total write bound keeps its own deadline
rule: A total bound on a write to a Unix stream socket keeps a deadline of its own and hands the socket waiting attempts of at most ATTEMPT_MAX, one buffer allocation; neither a send timeout nor one large waiting write bounds the write.
why: On Linux a Unix stream socket re-arms its send timeout for each buffer allocation inside one send, so a steady reader holds a large write past any send timeout.
basis: fct-cjkigofe
because: The chunk measured that a send timeout and one large waiting write both fail to bound a write to a steady reader, and the bound it built rests on its own deadline and allocation-sized attempts.
@row_add n=2 row=contract/hook-role-file-order/channel-response-before-hook-decision area=occupied-resources fact=F2 detector=none
boundary: hook-<name>.ndjson line order
item: channel-response before hook-decision
promise: A hook's channel-response line is written before the channel client hands the reply back, so in hook-<name>.ndjson it always precedes that hook's hook-decision line.
basis: fct-ycmg4dn2
because: The client's reply thread now writes its channel-response line before the reply goes back, an order the hook role file's readers rely on and no row states.
@row_add n=3 row=contract/hook-decision-detail/send-deadline area=occupied-resources fact=F3 detector=D-arch-resources
boundary: hook-decision detail
item: send-deadline
promise: One hook-decision line written by a spine, dialog or async-tier hook whose frame write is cut at its total bound; any other async-tier notify error reads channel-unreachable.
basis: fct-ycmg4dn2
because: The async tier now writes send-deadline on a cut beside the spine and dialog tiers, and architecture registers no row for this hook-decision detail word.
