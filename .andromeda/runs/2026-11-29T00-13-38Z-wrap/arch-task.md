@task_prose part=session
The session verified the built fleet console for accessibility and mended three points from the operator's live reading.
The board read model gained one gone reader of instances, and viola up's selection and the console now both read gone instances through it. viola up's own gone classification is retired.
The console now draws gone rows after the wrapped rows, and on a gone row only v acts, starting viola up for that name. A gone instance whose session ended this boot is still not taken by up's rule; that is the operator's fork, owed to a later entry.
On a question, a in the console runs viola pause and then viola focus on its exit 0, and a wheel line replaces the question line.
The console's board read runs on a thread of its own and never blocks keys. A log grown in place is read from the kept offset, and a replaced log is read whole.
Tests now witness keyboard operation, no SGR in the console frame, a still running line, Ctrl-C ending the console, and no viola bytes at a revive's start. The R4b rehearsal verdict gains resumed and a wider gone count.
@task_file n=1 path=crates/viola-state/src/board.rs
what: the board read model, the sync and Claude-free read of the instances behind list, MCP list, the console and up; edited to add the one gone reader and a log pass from a kept offset
@task_file n=2 path=crates/viola-state/src/events.rs
what: the events log reader over events.ndjson; edited to expose its byte position and a torn tail
@task_file n=3 path=src/cmd/up.rs
what: the up verb, which selects the gone instances to re-open, parents first; edited to read the one gone reader in place of its own liveness classification
@task_file n=4 path=src/console/fleet.rs
what: the fleet console's board source; edited to carry gone instances and re-read a grown log from its kept offset
@task_file n=5 path=src/console/mod.rs
what: the terminal fleet console's run loop; edited to move the board read onto its own thread and take the newest finished read at each poll
@task_file n=6 path=src/console/action.rs
what: the console's actions, which run CLI verbs as child processes one at a time; edited to add the pause-then-focus pair
@task_file n=7 path=src/console/view.rs
what: the console view's selection and scroll; edited so gone rows are counted by the selection
@task_file n=8 path=src/human/console.rs
what: the console's human text lines; edited to swap the question line for the wheel line
@task_file n=9 path=src/human/fleet.rs
what: the fleet board's human rendering of rows and cells; edited to draw gone rows
@task_file n=10 path=src/human.rs
what: the root bin's one human writer and its words; edited to add the gone word
@task_file n=11 path=tests/tui_console.rs
what: PTY end-to-end tests of the fleet console against the fake agent; edited with keyboard, Ctrl-C and revive cases
@task_file n=12 path=tests/tui_passthrough.rs
what: PTY tests of the run passthrough boundary, where the terminal belongs to the child; edited with a no-viola-bytes revive case
@task_file n=13 path=tests/support/home.rs
what: root test support for isolated viola homes and wrappers; edited with a wrapper stop that drains the terminal
@task_file n=14 path=scripts/r4-up.sh
what: the operator-fired, test-only R4 rehearsal script for up after a reboot; edited for its verdict grammar (resumed, and a wider gone count from up's dry run)
@task_item n=1 part=touches
decision/board-read-model-shape: the board read model gains a public gone reader (GoneInstance, gone_instances) plus kept-offset log reads; it must still be sync and Claude-free.
@task_item n=2 part=touches
decision/up-selection-rule: up's selection now reads gone instances through the one gone reader. Its rule, a named instance taken only when its heartbeat predates the boot, is unchanged here; changing it is owed to a later entry (F8), so this row is not this wrap's to reword.
@task_item n=3 part=touches
decision/up-parents-first: up's selection code changed; it still re-opens parents first (the rehearsal reads order=parents-first).
@task_item n=4 part=touches
decision/up-writes-no-state and contract/diag-line/state-recovered: up now keeps one snapshot read per instance through the gone reader, with no second state-recovered line for a replayed instance.
@task_item n=5 part=touches
decision/session-liveness-heartbeat-and-start-time, decision/liveness-heartbeat-and-pid and contract/session-liveness/gone: gone classification is now done in one place for both up and the console; up's own copy is retired.
@task_item n=6 part=touches
decision/terminal-fleet-console: the console now draws gone rows (only v acts on them), runs pause then focus for a on a question, and reads the board off its key loop.
@task_item n=7 part=touches
decision/revive-in-place and decision/revive-resumes-in-place: v on a console gone row starts viola up for that name. An instance ended this boot is still not revived.
@task_item n=8 part=touches
decision/human-controls-cli-only, decision/pause-link-unlink-cli-only and decision/focus-has-no-driver-form: the console's answer to a question runs the pause and focus CLI verbs as child processes; no driver form is added.
@task_item n=9 part=touches
decision/human-always-wins-wheel and decision/human-wheel-renders-dialogs: a question answered from the console takes the wheel by pause and hands the human the window by focus; the wheel line names the session.
@task_item n=10 part=touches
decision/list-is-caller-side-read, decision/list-reads-state-directly and contract/board/status: the board model under list changed, but the list document, list --json and the MCP list item are byte-unchanged.
@task_item n=11 part=touches
decision/events-log-never-rotated, decision/events-log-never-truncated and contract/events-ndjson/byte-offsets: the console reads a log grown in place from its kept byte offset, and reads a replaced log (new inode) whole.
@task_item n=12 part=touches
decision/append-heals-torn-line, decision/torn-last-line-healed and decision/reader-counts-skipped-lines: the events reader now reports a torn tail and its position to the kept-offset pass.
@task_item n=13 part=touches
decision/hybrid-concurrency, decision/sync-core-tokio-only-in-mcp and decision/tokio-containment: the console's board read runs on a std thread over a rendezvous channel, with no Tokio.
@task_item n=14 part=touches
decision/channel-blocks-never-polls, decision/wait-blocks-nothing-polls and absence/polling-endpoints: the console takes the newest finished board read at each poll of its own loop. This is a disk read, not a channel or an endpoint.
@task_item n=15 part=touches
decision/single-human-writer and decision/option-text-never-in-human-line: the human writer gains the gone word and the wheel line; the wheel line holds no question or option text.
@task_item n=16 part=touches
decision/run-terminal-child-only and decision/no-document-after-child-held-terminal: a new test witnesses that a revive's start adds no viola bytes to the child's terminal.
@task_item n=17 part=touches
decision/colour-env-decides-only-sgr and decision/clap-without-color-feature: a new test witnesses that the console frame holds no SGR, including with a gone row, a stale row and a pending permission.
@task_item n=18 part=touches
decision/test-isolated-viola-home and decision/root-waits-share-one-bound: test support gains a wrapper stop that drains the terminal, and the new key steps are bounded by the shared gate with no sleep.
@task_item n=19 part=touches
decision/modular-monolith-no-daemon and the project-intent overview: the console's board thread lives only inside the console process; no daemon is added. The overview's line that the console is planned, not built, may read stale beside a built console.
@task_fact n=1 slug=project-directory-structure
fact: viola up's selection and the fleet console read gone instances through one gone reader of the board read model, and neither keeps a gone classification of its own (provisional on the delegate's technical word).
@task_item n=1 part=untouched
The wrapper channel protocol, its frames, methods, fault codes and refusal sets: no IPC method, endpoint, socket or frame changed.
@task_item n=2 part=untouched
The MCP server, its tools, its list results and its stdio limits: the MCP list item is byte-unchanged and no tool moved.
@task_item n=3 part=untouched
Hooks, hook tiers, the hook-to-kind map and dialog holds: no hook or dialog path changed.
@task_item n=4 part=untouched
Event kinds, event data, the instance snapshot fields, config.json keys and environment variables: none added, removed or reshaped.
@task_item n=5 part=untouched
Send, wait, readiness gates, the paste bound and the capability ledger with verify and its stamps: no send or verify path changed.
@task_item n=6 part=untouched
The stack, dependencies, cargo-deny policy, MSRV, toolchain pin, CI workflows, coverage floors and release build: no dependency, gate threshold or workflow moved.
@task_item n=7 part=untouched
Names: no binary, crate, command, MCP tool, environment variable or socket name was taken or freed.
@task_item n=8 part=untouched
Crate dependency direction and the Hyprland compositor seam: no crate was added and no dependency edge moved.
@task_item n=9 part=untouched
Exit codes and --json error documents of up, revive, list and the frame verbs: none changed.
