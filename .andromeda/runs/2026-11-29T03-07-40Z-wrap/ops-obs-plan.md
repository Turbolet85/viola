@row_add n=1 row=contract/console-key-word/unbound area=6-log-coverage fact=F1 detector=D-obs-instrumentation
boundary: console-key words
item: unbound
promise: Written for every key the console reads and does not act on, among them every key but q in the list and Ctrl-C while the frame is below the console frame floor.
basis: fct-zj54an7r
because: Below the frame floor the console now drops every key but q in the list and Ctrl-C and logs each as the console-key word unbound, and the console-key row cannot take that clause within its bound.
