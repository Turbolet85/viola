@fit n=1 row=decision/hook-connect-deadline sha=9dbbd111f751 v=fits type=1
@fit n=2 row=decision/hook-deadline-timing sha=a0363b5572a5 v=not_master type=4
why: The exception retells how the write bound is built (a per-send timeout, no total bound) with no reason stated, and the missing total bound is an owed carry; the code and the route hold it.
@fit n=3 row=contract/viola-hook/deadline sha=8903240f4a4d v=not_master type=4
why: The value lengthens the deadline promise with how the write bound is built (each blocked send cut at SEND_DEADLINE, no total), a mechanism the code holds.
@fit n=4 row=decision/session-end-direct-append sha=f3c7ccab9a70 v=not_master type=4
why: The addition retells a consequence of construction (a send-deadline cut makes no append, and a SessionEnd's empty frame never reaches it) with no choice or reason stated; the code holds it.
