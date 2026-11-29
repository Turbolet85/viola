@row_set n=1 row=contract/fake-agent-exit/exit-triggers cell=promise seen=2 detector=none
value: The fake agent exits on \x03 or at stdin EOF, exits 1 on Enter on the trust form's No, and under --session-end-on-term exits 0 on SIGTERM after firing its recorded SessionEnd; before it exits it waits for a hook still running and starts no other.
basis: fct-ypmu4lz2, fct-qu5wa36s
because: The fake agent gains a SIGTERM exit under --session-end-on-term, so the closed list of its exit triggers must name it.
@row_set n=2 row=contract/viola-wait/non-waking-records cell=promise seen=2 detector=none
value: Activity and wheel records, child-exited records, and a harness-origin prompt-submitted, never wake a parked wait.
basis: fct-ypmu4lz2, fct-qu5wa36s
because: The new child-exited kind is log-only and outside the wait wake set, so the list of records that never wake a wait must include it.
@row_set n=3 row=decision/killed-wrapper-endpoint-wait cell=rule seen=1 fact=F5 detector=none
value: After a stop or a kill the endpoint is gone when a connect is refused or the path is absent, never by waiting for the file to vanish; an exit code is not the endpoint gone, nor is a killed wrapper's pid reading gone, so a test acting on its absence first waits until the endpoint's holder is gone.
basis: fct-zay7uurh
because: A SIGKILLed multi-threaded wrapper's leader reads gone by its start time while its other threads still hold an accepting listener, so the rule for when a killed wrapper's endpoint is gone must say the pid reading is not enough.
@row_add n=1 row=contract/fake-agent-cli/session-end-on-term area=7-test-data-fixtures fact=F1 detector=none
boundary: viola-fake-agent command line
item: --session-end-on-term
promise: The argv-only --session-end-on-term makes the fake agent ignore SIGHUP and block SIGTERM from its first step; on SIGTERM it fires the recorded SessionEnd, waits for its hook, closes its hooks, drops its registry row and exits 0, and an ended input waits up to TERM_WAIT for it.
basis: fct-ypmu4lz2, fct-qu5wa36s
because: The fake agent gains a new argv option at its command-line boundary, which the plan names as an expected test-plan amendment.
@row_add n=2 row=decision/r4b-rehearsal-ends-as-a-shutdown area=6-e2e-test-strategy fact=F2 detector=none
name: R4b rehearsal ends its fleet as a shutdown does
rule: The R4b rehearsal ends each instance as a shutdown does: its wrapper is TERMed and gone, then its stand-in is TERMed and its session-end awaited; a session-end that does not come reads r4: red precondition=no-session-end.
basis: fct-ypmu4lz2, fct-uurwi76p
because: The R4 rehearsal's ending order and its new precondition word are a gate surface the e2e strategy states nowhere yet.
@row_add n=3 row=decision/events-read-after-stop-keeps-the-home area=integration-test-strategy fact=F3 detector=none
name: Events read after a stop keep the test home
rule: A case that reads an instance's events log after stopping its wrapper stops it by the stop that keeps the test home.
why: A plain stop drops the stamped home, removing the test home and the log with it.
basis: fct-ngdoeehw
because: The chunk measured that a plain stop removes the test home before a later events-log read, a convention the integration strategy does not yet hold.
@row_add n=4 row=decision/child-exited-written-by-the-wrapper-alone area=unit-test-strategy fact=F4 detector=none
name: child-exited written by the wrapper alone
rule: An event line of kind child-exited is written only by the wrapper; a hook-sent event of that kind is refused and never appended.
guard: hook_event_refuses_a_child_exited_kind
basis: fct-ypmu4lz2, fct-lne4d4yf
because: The new kind decides the gone reading, so only the wrapper may write it, and no unit row states that control yet.
