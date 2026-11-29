@task_prose part=session
The session changed the up selection rule: a named viola up now takes any gone instance whatever its heartbeat and its log's end; the unnamed rule (gone before the boot, not ended) is unchanged.
Under a name, a live instance still reads already-live and a stale one stale-heartbeat; a name the scan does not hold still reads not-taken, exit 1. The internal not-taken pick variant was removed as dead code; the outcome word not-taken stands.
The terminal fleet console now reads the terminal size before each key read: below the 80x24 frame floor only q in the list and Ctrl-C (from every mode) act, every other key is logged as the closed console-key word unbound, and an open prompt, its text, the selection and the shown result are kept until the frame fits again.
The up verb's help and module doc now state the named rule; the top-level viola --help text is untouched. No IPC method, event, field, exit code, env var, crate or dependency was added, and no closed word set or count moved.
@task_file n=1 path=src/cmd/up.rs
what: the up verb: re-opening gone instances after a reboot, its selection rule for named and unnamed instances, its outcome lines and its help text (edited)
@task_file n=2 path=src/console/mod.rs
what: the terminal fleet console: its key dispatch per mode and its run loop that reads the size, draws the frame and takes the board (edited)
@task_file n=3 path=tests/cli_up.rs
what: the integration tests of the up verb's selection and outcome lines (edited)
@task_file n=4 path=tests/tui_console.rs
what: the end-to-end PTY tests of the terminal fleet console (edited; the scroll case rewritten as the below-the-floor selection-keys case)
@task_item n=1 part=touches
decision/up-selection-rule: up re-opens only instances gone before the boot is now true of the unnamed form alone; a named gone instance is taken whatever its heartbeat and log's end.
@task_item n=2 part=touches
contract/cli-verbs/up: a named up takes any gone instance; live reads already-live, stale reads stale-heartbeat, a name the scan does not hold reads not-taken.
@task_item n=3 part=touches
contract/viola-up-exit-codes/0 and contract/viola-up-exit-codes/1: a named up of gone instances ended this boot now exits 0 with one placed line each; a not-scanned name still exits 1.
@task_item n=4 part=touches
decision/no-start-over-live-instance: indirect, through the up selection rule; a named up still skips a live or stale instance, so the rule holds under the widened named form.
@task_item n=5 part=touches
decision/up-parents-first: indirect, through the up selection rule; instances newly taken under a name are placed in the same order (the test reads three placed lines in name order).
@task_item n=6 part=touches
decision/up-writes-no-state: indirect, through the up verb; the change widens selection only and adds no state of up's own.
@task_item n=7 part=touches
decision/one-gone-reader: indirect, through the up selection rule; the named arm still decides on the board read model's gone reading, now ignoring its heartbeat-before-boot and ended qualifiers.
@task_item n=8 part=touches
decision/spawn-directory-confined-to-snapshot and decision/revive-in-place: indirect, through up; a named up now opens a terminal at the recorded directory of an instance ended this boot (the overseer's provisional reading M2), the directory rules themselves unmoved.
@task_item n=9 part=touches
contract/session-liveness/gone, contract/session-liveness/live and contract/session-liveness/stale: indirect, through up; the named form now takes every gone and skips live and stale by these readings.
@task_item n=10 part=touches
decision/terminal-fleet-console: the console now has a below-the-frame-floor key rule: below 80x24 only q in the list and Ctrl-C act, other keys are unbound and an open prompt is kept; inside an open prompt q is dropped and only Ctrl-C ends the console (the overseer's provisional reading M1).
@task_item n=11 part=touches
decision/cli-flag-and-subcommand-style: indirect, through the up verb's per-verb help, whose names argument now reads gone instances to re-open whatever their heartbeat and log's end; the top-level help literal is unchanged.
@task_item n=12 part=touches
decision/refusal-details-closed-set and decision/wire-enum-values-kebab-case: indirect; the console's below-the-floor drop reuses the closed console-key word unbound and up keeps not-taken, so no closed set grows.
@task_item n=1 part=untouched
The wrapper channel, its JSON-RPC methods, frames, fault codes and refusal reasons: no method, param or result moved.
@task_item n=2 part=untouched
The MCP server and its tools, results and exit codes: nothing in the MCP surface moved.
@task_item n=3 part=untouched
Event kinds, event data, the events log and the instance snapshot and its fields: no event, field or snapshot shape changed.
@task_item n=4 part=untouched
The run, revive and adopt start paths, their refusal codes and exit codes, and the revive json documents: unchanged.
@task_item n=5 part=untouched
Stack, dependency policy, build system, CI, toolchain, MSRV, coverage floors and the e2e-home headroom floor: no dependency, gate, threshold or floor row moves; the frame floor of the console is not the e2e-home headroom floor.
@task_item n=6 part=untouched
Occupied names (binaries, commands, crates, environment variables, sockets, files): no name taken or freed.
@task_item n=7 part=untouched
The wrapper's own human-key passthrough, wheel and resize rules for the wrapped child: the console's key rule does not reach the wrapper.
@task_item n=8 part=untouched
The Hyprland window seam and its errors, hooks and their tiers, the plugin, the capability ledger and verify: not reached; the chunk claims no capability.
