@task_prose part=chunk
After a host reboot, one unnamed `viola up` re-opens every instance live at the graceful shutdown, parents first, and still leaves out one its human ended on purpose in the session.
It adds a new wrapper-written event kind: the wrapper records that its child exited cleanly by itself while the wrapper lived. An end with no such record, including today's bare `session-end`, is taken by the unnamed `up`.
The one gone reader in the board learns the new reading. The orphan replay reader of a session end is retired onto it, and the PTY seam's exit learns to tell a signal death from a clean exit.
The fake agent gains an option to fire its recorded SessionEnd on SIGTERM. The R4b rehearsal ends its fleet the way a shutdown does, and its fail side (the old rule over the new ending reads red) is measured first.
It claims no capability, changes no hook path, and gives `viola run` no signal handler.
@task_file n=1 path=src/cmd/up.rs mark=edits
what: the `up` verb, the unnamed and named selection of gone instances in lineage order, parents first — edits: `pick` (its unnamed arm)
@task_file n=2 path=crates/viola-state/src/board.rs mark=edits
what: the board read model, the one gone reader that `up` and the console read — edits: `log_pass`, `GoneInstance.ended`, `gone_instances`
@task_file n=3 path=crates/viola-core/src/lib.rs mark=edits
what: the normalised event kinds of viola-core — edits: `EventKind` (a new wrapper-written kind), its data keys, its pinned kind lists
@task_file n=4 path=src/cmd/run.rs mark=edits
what: the wrapper (`viola run`), its PTY pump and the wrapper's own event appends — edits: the new record's write at the pump's end, after the child's own clean exit
@task_file n=5 path=crates/viola-pty/src/lib.rs mark=edits
what: viola's PTY seam over portable-pty, the child's exit status on its process handle — edits: the exit read (`try_wait` → exit code) so it tells a signal death from a clean exit
@task_file n=6 path=crates/viola-state/src/replay.rs mark=edits
what: the snapshot replay over the event log — edits: `ended_after_last_start` (retired onto the one gone reader)
@task_file n=7 path=tests/contract_bounded_readers.rs mark=edits
what: the bounded-readers census check — edits: its census witness of the retired replay reader
@task_file n=8 path=src/bin/viola-fake-agent.rs mark=edits
what: the fake agent test binary, the stand-in for claude — edits: a new option under which its recorded SessionEnd fires on SIGTERM
@task_file n=9 path=scripts/r4-up.sh mark=edits
what: the R4b up rehearsal script (`after --rehearse`), which ends a fake fleet as a reboot would and runs `up` over it — edits: `end_wrapper`, `end_pid`
@task_file n=10 path=tests/cli_up.rs mark=edits
what: the end-to-end tests of the `up` verb over fake agents — edits: `up_unnamed_leaves_out_ended_or_this_boot_and_named_takes_them`
@task_item n=1 part=needs
The up selection rule changes for unnamed gone instances. One is taken when its heartbeat is from before the boot and the log holds no wrapper record of a clean exit by the child itself after the newest session-start. A `session-end` alone no longer leaves an instance out. The named form stays as it is.
@task_item n=2 part=needs
When the log cannot tell, as with today's logs (a `session-end` and no record), `up` takes the instance. The rule adds no new outcome word, `up` keeps its exit codes, and the console and `up` keep reading gone instances through the one reader.
@task_item n=3 part=needs
up re-opens the taken instances parents before children, in the existing lineage order, and `up` writes no state of its own.
@task_item n=4 part=needs
A new normalised event kind is added in viola-core only: it is agent-neutral and wrapper-written, with closed data and one cause. It joins the normalised event kinds, the per-kind event data and the wrapper event appends boundaries.
@task_item n=5 part=needs
The wrapper writes the record only when its child ended while the wrapper lived and the wrapper was not ending it itself (no kill, no switch, no respawn), and only on a clean exit. A child dead by a signal, or one exiting non-zero, gets no record.
@task_item n=6 part=needs
The new line is an events.ndjson append: one write per line, the next append heals a torn line, and wrapper-appended events stay log-only. It is written beside the wrapper's existing child exit record, which stays as it is.
@task_item n=7 part=needs
The PTY seam reports the child's exit on its process handle so a signal death is no longer folded into code 1. The seam stays a hand-written error type that depends on no viola crate and knows no agent.
@task_item n=8 part=needs
The new gone reading lands in the board's one log pass and nowhere else (one gone reader). The board read model stays sync and Claude-free, and the board's reader stays bounded and counts what it skips.
@task_item n=9 part=needs
The replay reader of an end after the last start, which no product code calls, is retired onto the one gone reader. The bounded-readers census and its witness follow the retirement.
@task_item n=10 part=needs
The hook's SessionEnd path and the Claude adapter's parse stay unchanged: the CLI's reason stays dropped at the parse and no hook-payload field crosses into events.ndjson. The `session-end` event's data stays empty, and no boundary widens.
@task_item n=11 part=needs
`viola run` gains no signal handler. The new record is the only thing the wrapper adds at its pump's end.
@task_item n=12 part=needs
The other readers of the `session-end` kind keep reading it as they do: wait's wake kinds, the wrapper's turn state and the switch's late-end screen. Whether the new kind is a wait wake kind follows the channel wait wake-kinds contract.
@task_item n=13 part=needs
Logs written before this change, and older binaries reading the new kind, follow mixed-version tolerance and versioned-tolerant own formats. An unknown kind is skipped and counted, never fatal.
@task_item n=14 part=needs
The fake agent's new option is a test seam, not product configuration. viola never reads it, and the fake agent stays out of release builds. Under it the stand-in fires its recorded SessionEnd on SIGTERM, and its interactive exit still fires none.
@task_item n=15 part=needs
The R4b rehearsal ends its fleet in the measured shutdown order. The wrapper goes first and writes no line. Then the stand-in's recorded SessionEnd lands by the hook's direct append, because the channel is unreachable. The beats are set before the boot.
@task_item n=16 part=needs
The rehearsal's fail side is measured before its pass: the old rule over the new ending must read red (`live=0`). The new rule must read green.
@task_item n=17 part=needs
The `up` end-to-end test is re-pinned. A killed wrapper plus a directly appended `session-end` (the shutdown shape) is now taken. A clean child exit with the record standing (the `/exit` shape) is left out, and the named form still takes both.
@task_item n=18 part=needs
Every test start runs under a test-owned viola home and the test-scoped PATH, against fake agents only. There is no real claude, no live start, nothing read from the operator's real home trees, and no live arm of any rehearsal script.
@task_item n=19 part=needs
The heartbeat-before-boot part of the selection stays read through session liveness, heartbeat first, against the boot time read from the OS.
@task_standing n=1
convention: each new test runs in its own isolated viola home, against the fake agent, never a live claude
home: established-decisions
@task_standing n=2
convention: each new event kind or data key is an enum string value in kebab-case with snake_case field names, absent optional fields omitted on write, missing and null read the same
home: conventions
@task_standing n=3
convention: each new fake-agent option follows the fake-agent test seam naming and is never read by the product
home: conventions · occupied-resources
@task_standing n=4
convention: each new process-log or diagnostics line holds codes only, emitted through the one event emitter, with no content and no print macros
home: occupied-resources · cross-cutting-patterns
@task_standing n=5
convention: each new reader of the event log is bounded and counts the lines it skips
home: cross-cutting-patterns
@task_standing n=6
convention: each new test keeps the coverage floors and zero panic lines in end-to-end runs, and test homes are cleaned by their owner
home: ci-cd-approach · project-directory-structure
@task_item n=1 part=not_needed
MCP server tools, their results and the MCP stdin rules: the chunk adds or changes no MCP tool.
@task_item n=2 part=not_needed
The send path (bracketed paste, readiness gate, confirmation windows, send refusal details and line-ending normalisation): the chunk sends nothing and changes no send.
@task_item n=3 part=not_needed
Dialog handling (dialog hold, pending dialog, permission, question and plan answers, hook decision tiers): untouched.
@task_item n=4 part=not_needed
Wheel, link, pause and release semantics and their channel methods: the chunk changes none.
@task_item n=5 part=not_needed
verify, ledger stamps, recorded fixtures, the trust writer and real-CLI probes: the chunk runs no verify, records no fixture and claims no capability.
@task_item n=6 part=not_needed
Revive's resume chain, its refusals and its JSON error codes: revive reads only the session-start chain and is not changed.
@task_item n=7 part=not_needed
Hyprland compositor seam errors and window placement: the chunk opens, moves or closes no window and changes no window handling.
@task_item n=8 part=not_needed
Release tooling, dist and crates.io publishing, licence rows and deployment-model rows: nothing is released or deployed.
@task_item n=9 part=not_needed
config.json keys and configuration precedence: the chunk adds no configuration key.
@task_item n=10 part=not_needed
Absences of a daemon, database, broker, graphical frontend, mobile view, usage-budget gate and model API calls: the chunk adds none of these.
