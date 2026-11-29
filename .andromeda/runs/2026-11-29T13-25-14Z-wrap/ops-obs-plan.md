@row_add n=1 row=decision/child-exited-line-untraced area=span-trace-coverage fact=F1 detector=D-obs-instrumentation
name: Child-exited line has no trace of its own
rule: The child-exited line the wrapper appends once after the claude child's own clean exit read on its process handle is log-only product audit data: it opens no span, writes no process-log line and prints nothing.
basis: fct-ypmu4lz2 · fct-ql2deurh · fct-qu5wa36s
because: The chunk adds the wrapper's child-exited events-log line as an untraced write, like the lineage line, and obs-plan holds one untraced-line decision per such line with none yet for this one.
