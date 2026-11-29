@task_prose part=session
The fleet console now acts on only two keys below its 80x24 frame floor: q in the list and Ctrl-C (Interrupt) from every mode; every other key is logged as the closed console-key word unbound and dropped.
Below the floor an open prompt (confirm, answer, editing line) is kept with its action, dialog and typed text, the selection and the shown result unmoved; once the terminal fits again the prompt is drawn again and its keys act as before.
The console's run loop now reads the terminal size before each key read and hands whether the frame fits to the key dispatch.
viola up given names now takes any gone instance it scanned as a candidate whatever its heartbeat and log end; the unnamed rule (heartbeat before this boot and not ended) is unchanged, a live instance still reads already-live, a stale one stale-heartbeat, and a name the scan did not hold still reads not-taken.
No IPC method, endpoint, event, socket, port, env var, crate, dependency, schema or closed word was added; no count moved; nothing retired.
@task_file n=1 path=src/cmd/up.rs
what: the viola up verb — its selection rule over the reboot's gone instances, its candidate and skip outcomes, its named-instance argument and help text
@task_file n=2 path=src/console/mod.rs
what: the viola console component — its run loop, its bounded key reader and key dispatch, its modes (list, confirm, answer, editing line) and the console-key diagnostics word it writes
@task_file n=3 path=tests/cli_up.rs
what: the integration tests of the viola up verb — named and unnamed selection, spawned terminals, outcome lines and exit
@task_file n=4 path=tests/tui_console.rs
what: the PTY end-to-end tests of the viola console — below-the-floor key dropping, a prompt kept and drawn again once it fits, revive of an ended instance
@task_item n=1 part=touches
decision/console-editing-line-bounded: below the frame floor only Interrupt ends the editing-line read; every other key is unbound and the line and its text are kept (an expected amendment, on the operator's answer F2).
@task_item n=2 part=touches
decision/console-key-reader-bounded: the key dispatch now takes a fits flag; below the floor keys stay of the closed classes and an unmatched key writes the closed word unbound, folded into one unbound count line on the editing line — no new word, the reader's bound unchanged.
@task_item n=3 part=touches
decision/console-typed-text-as-data: typed text on the editing line is held unchanged below the floor and handed to its verb as data only once the terminal fits again; nothing below the floor dispatches it.
@task_item n=4 part=touches
decision/console-runs-verbs-as-children: a confirm kept below the floor runs its action child only on y once the frame fits; below the floor y and Escape are dropped (indirect, through the console's dispatch).
@task_item n=5 part=touches
decision/console-terminal-and-home-check: the console's run loop now reads the terminal size on every poll ahead of the key read; the start-up terminal and home checks are unchanged (indirect).
@task_item n=6 part=touches
decision/console-action-child-outlives-quit and decision/console-agents-child-outlives-quit: q in the list still quits below the floor, Ctrl-C ends from every mode including an open prompt, so a quit below the floor may leave an action child running as before (indirect).
@task_item n=7 part=touches
contract/strict-modes-refusal/console: the console's refusal path is unchanged; check only that no row states the console dispatch keys below the floor (indirect).
@task_item n=8 part=touches
decision/up-checks-before-log-and-spawn: viola up's selection now takes a named gone instance whatever its heartbeat and log end; the strict-modes and home checks still come before its log and before any spawn (indirect, through the up verb's selection).
@task_item n=9 part=touches
decision/revive-recorded-cwd-spawn-dir, decision/revive-cwd-spawn-only, decision/spawn-cwd-snapshot-only and decision/cwd-only-in-snapshot: a named up now opens a terminal at the recorded directory of an instance ended this boot (the overseer's PROVISIONAL reading M2); the security cwd rows stay unmoved, the recorded cwd still used only to spawn.
@task_item n=10 part=touches
contract/collision-check/already-live and contract/collision-check/stale-heartbeat: viola up still skips a live instance as already-live and a stale one as stale-heartbeat, named or not — unchanged, a check that no row ties these to the old named rule.
@task_item n=11 part=touches
decision/cli-names-through-name-check and decision/names-through-validated-type: viola up's names still pass the viola name check unchanged; a name the scan did not hold reads not-taken, exit 1 (indirect).
@task_item n=12 part=touches
contract/strict-modes-refusal/up: viola up's strict-modes refusal is unchanged; check only that its row states no selection rule now changed.
@task_item n=13 part=touches
decision/console-diagnostics-closed-words: the below-the-floor dispatch logs only the closed word unbound and a count, no key byte.
@task_item n=14 part=touches
decision/refusals-never-block-human: below the floor Ctrl-C still ends the console from every mode, so no key trap is introduced (the overseer's PROVISIONAL reading M1: inside an open prompt q is dropped and only Ctrl-C ends).
@task_item n=1 part=untouched
The wrapper channel, its methods, frames, error codes, refusals and response log lines: no IPC method, frame or code changed.
@task_item n=2 part=untouched
The MCP server, its tools, stdin cap, schemas and isError results.
@task_item n=3 part=untouched
The hook contract, its payload parsing, fail-open rule and hook-decision details.
@task_item n=4 part=untouched
The socket directory, socket modes, peer euid checks and server verification before a frame.
@task_item n=5 part=untouched
Dependency security, CI workflows, pins, cargo-deny, zizmor, toolchains and release build rules: no dependency, crate or workflow changed.
@task_item n=6 part=untouched
Secret management, credential stripping, the child environment and the artifact canary scan.
@task_item n=7 part=untouched
The paste and send text character sets, control-character refusals and bracketed paste delivery.
@task_item n=8 part=untouched
viola verify, its probes, stamps, fixtures and refusal codes, and the live rigs.
@task_item n=9 part=untouched
The pinned binary, plugin files, the trust record and the Claude home rules.
@task_item n=10 part=untouched
The absences (network listener, accounts, secrets, database, hosting): no capability added or removed.
