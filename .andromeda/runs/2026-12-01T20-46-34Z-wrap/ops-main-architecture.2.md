@row_set n=1 row=decision/hook-frame-send-bound cell=why seen=2 detector=none
value: A send timeout cuts only one blocked send and Linux re-arms it per buffer allocation, so the write keeps a deadline of its own and hands the socket at most 16 KiB per waiting attempt.
basis: fct-cjkigofe
because: The plan's one-write attempt was measured not to bound the write to a steady reader, and the built mechanism, a deadline of its own and allocation-sized attempts, is the reason the row's bound holds.
