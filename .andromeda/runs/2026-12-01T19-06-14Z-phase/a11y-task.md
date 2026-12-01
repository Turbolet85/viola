@task_prose part=chunk
First, the carry: a hook's frame write to the wrapper becomes bounded at 500 ms in TOTAL from the write's start, ending written whole or cut and read as the send-deadline detail, whatever the reader's pace; today's bound cuts only a blocked send that moves no byte.
It adds a witness: a slow steady reader that takes a few bytes at a time and never stalls 500 ms, red on today's tree, made deterministic by a bounded reading, never by a sleep-timed race.
Then the entry: the test harness's boot takes an agent choice (--agent), its readiness wait and its status read go by the booted adapter's kind, and a session whose adapter takes no viola verify stamp boots unstamped.
It adds a test-only fake stand-in program put first on a test PATH, so no test reaches a real agent CLI through PATH; no real claude, agy, pi or hermes is started, no live arm runs, no window opens.
@task_file n=1 path=crates/viola-channel/src/client.rs mark=edits
what: the hook-side channel client that writes a hook's frame to the wrapper under the send deadline — edits: the SEND_DEADLINE constant, the socket send-timeout setting
@task_file n=2 path=crates/viola-e2e mark=edits
what: the end-to-end test harness (viola-harness) and its boot, status and cleanup with their JSON — edits: boot, status, cleanup
@task_file n=3 path=scripts/agent-run.sh
what: the thin shim script that starts an agent session through the harness, its contract unchanged
@task_item n=1 part=needs
The viola hook event and dialog calls: the hook's frame write now ends within 500 ms of its start in total, written whole or cut, whatever the reader's pace.
@task_item n=2 part=needs
A cut frame write reads as the send-deadline detail on the hook's failure path; its code word stays the emitted literal and never a new or bare error text.
@task_item n=3 part=needs
Time bounds fall on the driver only: the 500 ms total bound is on the hook process writing to the wrapper, never on the human at the keyboard.
@task_item n=4 part=needs
No time limit on the user: the new total bound adds no wait the human sees and no timeout-extension component.
@task_item n=5 part=needs
The slow steady reader witness is deterministic by a bounded reading, never by luck or a sleep-timed race, and is red on today's tree for the cause named.
@task_item n=6 part=needs
The test harness's boot takes an --agent choice; only the claude adapter exists in code, so a choice naming a kind no code holds is refused or deferred as P3 decides, never guessed.
@task_item n=7 part=needs
The harness's readiness wait and its status document read go by the booted adapter's kind; the status JSON says what it promises for an unstamped session.
@task_item n=8 part=needs
An unstamped session: a booted session whose adapter takes no viola verify stamp; a different reading stands in for the stamp, and the viola verify step lines are not changed by this.
@task_item n=9 part=needs
A fake stand-in program on a test PATH stands in for every agent CLI a test would reach, so no test starts a real claude, agy, pi or hermes.
@task_item n=10 part=needs
The thin shim script that starts a session through the harness keeps its contract unchanged.
@task_item n=11 part=needs
The harness's machine output (boot, status, cleanup JSON) stays one clean document per call, with no SGR and no hint lines mixed into it.
@task_standing n=1
convention: each new test is an ordinary test inside the existing suites, and an a11y or output-discipline failure in it is a plain nextest failure
home: bootstrap-phases-derive-for-route-setup-project
@task_standing n=2
convention: each new test passes with no skips, under the CI test gate
home: 1-a11y-scope-summary
@task_standing n=3
convention: each new test is deterministic, with zero flakiness and no retries
home: 10-slo-invariants-a11y-budgets
@task_standing n=4
convention: each new test runs inside the coverage suite in the GitHub Actions push/PR workflow, with no a11y driver, suite value or artifact of its own
home: 9-ci-integration
@task_item n=1 part=not_needed
TUI passthrough of viola run: human keystrokes, focus, mouse and resize sequences, vendor content, the vt100 feed and the terminal bytes; the chunk touches no terminal the human sees.
@task_item n=2 part=not_needed
Colour, SGR on the board, bold names, amber dialog words, stale-row dim and name truncation; the chunk prints nothing to a colour terminal.
@task_item n=3 part=not_needed
Screen-reader targets and setups (Orca with GNOME Terminal or foot) and the manual keyboard and Orca passes; nothing the chunk builds is read by a human through a screen reader.
@task_item n=4 part=not_needed
The viola list board and caption, viola revive refusals and its --list, viola link and unlink, viola plugin install, viola --help and viola switch output; none of these verbs is changed.
@task_item n=5 part=not_needed
The fleet console's keyboard reach, its editing line and its gutter mark; the chunk adds no console input.
@task_item n=6 part=not_needed
Compositor read, window step, open live wait and switch reap bounds; the chunk opens no window and runs no switch.
@task_item n=7 part=not_needed
The absences of a web or graphical frontend, a touch surface and internationalization; nothing in the chunk reaches them.
