@task_prose part=chunk
Builds two of the operator's answers to the fleet a11y verification forks, and nothing else of the console.
F2: below the console's 80x24 floor the fleet console acts only on q, Ctrl-C and a resize; every other key is read and dropped, and an open prompt is kept and drawn again as it was once the frame fits.
F8: a named viola up takes any gone instance whatever its heartbeat; the unnamed viola up after a reboot stays exactly as it is, and a name the scan does not hold still reads not-taken.
F7 builds no code: R4b's live arm, which already runs one viola up dry run, stays unfired and its rehearsal and grant-refusal probe are re-run green.
@task_file n=1 path=src/console/mod.rs mark=edits
what: the fleet console's loop and key dispatch, which keeps the console mode across a resize — edits: the key dispatch below the floor (the state's key read and press), the loop's size read ahead of the press
@task_file n=2 path=src/cmd/up.rs mark=edits
what: the viola up verb, its selection of which gone instances it takes — edits: the pick function's named rule
@task_file n=3 path=tests/tui_console.rs mark=edits
what: the fleet console's PTY tests over fake agents — edits: the console revive case reaching an ended instance (drops its back-dated heartbeat), the scroll-follows-selection case that runs below the floor, the new floor-key cases
@task_file n=4 path=tests/cli_up.rs mark=edits
what: the viola up CLI tests over fake agents — edits: the case leaving out an instance ended on purpose or this boot (its named half flips, its unnamed half pins the unnamed rule)
@task_file n=5 path=scripts/r4-up.sh mark=re-reads
what: R4b's up check: its after-reboot rehearsal and its grant-refusal probe, re-run and kept green; its live arm built and not fired
@task_item n=1 part=needs
Below the 80x24 floor the fleet console acts on q and Ctrl-C as it does above it, and on a resize; every other key, of any key class, is read and dropped with no effect.
@task_item n=2 part=needs
An open prompt (a confirm, the answer prompt, the editing line with its text) is kept unchanged across a stretch below the floor and drawn again as it was once the frame fits; keys that would edit, confirm or answer it are dropped while below.
@task_item n=3 part=needs
The floor itself is the console frame's existing 80x24 rule, read not changed; the console decides above or below from the size it reads ahead of each key press.
@task_item n=4 part=needs
The fleet console's key contract (q, Ctrl-C, confirm, answer, answer on a question, editing line, any other key) gains the below-the-floor behaviour: only q, Ctrl-C and resize act there.
@task_item n=5 part=needs
A named viola up takes any gone instance the scan holds, whatever its heartbeat, including one ended this boot or ended on purpose.
@task_item n=6 part=needs
The unnamed viola up keeps its rule unchanged: it takes only an instance with a heartbeat before the boot and no end after its newest start, and leaves out an instance ended this boot; a test case pins that.
@task_item n=7 part=needs
A name the scan does not hold still reads the viola up outcome word not-taken, in the human line and in the --json document.
@task_item n=8 part=needs
The console's v action on a gone row ended this boot now revives it: v runs viola up with the row's name and --json, and the console's result row is that verb's own output (no longer not-taken).
@task_item n=9 part=needs
The viola up outcome words and output (live, would-open, not-taken, line order, --dry-run) stay the words the console and scripts read; only which instances a named up takes changes.
@task_item n=10 part=needs
Existing cases that encoded the old behaviour change with it: the console revive case drops its back-dated heartbeat, the scroll-follows-selection case no longer moves the selection with j and k below the floor, and the up case's named half no longer asserts not-taken for an instance killed this boot.
@task_item n=11 part=needs
F7 is re-verified, not built: R4b's live arm is not fired, its grant refusal stays its first act, and its rehearsal and grant-refusal probe are re-run green.
@task_item n=12 part=needs
Every test start runs under a test-owned home and the test-scoped PATH against fake agents only; no live start, no window, no compositor dispatch, no key to a real terminal, no real claude, no live script arm, nothing read of the operator's real homes.
@task_item n=13 part=needs
The chunk claims no capability; the F2 and F8 rows (the console frame floor, the up selection rule, the up verb contract and the not-taken outcome) land at this entry's wrap with the code.
@task_standing n=1
convention: each new or changed fleet console PTY case asserts the console's keys and view against the fleet console contracts (keys, gone row, selection, editing line) as drawn
home: surface-console
@task_standing n=2
convention: each new or changed viola up case asserts the verb's outcome word, exit code and stream placement, human line and --json document alike
home: surface-cli · surface
@task_item n=1 part=not_needed
Brand identity rows on the flight-progress strip, readback box, send readback and cocked dialog-pending strip: the chunk changes no strip, readback or send display.
@task_item n=2 part=not_needed
Colour palette, typography, spacing and colour-token rows: no colour, weight or column spacing changes.
@task_item n=3 part=not_needed
Iconography and viola list board or table rows (columns, BAY line, NAME cut, skip counts): the list verb is untouched.
@task_item n=4 part=not_needed
viola verify output and refusals, the auto-verify line and CLI verification state: verify is not touched.
@task_item n=5 part=not_needed
viola link and unlink output and --json, peer reply screening and wrapper fault detail rows: no link, peer or wrapper fault path changes.
@task_item n=6 part=not_needed
viola focus exit-1 codes and placement words, and viola wait output: no focus, placement or wait behaviour changes.
@task_item n=7 part=not_needed
viola send mirror and refusal hints for not-delivered sends: no send path changes.
@task_item n=8 part=not_needed
Web surface and rendered-page absences, and the self-validation protocol's token and design tests: viola renders no page and the chunk adds no visual design.
@task_item n=9 part=not_needed
The console adopt absence and viola --help verb groups: no verb or console action is added.
