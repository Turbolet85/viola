@task_prose part=session
The console below its 80x24 frame floor now acts only on q in the list and on Ctrl-C from every mode; every other key writes the console-key word unbound and leaves the mode, an open prompt (confirm, answer, editing line) with its text, the selection and the shown result as they were; the console reads the terminal size each poll ahead of the key read.
A named viola up now takes any gone instance whatever its heartbeat and its log's end read; the unnamed rule (gone with a beat before this boot and not ended) is unchanged; live stays already-live, stale stays stale-heartbeat, and a name the scan did not hold still reads not-taken.
The internal not-taken pick variant was removed as dead code; the not-taken outcome word stands.
The PTY scroll case was rewritten as the below-the-floor selection-keys case, so no PTY case now drives a scroll; the scroll window is witnessed by unit cases alone.
New cases: unit tables for the below-the-floor state (list, confirm, answer, editing line, interrupt from every mode, run loop), a unit and an integration case for the named up, and a PTY case for a prompt kept below the floor drawn again once it fits; the R4 rehearsal and the live arm's grant refusal re-read green; no closed word, event, field, exit or count moved.
@task_file n=1 path=src/cmd/up.rs
what: edited — the viola up verb, its selection rule over gone instances (named and unnamed) and its plan unit cases
@task_file n=2 path=src/console/mod.rs
what: edited — the fleet console, its key dispatch by mode, its run loop reading the terminal size against the frame floor, and its unit cases
@task_file n=3 path=tests/cli_up.rs
what: edited — the viola up CLI integration suite run as a subprocess over the fake agent
@task_file n=4 path=tests/tui_console.rs
what: edited — the console PTY end-to-end suite driven through an outer PTY
@task_item n=1 part=touches
decision/window-reopen-proven-live: the real fleet re-open proven by the gated live reading R4; R4b's live arm counts gone instances by one viola up dry run with JSON in its after read, the grant refusal first — the plan's expected amendment for this row, re-witnessed by the R4 rehearsal green and the live arm refusing without its grant.
@task_item n=2 part=touches
decision/console-actions-proven-live: the console's actions changed below the frame floor (keys dropped as unbound, a prompt kept), a console behaviour the fakes now witness and only the live reading would prove on a real terminal.
@task_item n=3 part=touches
decision/key-after-resize-waits-for-size: the new PTY case resizes below the floor and back and gives keys across the resize; the console now reads the size each poll before the key read.
@task_item n=4 part=touches
decision/pty-key-after-screen-stands: the new PTY cases wait for a frame below the floor and a frame that fits again before the next key.
@task_item n=5 part=touches
decision/rstest-case-tables: the interrupt-from-every-mode unit table is an rstest case table whose case attributes name the console Mode by its full crate path, since rstest's case module moves super and the test module holds a Mode of its own.
@task_item n=6 part=touches
decision/e2e-for-critical-paths and decision/every-surface-asserted: the console scroll window lost its PTY witness (the scroll case rewritten as the below-the-floor selection-keys case) and is held at the unit layer alone; the below-the-floor dispatch and the named up gained unit, integration and e2e witnesses.
@task_item n=7 part=touches
decision/test-function-naming: the new and renamed cases (console_state_below_the_floor_*, console_run_below_the_floor_drops_a_key_and_quits_on_q, console_below_the_floor_drops_the_selection_keys, console_prompt_kept_below_the_floor_is_drawn_again_once_it_fits, up_plan_takes_a_named_gone_instance_whatever_its_heartbeat, up_unnamed_leaves_out_ended_or_this_boot_and_named_takes_them) follow the naming rule.
@task_item n=8 part=touches
decision/cli-tests-as-subprocess and decision/cli-outputs-pinned-by-literal: the up integration case pins three live placed lines in name order with exit 0 for a named up, and an unscanned name reads not-taken with exit 1 in the machine contract suite.
@task_item n=9 part=touches
decision/heartbeat-staleness-pure-classifier and contract/instance-liveness/gone, /live, /stale: the up selection reads liveness; a named gone instance is now taken whatever its beat, while live and stale keep their skips.
@task_item n=10 part=touches
decision/start-collision-by-heartbeat and contract/start-exit-1/stale-heartbeat, contract/run-refusal/stale-heartbeat, contract/revive-refusal-code/already-live: the up skip words already-live and stale-heartbeat are unchanged; a picker should confirm no row reads a named up refusing a gone instance by its heartbeat.
@task_item n=11 part=touches
decision/no-test-retries-or-sleeps and decision/waits-key-on-events: the new PTY cases wait on drawn frames and logged console-key lines, never a sleep.
@task_item n=12 part=touches
decision/real-claude-local-only and decision/no-real-cli-in-ci: no live arm of any R script fired, no real claude started and no window opened; every new witness runs over the fake agent and the stand-in terminal.
@task_item n=13 part=touches
decision/human-never-blocked and decision/human-takes-wheel-on-edit: below the floor the editing line keeps its text and only Interrupt ends the editing read; Ctrl-C ends the console from every mode, so no key trap.
@task_item n=14 part=touches
contract/viola-help/verb-table: the up verb's per-verb help text for its names argument changed to say the named rule; the grouped viola --help table is untouched.
@task_item n=15 part=touches
decision/stand-in-terminal-tree-teardown and decision/console-restore-read-on-own-terminal: the console PTY suite gained cases run through the stand-in terminal and the outer PTY, their teardown and restore read as before.
@task_item n=1 part=untouched
The hook, the wrapper channel, the MCP server and its tools, send, answer, wait, last, release and link: no IPC method, endpoint, event, socket, port or env var was added or changed.
@task_item n=2 part=untouched
The harness contract (boot, run, status, cleanup, logs, gate, pre-push, secret scan, schema check) and its exit codes, reasons and documents: no harness or gate surface moved.
@task_item n=3 part=untouched
CI, the supply-chain gates, the pinned toolchain and tool versions, coverage floors, perf budgets and the mutation gate: no dependency, crate, dev-tool version, threshold or budget moved.
@task_item n=4 part=untouched
Fixtures, the fake agent's command line, receipts, screens and recorded hook payloads: no fixture or fake-agent option was added or changed.
@task_item n=5 part=untouched
The log format, the process log line fields, the log event corr rows and the closed word sets: unbound is of the console-key closed set already and not-taken stands; no schema edit.
@task_item n=6 part=untouched
viola run, viola revive and viola verify, their start refusals, exit causes and preflight order: the named up's change is in its selection alone.
@task_item n=7 part=untouched
Security vector tests (cross-user peers, strict modes, socket directory, pinned exe hash, env strip, paste control characters): untouched; the instance directory a named up opens at is unchanged.
