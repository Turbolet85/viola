@row_set n=1 row=decision/launch-line-untraced cell=rule seen=4 fact=F1 detector=D-obs-instrumentation
value: The launch line written at every run, revive and adopt start and at every switch is log-only product audit data: it wakes no wait and opens no span, writes no process-log line and no terminal byte of its own; the agent kind it carries reaches no process-log line, span or detail code.
basis: fct-rr3catam, fct-xncztw4k
because: The launch line now carries the recorded agent kind on every start and switch, and the kind rides that untraced line and the snapshot only, never a process-log line, span or detail code, so the row that keeps the launch line untraced must say so of the kind.
@row_set n=2 row=decision/hook-lines-required cell=rule seen=1 detector=none
value: Every hook process in a trusted wrapped session writes its hook-invoked and hook-decision lines, bar a PreToolUse for a tool outside the dialog matcher; a hook outside such a session, on a --capture probe or given an agent word outside the closed set writes neither.
basis: fct-ysitfoto
because: viola hook given an agent word outside the closed set is unparsed and writes no role-file line even inside a trusted wrapped session, so the row's claim that every such hook writes both lines no longer holds without that exception.
@row_add n=1 row=decision/hook-unparsed-agent-word-silent area=span-trace-coverage fact=F2 detector=none
name: Hook silent on an agent word outside the set
rule: viola hook given an agent word outside the closed set is unparsed and silent: it exits 0 with empty stdout and stderr, and writes no role-file line and no events line.
basis: fct-ysitfoto, fct-k2fttlie
because: The hidden hook verb gains an --agent flag whose parse error ends as an unparsed outcome with no telemetry at all, a fail-open contract no standing row states.
@row_add n=2 row=decision/agent-word-refusal-writes-no-line area=3-observability-harness-contract fact=F3 detector=none
name: Agent word refusal on run and open writes no line
rule: viola run and viola open given an agent word outside the closed set exit 2 with the argument parser's usage text before any home read, log open, pin, spawn or frame, and write no process-log line.
basis: fct-ysitfoto, fct-kosi67ju, fct-rr3catam
because: run and open gain an --agent flag refused by the argument parser before any log opens, so this refusal leaves its cause on stderr and the exit code alone, which no standing row of the harness contract states.
