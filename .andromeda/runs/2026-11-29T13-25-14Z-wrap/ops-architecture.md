@row_set n=1 row=decision/up-selection-rule cell=rule seen=3 detector=none
value: viola up skips a live or stale instance and takes a named gone one whatever its heartbeat and log read, an unnamed one only when its heartbeat predates the host boot and its events log holds no child-exited after its newest session-start, so a child that exited by itself stays down.
basis: fct-lrtpi44v
because: The unnamed up now leaves out only an instance whose child exited by itself after its newest start, and no session-end decides the reading any more, so the row's session-end clause is false.
@row_set n=2 row=decision/wrapper-events-log-only cell=rule seen=6 detector=D-arch-resources
value: Event kinds the wrapper appends (`wheel`, `lineage`, `launch`, `window`, `send-issued`, `send-confirmed`, `send-refused`, `link`, `unlink`, `child-exited`) are log-only and never wake `wait`.
basis: fct-ypmu4lz2
because: The wrapper now appends the new log-only kind `child-exited`, outside the wait wake set, so the row's list of wrapper-appended kinds is incomplete.
@row_set n=3 row=decision/one-gone-reader cell=rule seen=1 fact=F5 detector=none
value: viola up's selection and the fleet console read gone instances through one gone reader of the board read model, and neither keeps a gone classification of its own; the reader reads an instance exited only for a child-exited after its newest session-start, and no session-end decides a gone reading.
basis: fct-lseza5ve
because: The one gone reader now decides an exited reading on the wrapper's child-exited record alone, never on a session-end, and the row naming that reader says nothing of what it reads.
@row_set n=4 row=contract/hook-event/kind cell=promise seen=1 fact=F4 detector=none
value: One of session-start, prompt-submitted, turn-ended, session-end, activity, never a wrapper kind such as child-exited; data is an object; an invalid event is not appended and an append failure is -32603.
basis: fct-lne4d4yf
because: A hook.event of the new wrapper-only kind child-exited is refused and not appended, and the hook-appendable kinds stay the five, which the closed list now says outright.
@row_add n=1 row=contract/normalised-event-kinds/child-exited area=conventions fact=F1 detector=D-arch-resources
boundary: normalised event kinds
item: child-exited
promise: `child-exited` is a normalised event kind, appended by the wrapper alone, log-only, that never wakes `wait`.
basis: fct-ypmu4lz2
because: The chunk adds the normalised event kind child-exited, written only by the wrapper and outside the wait wake set, and the closed kind list has no row for it.
@row_add n=2 row=contract/event-data/child-exited area=standard-contracts fact=F2 detector=D-arch-resources
boundary: event data
item: `child-exited`
promise: `{}`, with `source: wrapper`.
basis: fct-wuq7yfqj
because: The event-line kind set grows by child-exited with empty data, and the per-kind event data contract has no row for it.
@row_add n=3 row=contract/wrapper-event-appends/child-exited area=standard-contracts fact=F3 detector=D-arch-resources
boundary: wrapper event appends
item: `child-exited`
promise: The wrapper appends one `child-exited` with `source: wrapper` after the child's process exit, only when the child exited with code 0 on its own process handle; a nonzero exit, a signal, the wrapper's kill, a worker panic or a terminated wrapper append none, for run, revive and adopt starts alike.
basis: fct-lsezo7bp
because: The wrapper now appends exactly one child-exited at a child's own clean exit and none otherwise, a promise on the events log that no wrapper-append row holds.
