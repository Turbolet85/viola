@task_prose part=session
The session verified the fleet console against keyboard, focus-visible, colour and no-trap clauses with new unit and PTY tests, each with a remove-the-guard control that holds.
It mended three points of the operator's live reading: D1 makes a on a question run viola pause and then viola focus on its exit 0, and a wheel line replaces the question line; D2 draws gone instances as rows the console alone shows, where only v acts; D3 reads the board on a thread of its own, and a log grown in place is read from its kept offset.
viola up's selection and the console now read one gone reader of the board read model, which replaces up's own gone classification.
The R4b live rig's verdict line gains resumed=r/n; green needs gone=0 and r equal to n; gone now also counts every gone instance up's rule takes, under any of its four dry-run words.
No capability is claimed, no count of a master moved, and list, list --json and the MCP list item are unchanged.
@task_file n=1 path=crates/viola-state/src/board.rs
what: the board read model and the strict board scan; it gains the one gone reader of instances with no live row, and a log pass that reads a grown log from a kept offset
@task_file n=2 path=crates/viola-state/src/events.rs
what: the defensive event log reader of complete lines; it now exposes its read position and whether a torn tail was met
@task_file n=3 path=src/cmd/up.rs
what: the viola up verb and its selection rule over gone instances, now read through the board's one gone reader
@task_file n=4 path=src/console/fleet.rs
what: the console's fleet source; it keeps each instance's read and offset and returns the board together with the gone instances
@task_file n=5 path=src/console/mod.rs
what: the console loop, with the board read on its own thread taken at each poll, plus the console unit cases, gated readers and the SGR counter
@task_file n=6 path=src/console/action.rs
what: the console's action runner; one action at a time as a child CLI verb, and now the pause-then-focus pair
@task_file n=7 path=src/console/view.rs
what: the console view, with selection and scroll over the rows, now counting gone rows, plus the gutter-mark unit case
@task_file n=8 path=src/human/console.rs
what: the console's human-mode lines; the wheel line replaces the question line
@task_file n=9 path=src/human/fleet.rs
what: the console's fleet body lines; gone rows follow the wrapped rows, placed before the unwrapped separator, with cells gone, n/a, CLI and LAST
@task_file n=10 path=src/human.rs
what: the human-mode output module root, which now exports the gone word
@task_file n=11 path=tests/tui_console.rs
what: the console's PTY end-to-end binary; it adds cases for Ctrl-C at a prompt and with a result shown, for revive of an ended instance, and for a key past the floor
@task_file n=12 path=tests/tui_passthrough.rs
what: the passthrough PTY end-to-end binary; it adds a case proving that a revive start adds no viola bytes to the child's terminal
@task_file n=13 path=tests/support/home.rs
what: the shared end-to-end test helpers for the test home and the wrapper drop guard; it adds a stop that drains the terminal
@task_file n=14 path=scripts/r4-up.sh
what: the operator-fired R4 live rig for the real fleet re-open; its R4b verdict grammar gains resumed and widens gone
@task_item n=1 part=touches
decision/window-reopen-proven-live: the R4 gated live reading's R4b verdict now also needs resumed=r/n with r equal to n, and its gone count also takes up's gone instances under the dry-run words would-open, no-session, cwd-missing and session-live.
@task_item n=2 part=touches
decision/console-actions-proven-live: v2-15's question clause is superseded by D1. The pause, focus and wheel-line path is witnessed only by a unit case and is left to his live re-reading of D1 and D2, and of D3 on a release build.
@task_item n=3 part=touches
decision/window-raise-proven-live: over the fakes, viola focus exits 1 window-not-found for a wrapper booted outside a stand-in terminal, so the PTY case asserts that focus matches a shell focus, not that it exits 0.
@task_item n=4 part=touches
decision/product-state-never-hand-written and decision/state-files-never-hand-written: the revive-an-ended-instance case back-dates the heartbeat to before the boot. This is an exception that stays until a named up takes any gone instance.
@task_item n=5 part=touches
decision/start-collision-by-heartbeat and decision/heartbeat-staleness-pure-classifier: up takes a named gone instance only when its heartbeat predates the boot, so a session ended this boot reads not-taken. The test is built around this rule.
@task_item n=6 part=touches
decision/board-on-the-read-rule and decision/list-board-refusal-opens-no-log: the board read model gains the one gone reader, which both up and the console read.
@task_item n=7 part=touches
decision/snapshot-read-through-replay and decision/collision-check-over-replay-reads-beat: the gone reader carries parent and cwd, so up keeps one snapshot read per instance and writes no second state-recovered line.
@task_item n=8 part=touches
decision/complete-lines-reader, decision/start-lines-read-from-start-offset and decision/defensive-log-reader: a log grown in place is read from the kept offset, and a replaced log is read whole. The reader exposes its position and its torn tail.
@task_item n=9 part=touches
decision/torn-tail-healed-by-append and decision/tolerant-event-reader: the log pass marks a torn tail and re-reads the inode.
@task_item n=10 part=touches
contract/instance-liveness/gone: gone instances are now drawn as console rows that only v acts on, and R4b's gone count widens past the board's not-live items.
@task_item n=11 part=touches
contract/list-human/columns and contract/list-human/unwrapped-separator: the console's gone rows sit after the wrapped rows and before the unwrapped separator, while the list board itself is unchanged.
@task_item n=12 part=touches
contract/revive-refusal-code/cwd-missing, no-session and session-live, and contract/revive-exit-1: up's dry run names a taken gone instance by these refusal words, not by would-open.
@task_item n=13 part=touches
decision/tty-asserted-only-on-verb-sgr and decision/tty-styling-asserted-on-sgr: a console unit case counts the SGR sequences of a console frame and asserts zero, over a gone row, a stale row and a pending permission.
@task_item n=14 part=touches
decision/no-sgr-without-tty and decision/stale-row-dim: the console frame is asserted to hold no SGR even with a stale row in it.
@task_item n=15 part=touches
decision/tui-passthrough-never-parses-screen and decision/no-child-screen-assertions: a new passthrough case asserts that a revive start adds no viola bytes, and reads the drained terminal.
@task_item n=16 part=touches
decision/shared-e2e-helpers, decision/one-shared-test-helper and decision/wrapper-drop-guard: the shared wrapper guard gains a stop that drains the terminal and returns its bytes.
@task_item n=17 part=touches
decision/no-test-retries-or-sleeps and decision/no-sleep-synchronization: console cases are gated on the board read's call count, and the PTY key reader waits for each mode's screen within GATE, with no sleep.
@task_item n=18 part=touches
decision/bounded-remove-the-guard-witness: the controls gutter, sgr, still, confirm-int, revive-byte, offset, held, gone-v and pair each hold.
@task_item n=19 part=touches
decision/pause-forces-human-wheel, decision/human-takes-wheel-on-edit and decision/wheel-returns-only-via-cli-release: a on a question runs pause and then focus, one wheel record is held by human, and the wheel line says r returns it.
@task_item n=20 part=touches
decision/human-layouts-pinned-by-literal and decision/human-output-pinned-by-literals: the gone row's cells and the wheel line are pinned by literals, and the question line and its pins are retired.
@task_item n=21 part=touches
decision/refusal-rehearsal-reads-own-effects and decision/standing-live-rig: the R4b rehearsal's two hand controls go red at resumed=2/3 and gone=1, and print no id.
@task_item n=22 part=touches
decision/console-restore-read-on-own-terminal and decision/key-after-resize-waits-for-size: new PTY cases cover Ctrl-C ending a prompt left open below the floor and ending with a result shown.
@task_item n=23 part=touches
decision/test-clocks-behind-clock-seam and decision/injected-clock: a re-shaped console unit case fixes the clock and moves LAST by the last activity.
@task_fact n=1 slug=test-strategy
fact: A PTY key reader gives each key only once the previous mode's screen stands, bounded by GATE, because a lone ESC read together with the next key decodes as one Alt sequence.
@task_fact n=2 slug=test-strategy
fact: Console unit cases synchronise on the board read's call count, never on time, because the board is read on its own thread.
@task_fact n=3 slug=e2e-test-strategy
fact: Over the fakes, the console's answer on a question is witnessed end to end only through pause. Focus exiting 0 and the wheel line after it are held by a unit case and by the live reading v2-15.
@task_item n=1 part=untouched
CI integration (workflows, artifacts, the secret scan, supply-chain and toolchain pins): no job, step or status shape changed.
@task_item n=2 part=untouched
The MCP surface, list --json and the channel mirror: their documents and the MCP list item are unchanged.
@task_item n=3 part=untouched
The wrapper channel, JSON-RPC errors, link methods and instance-unreachable causes: no IPC method, endpoint or socket was added.
@task_item n=4 part=untouched
The hook decision bodies, dialog events and send confirmation: no hook, dialog or send behaviour moved.
@task_item n=5 part=untouched
Coverage floors, mutation gates and performance budgets: no threshold or count moved.
@task_item n=6 part=untouched
The fake agent's command line, receipts and fixture recording, and the scrub rules: none changed.
@task_item n=7 part=untouched
The harness contract (boot, cleanup, status, session record, pre-push and gate codes): untouched.
@task_item n=8 part=untouched
The log format and its corr contracts: no event kind, log field or log line was added.
