@row_set n=1 row=decision/hook-frame-send-bound cell=rule seen=1 detector=none
value: A hook's frame write to its wrapper is bounded as a whole: it ends 500 ms after it starts or, on the event path, at the spine deadline from the hook's start, whichever comes first; a write that starts past that cap makes one attempt that does not wait; a cut write fails open with send-deadline.
basis: fct-sj4ex7bl
because: The bound moved from a send timeout per blocked send to a bound on the whole write, capped at the spine deadline for every event tier and past the cap one attempt that does not wait, so the row's per-send clause is false; the cap and the one attempt are the overseer's technical answers, inputs#I2 of this chunk.
