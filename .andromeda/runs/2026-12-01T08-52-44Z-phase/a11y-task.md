@task_prose part=chunk
viola hook's event path stops notifying hook.event fire-and-forget: it sends hook.event as a channel request bounded by the hook's 750 ms deadline and exits only once the wrapper has answered after appending the event to the events log.
The wrapper's existing reply to hook.event (null, after the append) becomes the acknowledgement the hook waits on; what the wrapper appends and the events line shape do not change.
A new fail-open arm for a hook whose request goes unanswered within its deadline: exit 0, no stdout or stderr byte, one new closed detail word on its hook-decision / delivery line; nothing else of the fail-open floor changes.
A deterministic test witnesses the order of two back-to-back hook events (fails on today's tree by forcing the interleaving, passes once the hook waits), and the existing strict-order case is kept unedited as the witness the product mends.
P3 re-measures the wrapper's answer to a hook.event request, a late append past the deadline under the send flight guard, the spine hook's time headroom under 750 ms, and what else relied on the fire-and-forget; no live start of any agent CLI.
@task_file n=1 path=src/cmd/hook.rs mark=edits
what: the viola hook command, the hook event path's delivery to the wrapper over the channel, its deadline and its fail-open floor — edits: the deliver path, the hook.event send (notification to request), the new fail-open arm for an unanswered request
@task_file n=2 path=tests/hook_events.rs mark=re-reads
what: the hook events test case hook_stop_failure_names_the_cause_of_each_cli_error_word, whose strict order of the events log is the witness of the hook-order race, kept unedited
@task_item n=1 part=needs
The hook's fail-open arm, old and new: a hook past its deadline or with no answer exits 0 and writes no byte to stdout or stderr, so viola puts zero bytes on the terminal (zero viola bytes on the terminal; run diagnostics never reach the terminal); the reason lives only on the hook's log line.
@task_item n=2 part=needs
The new closed detail word for a hook past its deadline: a kebab-case code word in the code word format, closed like the existing instance-unreachable detail words (call-deadline, endpoint-lost, instance-dead and kin), added to the hook-decision / delivery line's detail.
@task_item n=3 part=needs
The viola hook event call's refusals (server not the recorded wrapper, socket directory failure, strict-modes failure) still fail open on the request form exactly as on the notification: socket-directory and strict-modes refusals before any frame or write.
@task_item n=4 part=needs
The hook's 750 ms deadline is a time bound on the driver, never on the human: the hook now waits for the wrapper's reply inside it, and no new wait may fall on the human or add a timeout the human meets (time bounds fall on the driver only; no time limit on the user).
@task_item n=5 part=needs
A reply now crosses back from the wrapper to the hook: the hook reads only the acknowledgement it needs, and any peer reply it surfaces is screened to code words, never raw peer text.
@task_item n=6 part=needs
Human keystrokes are never blocked and the human key still takes the wheel: the hook waiting on the append (including while a send's paste holds the flight guard) must not hold, delay or reorder the human's input to the wrapped TUI.
@task_item n=7 part=needs
The order the hook path guarantees feeds the wrapper's turn and wheel logic (the running-turn mark and the fired-wake relabel of a human wheel take): the critical path where the human takes the wheel reads the events log in the order the hooks ran.
@task_item n=8 part=needs
Any new error variant for an unanswered or late hook request carries a fixed message that interpolates nothing, and no stack trace or bare status stands as its text.
@task_item n=9 part=needs
The order witness is deterministic: it forces the interleaving and is sequenced on records, never on luck, sleeps or retries; a red on the kept strict-order case is recorded, never re-run for green; live readings never gate.
@task_item n=10 part=needs
The new fail-open word and the order witness are asserted inside the existing test suites under nextest, as literal pins of the fixed strings, with no separate a11y driver or suite.
@task_standing n=1
convention: every new test is a nextest case in an existing suite; an a11y failure is a nextest failure and the gate requires coverage and doctest
home: bootstrap-phases-derive-for-route-setup-project
@task_standing n=2
convention: every new test is deterministic: zero flakiness, no retries, a gate breach fails the build
home: 10-slo-invariants-a11y-budgets
@task_standing n=3
convention: the CI test gate allows no skipped or ignored test
home: 1-a11y-scope-summary
@task_standing n=4
convention: every fixed string a new test asserts (the new detail word) is pinned by its literal
home: 8-cognitive-accessibility · cognitive-accessibility
@task_item n=1 part=not_needed
Colour, SGR, bold, dim, amber and NAME truncation rows of the visual design verification areas: the hook prints nothing to any terminal.
@task_item n=2 part=not_needed
Screen reader support and the screen-reader test pattern (Orca targets and setups): the change adds no output a human reads.
@task_item n=3 part=not_needed
viola list board, caption, unwrapped separator and stale row contracts, and the viola --help contracts: no listing or help output changes.
@task_item n=4 part=not_needed
viola revive refusals and --json documents, viola link / unlink, viola plugin install, viola up, switch, wait and verify output contracts: none of those verbs is touched.
@task_item n=5 part=not_needed
MCP server frame tool and MCP wait tool contracts, and the frame verb refusals: the hook's channel call is not an MCP tool or frame verb.
@task_item n=6 part=not_needed
The fleet console's keyboard navigation rows (gutter mark, key labels, editing line, key trap): the console is not touched.
@task_item n=7 part=not_needed
The TUI passthrough's vt100 feed panic, focus, mouse and resize sequence rows and the portable-pty boundary driver: the passthrough's byte handling does not change.
@task_item n=8 part=not_needed
Structured violation JSON rows and the a11y CI artifact rows: the chunk adds no artifact or report shape.
@task_item n=9 part=not_needed
Absences of a web or graphical frontend, a touch surface, a rendered page and internationalization: nothing of the kind is added.
