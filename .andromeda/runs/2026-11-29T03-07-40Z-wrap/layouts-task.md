@task_prose part=session
The console below its 80x24 frame floor now acts on only three things: q in the list, Ctrl-C from every mode, and a resize.
Below the floor every other key writes the console-key word unbound and leaves the mode, an open prompt with its text, the selection and the shown result as they were; once the frame fits again the kept prompt is drawn again and acts.
The console reads the terminal size ahead of each key press on every poll; the board take and the redraw are unchanged.
A named viola up now takes any gone instance whatever its heartbeat and log end read; the unnamed rule (heartbeat before this boot and not ended) is unchanged, a live instance still reads already-live, a stale one stale-heartbeat, a name the scan did not hold not-taken with exit 1.
The help line of viola up's names says the named rule; the viola --help text is untouched; no verb, word, exit code, count or event was added or retired.
@task_file n=1 path=src/cmd/up.rs
what: the viola up verb - its selection of candidate gone instances, its outcomes (already-live, stale-heartbeat, not-taken) and its per-verb help
@task_file n=2 path=src/console/mod.rs
what: the terminal fleet console - its key loop, its key dispatch by mode (list, confirm, answer prompt, editing line) and its frame floor check
@task_file n=3 path=tests/cli_up.rs
what: the integration check of the viola up verb - named and unnamed selection, the placed lines in name order
@task_file n=4 path=tests/tui_console.rs
what: the end-to-end terminal check of the fleet console - frames below and at the floor, prompts, revive, selection keys
@task_item n=1 part=touches
decision/console-frame-floor: below 80x24 only q in the list, Ctrl-C and a resize act; every other key is unbound and an open prompt, its text and the selection are kept, drawn again once the frame fits.
@task_item n=2 part=touches
decision/console-frame-floor, PROVISIONAL overseer reading M1: below the floor inside an open prompt q is dropped and only Ctrl-C ends the console; mark it provisional wherever a row states it.
@task_item n=3 part=touches
contract/cli-verbs/console: the console's keys below the floor - j and k move nothing, y, n and Escape in a confirm are dropped, the editing line's keys fold into one unbound count line; at or above the floor the keys are unchanged.
@task_item n=4 part=touches
contract/cli-verbs/up: a named gone instance is taken whatever its heartbeat and log end; the unnamed rule is unchanged; live already-live, stale stale-heartbeat, an unscanned name not-taken with exit 1.
@task_item n=5 part=touches
contract/cli-verbs/up, PROVISIONAL overseer reading M2: a named up opens a terminal at the recorded directory of an instance ended this boot; mark it provisional wherever a row states it.
@task_item n=6 part=touches
contract/cli-verbs/up's wording of each candidate instance: still true with the named rule; a picker should confirm no selection clause in it contradicts the named arm.
@task_item n=7 part=touches
contract/viola-verb-help/usage: viola up --help now reads the names' help as gone instances to re-open whatever their heartbeat and log end read, else every one the reboot left.
@task_item n=8 part=touches
decision/console-redraw-on-change: indirect - the size is read ahead of the key press each poll and the floor check handed to the key dispatch; the re-read and redraw on a change are unchanged.
@task_item n=9 part=touches
decision/console-key-line-fits-floor: indirect - a rule over the console's keys at the 80-column floor; below the floor the key line's keys are mostly unbound, the line itself unchanged.
@task_item n=10 part=touches
decision/console-own-surface: indirect - the console surface's key behaviour gained a below-the-floor mode; no key, word or prompt was added.
@task_fact n=1 slug=surface-console
fact: Below the 80x24 frame floor the console acts only on q in the list, Ctrl-C from every mode and a resize; every other key logs the console-key word unbound and keeps the mode, an open prompt and its text, the selection and the shown result, the kept prompt drawn again and acting once the frame fits.
@task_item n=1 part=untouched
The web surface absence: no page or web surface is added.
@task_item n=2 part=untouched
The viola list board and its BAY line, columns, truncation, tree, links block and colour rows: the board's rendering did not move.
@task_item n=3 part=untouched
The send, readback mirror, wait, last and answer output contracts and their refusals: no send or dialog output moved.
@task_item n=4 part=untouched
The viola revive, run and open contracts, their refusals and --json error codes: revive of an ended instance is unchanged.
@task_item n=5 part=untouched
The CLI exit-code rows, the --json one-document form, the internal-error forms and the shared refusal and hint rules: no exit code, word or hint was added.
@task_item n=6 part=untouched
The viola --help output rows (usage line, verb groups, setup row): the top-level help text is untouched.
@task_item n=7 part=untouched
The CLI token rendering, SGR styling, spinner, banner and progress-glyph decisions: no styling or token changed.
@task_item n=8 part=untouched
The viola mcp tools and tool results, the link and unlink output, the wheel verbs and the viola verify output and refusals: none of them moved.
