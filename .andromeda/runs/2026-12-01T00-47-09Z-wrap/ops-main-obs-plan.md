@row_add n=1 row=decision/viola-agent-emits-no-telemetry area=1-obs-scope-summary detector=D-obs-instrumentation
name: viola-agent emits no telemetry
rule: The viola-agent crate, the sync and Tokio-free agent adapter contract, emits no log line and no span and has no log target of its own.
why: A pure contract crate with no external input.
state: provisional
basis: fct-u2fxk2od, fct-yx6725bt
because: The chunk adds the viola-agent crate with instrumentation n/a and the log targets unchanged; the crate's place rests on the delegate's word alone (OF-3), so it lands provisional.
