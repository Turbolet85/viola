@task_prose part=session
The fleet console now reads the terminal size before each key press; below its 80x24 frame floor only q in the list, Ctrl-C from every mode and a resize act.
Below the floor every other key is logged as the console-key word unbound and leaves the mode, an open confirm, answer prompt or editing line with its text, the selection and the shown result as they were; once the terminal fits again the kept prompt is drawn and its keys act.
The overseer's provisional reading M1: below the floor, inside an open prompt, q is dropped too and only Ctrl-C ends the console.
viola up given names now takes every named gone instance whatever its heartbeat and its log's end say; the unnamed rule (gone, heartbeat before this boot, not ended) is unchanged; live and stale still skip; a name the scan did not hold still reads not-taken with exit 1.
No closed word, event, field, exit code or row count moved; no IPC method, env var, crate or schema was added; the viola --help text is untouched.
One PTY case that drove the console scroll was rewritten as the below-the-floor selection-keys witness; the scroll window is now witnessed at the unit layer only.
@task_file n=1 path=src/cmd/up.rs
what: the viola up verb — the reopen of instances the reboot left, its selection rule (pick and select), its outcomes already-live, stale-heartbeat and not-taken, its names argument help and its unit cases
@task_file n=2 path=src/console/mod.rs
what: the fleet console — its key dispatch by mode (list, confirm, answer prompt, editing line), the run loop that reads the size and draws the frame, the console-key log word, and its unit cases
@task_file n=3 path=tests/cli_up.rs
what: the viola up integration suite — unnamed and named up over fake instances, the instance lines and exit codes
@task_file n=4 path=tests/tui_console.rs
what: the fleet console PTY end-to-end suite — keyboard reach of the console over a real PTY, prompts, revive and the frame below and above the floor
@task_item n=1 part=touches
decision/console-no-key-trap: below the frame floor n and Escape no longer leave a prompt (they are unbound); Ctrl-C still ends the console from every mode, so no trap; per the provisional M1 reading q is dropped inside an open prompt below the floor.
@task_item n=2 part=touches
decision/console-editing-line-exception: below the floor the editing line is kept with its text and its keys are unbound (folded into one unbound count line for the read); only Ctrl-C ends the editing read there.
@task_item n=3 part=touches
decision/console-key-labels-prefix-their-words: the labelled keys of a prompt kept below the floor do not act until the terminal fits again, so a label shown in a drawn prompt may not act while the frame is below the floor.
@task_item n=4 part=touches
decision/time-bounds-never-on-human: a prompt kept below the floor stays open with no time bound until the terminal fits; confirm that rule still holds.
@task_item n=5 part=touches
decision/human-keystrokes-never-blocked: below the console floor most human keys are dropped as unbound; check whether this rule covers the console or only the passthrough.
@task_item n=6 part=touches
decision/console-selection-by-gutter-mark: j and k no longer move the selection below the floor; the gutter mark stays where it was.
@task_item n=7 part=touches
contract/viola-up-output/instance-line: the line's form is unchanged, but a named viola up now prints it for gone instances ended this boot or with a heartbeat after the boot, which before were left out.
@task_item n=8 part=touches
decision/manual-keyboard-pass: the console's keyboard reach now has a below-the-floor case (only q and Ctrl-C act) that the manual keyboard pass would walk.
@task_item n=9 part=touches
decision/tui-boundary-assertions-only: the console's PTY witness for the scroll window was replaced by a below-the-floor case; the scroll is witnessed by unit cases alone, no PTY case drives a scroll.
@task_item n=10 part=touches
decision/a11y-inside-existing-suites: the new console and up cases sit in the existing unit, integration and e2e suites; no new a11y suite.
@task_item n=11 part=touches
decision/cli-not-keyboard-interactive: viola up stays non-interactive; the named rule is argument-driven only.
@task_fact n=1 slug=5-keyboard-navigation
fact: Below the fleet console's 80x24 frame floor only q in the list, Ctrl-C from every mode and a resize act; every other key is logged unbound and changes nothing, an open prompt and its text kept and drawn again once the terminal fits.
@task_item n=1 part=untouched
viola run TUI passthrough contracts (entry, human keystrokes, vendor content, terminal bytes, feed panic, focus/mouse/resize sequences): the passthrough was not changed.
@task_item n=2 part=untouched
CLI refusal format, unable and hint lines, reason codes, exit codes and --json failure documents: no refusal, code word or exit code moved.
@task_item n=3 part=untouched
viola list board, its captions, colour, SGR, stale-row dim and NAME truncation rules: no board or colour output changed.
@task_item n=4 part=untouched
viola revive refusals and the revive list, link and unlink, plugin install, verify, wait and switch outputs: none changed.
@task_item n=5 part=untouched
viola --help group labels, usage line and served verbs: the help text is untouched.
@task_item n=6 part=untouched
Screen-reader targets and setups, the WCAG and compliance stance, and the absences of a web, touch or i18n surface: no change reaches them.
@task_item n=7 part=untouched
CI integration, gate breach, zero flakiness, mutation audit and coverage gate rules: no gate or harness surface changed.
@task_item n=8 part=untouched
Compositor, dialog-hold, reap, window and open-live time bounds, socket and strict-modes refusals: none moved.
