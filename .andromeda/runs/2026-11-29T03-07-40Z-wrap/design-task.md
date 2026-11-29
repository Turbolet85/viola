@task_prose part=session
The fleet console below its 80x24 frame floor now acts on only q in the list and Ctrl-C (every mode); every other key writes the console-key word unbound and leaves the mode, an open prompt (confirm, answer, editing line) with its text, the selection and the shown result as they were.
A prompt kept open below the floor is drawn again once the frame fits, and its keys act again then; j and k move nothing below the floor.
The console reads the terminal size ahead of each key read so the floor check is made per poll.
A named viola up now takes any gone instance whatever its heartbeat and log end read (an instance ended this boot included); the unnamed rule (beat before and not ended) is unchanged; live stays already-live, stale stays stale-heartbeat.
not-taken now comes only from a name the scan did not hold; the up help text for its names says the named rule; no closed word, exit, event or count moved, nothing retired.
Overseer readings held PROVISIONAL wherever a row states them: inside an open prompt below the floor q is dropped and only Ctrl-C ends the console; a named up opens a terminal at the recorded directory of an instance ended this boot.
@task_file n=1 path=src/cmd/up.rs
what: the viola up verb — its selection of gone instances to re-open (named and unnamed rule), its outcome words and its names help text; edited
@task_file n=2 path=src/console/mod.rs
what: the fleet console — its key dispatch per mode (list, confirm, answer, editing line) and its run loop reading the terminal size against the frame floor; edited
@task_file n=3 path=tests/cli_up.rs
what: the viola up integration checks — unnamed up leaving out ended or this-boot instances, named up taking them; edited
@task_file n=4 path=tests/tui_console.rs
what: the fleet console PTY checks — keys below the floor, a kept prompt redrawn once it fits, revive of an ended instance; edited
@task_item n=1 part=touches
Fleet console keys any other key (unbound): below the frame floor every key but q in the list and Ctrl-C is unbound and changes nothing.
@task_item n=2 part=touches
Fleet console keys confirm: below the floor y, n and Escape are unbound and the confirm is kept; it runs on y once the frame fits; at or above the floor unchanged.
@task_item n=3 part=touches
Fleet console keys answer and answer on a question: below the floor the answer prompt's keys are unbound and the prompt with its text kept; at or above unchanged.
@task_item n=4 part=touches
Fleet console keys editing line: below the floor its keys are unbound, folded into one unbound count line for the read, the text kept; only Ctrl-C ends the editing read there.
@task_item n=5 part=touches
Fleet console keys q: below the floor q acts only in the list; inside an open prompt it is dropped (PROVISIONAL overseer reading).
@task_item n=6 part=touches
Fleet console keys Ctrl-C: ends the console from every mode below the floor, a prompt left open included.
@task_item n=7 part=touches
Fleet console view selection: below the floor j and k move nothing; the selection stays where it was.
@task_item n=8 part=touches
viola up outcome words not-taken: now only a name the scan did not hold reads not-taken; a named gone instance is never not-taken.
@task_item n=9 part=touches
viola up outcome words already-live and stale-heartbeat: a named live instance stays already-live and a stale one stale-heartbeat; any other named gone instance is taken whatever its heartbeat.
@task_item n=10 part=touches
CLI verb output viola up and viola up output line order or dry-run: a named up of instances ended this boot prints a live placed line for each in name order, exit 0, where it used to leave them out; a dry run would-opens them.
@task_item n=11 part=touches
name/command/up: the per-verb help for up's names now says gone instances are re-opened whatever their heartbeat and log end read, else every one the reboot left; the viola --help verb groups are untouched.
@task_item n=12 part=touches
Indirect, through the console's key dispatch: One console action at a time and Fleet console actions run the CLI verbs — a prompt kept below the floor stays the one pending action and runs its verb only once the frame fits.
@task_item n=13 part=touches
Indirect, through the up selection: the up outcome for an instance ended this boot opens a terminal at its recorded directory (PROVISIONAL overseer reading); cwd-missing and the security cwd rules unmoved.
@task_item n=1 part=untouched
Brand identity, colour palette, typography, spacing, iconography and depth: no glyph, colour, column, width or style changed.
@task_item n=2 part=untouched
The viola list board and table rows: columns, NAME cut, skip counts, row escaping and strict-modes scan unchanged.
@task_item n=3 part=untouched
viola revive, viola run, viola verify, viola link and unlink, viola send readback, viola wait and viola last outputs and their refusal codes: none of those verbs changed.
@task_item n=4 part=untouched
CLI exit codes, exit 21 causes, refusal hints, the stderr forms and the colour decision order: no exit, hint, stream or colour rule moved; up's unscanned-name exit 1 stands.
@task_item n=5 part=untouched
The viola --help verb groups and the hidden mcp verb: the help literal is untouched and no verb was added or removed.
@task_item n=6 part=untouched
The adopt absence in the fleet console and the console refusals (no terminal, home refused, home widened mid-run): no action added and no refusal changed.
