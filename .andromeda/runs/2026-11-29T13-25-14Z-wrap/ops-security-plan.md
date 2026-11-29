@row_set n=1 row=contract/channel-frames/hook-event-revalidation cell=promise seen=3 fact=F1 detector=D-security-input
value: kind is one of the five hook kinds, data an object, and for prompt-submitted text is a string and origin is harness or human; a turn-ended cause, when present, is a string in the closed nine-word turn-end cause set; an invalid event, child-exited included, is not appended.
basis: fct-ypmu4lz2, fct-lne4d4yf
because: The event kind set grows by the wrapper-written child-exited while the hook kinds stay five, and a hook.event of that kind is refused, so the hook.event promise must name that the new kind is no hook kind.
@row_add n=1 row=decision/gone-reading-from-wrapper-exit-only area=authentication-authorization fact=F2 detector=none
name: Gone instance's end read from the wrapper's own line
rule: Whether a gone instance ended on purpose is read only from the wrapper's own child-exited line after the newest session-start; a hook-written session-end decides no gone reading, so a lost or forged session-end cannot keep an instance out of an unnamed viola up.
why: A hook's session-end can be lost, its append dropped while the log lock is held or its frame taken by a wrapper that dies before appending.
basis: fct-ypmu4lz2, fct-lseza5ve, fct-zay7uurh
because: The gone reader now decides on the wrapper's child-exited alone and no longer on the hook-written session-end, a trust decision about which writer's line selects what an unnamed up reopens that no standing row holds.
@row_add n=2 row=decision/child-exited-line-untraced area=data-protection fact=F3 detector=none
name: Child-exited line carries no data and is untraced
rule: The wrapper's child-exited event line carries an empty data object and is log-only: it opens no span and writes no process-log line.
state: provisional
basis: fct-ypmu4lz2, fct-wuq7yfqj, fct-ql2deurh
because: The chunk adds a new event line the wrapper writes, and the data protection rows keep what each such line carries and where it is traced, so its empty data and untraced write need a row of their own.
@row_add n=3 row=decision/r4-up-script-ends-own-processes area=authentication-authorization fact=F6 detector=none
name: R4 up script ends only its own processes
rule: The test-only R4 up rehearsal script ends only processes it started: the wrapper first, then the stand-in agent it recorded, taken from the snapshot's child pid only while that process's executable is the stand-in.
basis: fct-ypmu4lz2, fct-p5zs6wcf
because: The R4 script now ends the recorded stand-in agent as well as its wrapper, and like the R5 and R7 scripts' rows the limit on which processes it may signal must stand as its own row.
@row_none n=1 fact=F4 type=4
relied: the R4 rehearsal and the session-end-on-term integration case rely on the fake agent firing its recorded SessionEnd on SIGTERM; the standing test-seams-compiled-out row already holds the security rule for fake-agent seams, and the option itself is the test-plan's fake-agent CLI contract.
@row_none n=2 fact=F5 type=4
relied: a SIGKILLed multi-threaded wrapper whose leader reads gone still accepts on its listener, so a SessionEnd hook reaching it reads server-verify-failed; the standing hook-refusals-write-no-frame and hook-decision-detail/server-verify-failed rows already hold the fail-open and direct session-end append.
