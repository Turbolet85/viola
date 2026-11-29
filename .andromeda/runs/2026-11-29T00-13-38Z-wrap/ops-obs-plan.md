@row_add n=1 row=decision/board-read-uninstrumented area=span-trace-coverage fact=F1 detector=D-obs-instrumentation
name: Board read and gone reader uninstrumented
rule: The console's board read, run on a thread of its own, and the board read model's one gone reader, through which viola up and the console read gone instances, write no log line of their own; the console's gone rows show only in console-frame's shown and hidden counts.
state: provisional
basis: fct-r2xcb7qq
because: The chunk adds the console's board read thread and the one gone reader with no new line, and no obs-plan row says these reads stand uninstrumented, so a planner could add a line to a hot read path the plan leaves silent.
