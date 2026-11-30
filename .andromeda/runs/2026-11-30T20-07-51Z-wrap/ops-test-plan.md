@row_set n=1 row=contract/strict-modes-refusal/21 cell=promise seen=2 detector=D-tests-count-literals
value: Every other CLI verb exits 21 on a strict-modes refusal, the seven frame verbs printing the instance pair; viola console exits 1.
basis: fct-xdqflqo2
because: The report's sweep reads the strict-modes frame-verb set as seven (send, wait, last, answer, pause, release and switch), so the row's «six» is a stale count.
@row_set n=2 row=decision/frame-verbs-refuse-widened-instance cell=rule seen=1 detector=D-tests-count-literals
value: The seven CLI frame verbs refuse a widened instance with exit 21, writing no frame and no line.
basis: fct-xadtfpdb
because: The report states the strict-modes set refused by the instance check holds seven frame verbs with switch among them, so the row's «six» no longer counts that set.
@row_set n=3 row=decision/instance-check-before-role-file cell=rule seen=1 detector=none
value: viola link, unlink, send, wait, last, answer, pause, release, switch and focus run the instance check on the driven instance before any role file or log opens or any frame is sent, leaving the mode as found.
basis: fct-xdqflqo2
because: The report's sweep finds switch and focus also run the instance check, so the row's list of verbs is incomplete.
@row_set n=4 row=contract/fake-agent-cli/argv-only-options cell=promise seen=3 fact=F2 detector=none
value: The fake agent's modes and options are taken from argv and from a fake-args file beside its exe, one argument per line within MAX_FRAME, put ahead of argv so argv's own value wins, never from the environment; standing as hyprctl or as foot, its mode is read from a file beside its exe.
basis: fct-y6nkza4y
because: The fake foot stand-in now reads a mode from a foot-mode file beside its exe, so the promise that names only hyprctl's mode file is incomplete.
@row_add n=1 row=contract/fake-foot/foot-mode-end area=test-data-fixtures fact=F2 detector=none
boundary: the fake foot stand-in
item: foot-mode end
promise: Standing as foot with a foot-mode file beside its exe holding end, the fake agent writes its receipts (argv file, spawn record, foot-pid), exits 0 and starts no child; the mode comes from that file alone, no env and no option.
basis: fct-y6nkza4y
because: The chunk gives the fake foot stand-in a new end mode read from its own file, a fixture contract the tests rely on that no row states.
@row_add n=2 row=contract/viola-switch/turn-running area=unit-test-strategy fact=F1 detector=none
boundary: viola switch
item: turn-running refusal
promise: A switch reads busy, exit 13 turn-running, only while a send stands or a switch stands from its request to the new child's session-start; a second switch after a started switch with no late session-end is not refused, one before the new child's start still is.
basis: fct-y6nkza4y
because: The switch's busy read narrows to the window from a switch's request to the new child's session-start, and no row of test-plan states when a switch is refused busy.
@row_add n=3 row=contract/console-answer-key/while-an-action-runs area=e2e-test-strategy fact=F4 detector=none
boundary: the fleet console's answer key
item: while an action runs
promise: The answer key pressed while an action runs reads busy and starts nothing.
basis: fct-ifa2gdtl
because: The chunk pins the console answer key's busy refusal during a running action, a console contract no row states; the plan approve on PreToolUse is already held by contract/hook-decision/plan-approve.
@row_add n=4 row=contract/up-exit-1/not-live area=e2e-test-strategy fact=F5 detector=none
boundary: up exit 1 causes
item: not-live
promise: viola up of an instance whose terminal ends first exits 1 gone not-live with its hint, under --json a refusal document with no hint, and writes one process-exit line with detail not-live.
basis: fct-ifa2gdtl
because: The chunk pins up's not-live refusal at its three surfaces, a cause no row of test-plan states.
@row_add n=5 row=contract/up-exit-1/boot-time-unread area=e2e-test-strategy fact=F5 detector=none
boundary: up exit 1 causes
item: boot-time-unread
promise: With no boot-time reading, viola up exits 1 boot-time-unread, writes one process-exit line with detail boot-time-unread and spawns no terminal.
basis: fct-pozfomj4
because: The chunk pins up's boot-time-unread refusal and that it spawns no terminal, a cause no row of test-plan states.
@row_none n=1 fact=F3 type=4
what: how the parked-wait unit cases are built inside one scope helper in the wait module; the code holds it, and no rule for future work is stated beyond the module's own cases.
