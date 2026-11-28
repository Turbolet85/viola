@task_prose part=session
The console's key line was shortened from 98 to 79 columns so every binding shows whole at the 80x24 floor; a unit test pins it and the console's 80-column run test was renamed to assert the whole line.
The R4 fleet rig gained an after phase for R4b: a live arm that refuses r4b-not-granted as its first act, refuses on a locked desktop, then reads only the board and the window lines; and a rehearsal arm over a test-owned home and PATH.
The after verdict line prints words and counts only (live, placed, order, gone), no name, pid, workspace number or path; new refusal words no-jq and no-home sit beside the kept ones.
Measured: R4b's gone counts only stale board items, because the board omits gone instances, so an instance up left unrestored reads a false green; the plan's one-wrapper-fewer fail side also read green, since a wrapper left running stays live on the heartbeat board.
No diagnostics line, event, span, log field, detail code, CI step or dependency changed; the live arm was never fired and the gated live readings stay open.
@task_file n=1 path=src/human/console.rs
what: the console's key line constant, the one help line of bindings the fleet console draws, and its 80-column floor unit test
@task_file n=2 path=src/console/mod.rs
what: the fleet console, its frame draw and its run loop over the fakes, with the 80-column run test
@task_file n=3 path=scripts/r4-up.sh
what: the R4 fleet rig, a test-only script that plants, ends and restores a fleet and reads the board and window lines into a verdict line; R4a windows phase and the new R4b after phase
@task_item n=1 part=touches
The console's diagnostics: the console-key, console-frame and console-action additive fields of the diagnostic line, if any row names the key line's bindings or the frame's width; the key line's words changed, not its events.
@task_item n=2 part=touches
The console's output streams and its role files: the console stdout contract and the console diagnostics file, as rules over the component whose frame draw changed.
@task_item n=3 part=touches
Console actions having no span of their own and the console's panic outcome by role: rules over the fleet console the session edited, unchanged in substance.
@task_item n=4 part=touches
Any row stating there is no interactive terminal interface, or no telemetry from screen content: the console frame and its key line are an interactive screen the session reshaped.
@task_item n=5 part=touches
Heartbeat liveness and the stale threshold: the list liveness contract and the heartbeat-as-liveness decisions are what R4b's live and gone counts read; the measurement shows gone instances are omitted from the board, so gone counts stale items only.
@task_item n=6 part=touches
Liveness transitions not logged and the heartbeat file not logged: R4b can only infer an unrestored instance from the board, since no line records a transition.
@task_item n=7 part=touches
The viola up and viola open CLI process-log files and exit 1 from viola up: the fleet start and restore R4b reads after a reboot, parents first through revive.
@task_item n=8 part=touches
Path-free home-level lines and ids never logged: the R4b verdict line follows the same floor, printing no name, pid, workspace number, path or session id.
@task_item n=9 part=touches
Environment variables are not configuration: the rig reads no env var beyond PATH and HOME.
@task_item n=10 part=touches
Real-CLI verify never in CI and CI verify against the fake agent only: the R4b live arm is a host reading fired only on the operator's grant, never in CI; CI ran on the fakes.
@task_item n=11 part=touches
Test homes under one root and test homes kept until the gates run: the rig's rehearsal runs under a test-owned home and the test-scoped PATH.
@task_item n=12 part=touches
Machine-asserted telemetry verdicts: the rig's verdict line is a machine-read green or red word with counts, the reading the gated fleet capability rests on.
@task_item n=13 part=touches
The hyprctl-probe diag subject and the hyprctl-json parser: the rig's locked precondition calls hyprctl on the host, a stand-in in every run here.
@task_fact n=1 slug=pii-scrubbing-compliance
fact: The R4 fleet rig's verdict and refusal lines carry closed words and counts only, never an instance name, pid, workspace number, path or session id's characters.
@task_item n=1 part=untouched
Error capture and reporting: panic capture, the panic line, backtraces and future reporter rows; no error path changed.
@task_item n=2 part=untouched
Metric coverage and SLO budgets: counters, gauges, hook perf budgets, hyperfine gates and the zero-panics budget; no count or threshold a row holds moved.
@task_item n=3 part=untouched
The channel, MCP, hook, send, wait, dialog and link contracts and their detail and exit codes; none was reached.
@task_item n=4 part=untouched
OTel, exporter, network egress, Sentry, database and gRPC absences; none was added or removed.
@task_item n=5 part=untouched
Log format, log file location, logging stack, service identity and trace-context propagation rows; no field, sink, level or corr rule changed.
@task_item n=6 part=untouched
Banned telemetry dependencies and CI gate rows: no dependency and no CI step changed.
