@task_prose part=chunk
A verification entry over the built fleet console and the fleet starts (open, up, revive): it measures the console against keyboard reach, no key trap, use of colour, focus visible and consistent identification, plus the head's clauses no spinner and fleet starts keep the TUI boundary.
It builds only tests that witness what the console already does, driven under its own pseudo-terminal with a test-owned home, the test-scoped PATH and fake agents; any product change to the console is a fork of the operator's, not built here.
Master rows that state these rules (among them a no-key-trap rule, conservative arm stating only what the console already does) are written only on the operator's word.
It also carries two R4b items into the after-phase rehearsal check of the fleet on the founder's host: two session-starts and a parent edge, and gone read from the home's instances list; the live arm stays un-fired.
It states which capability, if any, it claims and which clauses stay gated on a live reading at the operator's host.
@task_file n=1 path=scripts/r4-up.sh mark=edits
what: the R4 rehearsal script of the fleet on the founder's host, its R4b after-phase check and the rehearsal's stand-ins — edits: the after phase in its rehearsal form, the rehearsal's stand-ins
@task_item n=1 part=needs
Keyboard reach of the fleet console: every console action (select, open, focus, send, answer a permission or a plan, last, pause, release, revive, switch, quit) is reachable by keys alone from the list, measured per mode; the console's editing line is the one interactive input and the plain CLI takes none.
@task_item n=2 part=needs
No key trap in the fleet console: for every mode (the list, a confirm, an answer prompt, the editing line, a result shown, a refusal shown, the one-line frame below the 80x24 floor) the keys that leave it and where they land, how q and Ctrl-C behave in each, and no mode a key sequence can enter and not leave.
@task_item n=3 part=needs
States by word: every state the console frame conveys (wheel, instance state, selection, refusal, result, confirm) is carried by a printed word, never by colour or position alone; the console draws no colour, and refusal and failure words are never coloured.
@task_item n=4 part=needs
Focus visible: the mark that carries the console's selected row (its gutter mark), and whether it survives the 80-column cut, name truncation on a narrow terminal and a redraw.
@task_item n=5 part=needs
Consistent identification: the label each verb, key and state has across the console's 79-column key line, its prompts, its board and the help; one thing never named two ways, fixed strings held by their literal.
@task_item n=6 part=needs
No spinner: what the console draws while a child action runs, up to the 53.5 s bound, read against the rules on spinners, static linear output and time bounds that fall on the driver and never on the human.
@task_item n=7 part=needs
Fleet starts keep the TUI boundary: what open, up and revive write to the operator's terminal against what they leave to the spawned terminal; the terminal belongs to the child, viola writes no bytes of its own onto it, and the up instance line and revive output stay as their contracts say.
@task_item n=8 part=needs
The console tests drive the built binary under an outer pseudo-terminal through the pinned TUI boundary driver, under a test-owned home and the test-scoped PATH with fake agents only; no live start, no real claude, no real home read, no compositor dispatch beyond a named read-only query.
@task_item n=9 part=needs
Human keystrokes into the console's modes are never blocked or swallowed; the console's send is refused while the human types, and terminal focus, mouse and resize events never move the wheel.
@task_item n=10 part=needs
A refusal shown in the console keeps the refusal layout: the unable line with its reason code beside a plain word, then its hint, no stack trace or bare status as the error text.
@task_item n=11 part=needs
R4b-1 change: the after phase also reads each live instance's two newest session-start lines in its own events log (the same id, the newer one after this boot), prints words only and never an id's characters, and reads green only with at least one live parent edge among the live instances.
@task_item n=12 part=needs
R4b-2 change: the after phase reads the names under the home's instances list against the board's live names, reads red on a name not live, and states which of them count against green (an instance released or gone before the reboot stands there too).
@task_item n=13 part=needs
The claim: no WCAG conformance claim for the terminal; output-discipline assertions stand in for the success criteria, manual keyboard and screen-reader passes and live readings are supplements that gate nothing, so clauses needing the operator's host stay gated.
@task_item n=14 part=needs
The tests witness only what the console already does: a mend (a new key, a new mode, a changed exit, a reworded label, a changed line, an indicator while an action runs) is a fork priced for the operator, and master rows change only on his word.
@task_standing n=1
convention: each new a11y assertion lives inside an existing test suite and runs inside the coverage suite, with no separate a11y driver, suite value or artifact of its own
home: 9-ci-integration
@task_standing n=2
convention: a11y failures are nextest failures; the CI test gate allows no skips
home: bootstrap-phases-derive-for-route-setup-project
@task_standing n=3
convention: each new test is free of flakiness with no retries, and a gate breach fails the build; manual checks stay supplemental
home: 10-slo-invariants-a11y-budgets
@task_standing n=4
convention: each fixed string a new test pins is pinned by its literal, refusal layout held by literal pins
home: 8-cognitive-accessibility · cognitive-accessibility
@task_standing n=5
convention: each boundary test is sequenced on records and never inspects claude content; the closed non-editing stdin list rules which bytes count as editing
home: keyboard-test-harness
@task_item n=1 part=not_needed
Screen-reader targets and setups (Orca with GNOME Terminal or foot): the chunk runs no manual screen-reader pass and opens no window.
@task_item n=2 part=not_needed
Link and unlink, and plugin install outputs and exit codes: the chunk touches neither verb.
@task_item n=3 part=not_needed
Hook-call and MCP frame-tool refusals (socket directory, strict modes, server verify) and the MCP wait tool: the chunk drives no hook or MCP channel.
@task_item n=4 part=not_needed
Absences of a web, graphical or touch frontend, internationalization and a rendered page, and the N/A contrast, focus-management and WCAG-mapping harness areas: nothing in the chunk is a page.
@task_item n=5 part=not_needed
Structured violation JSON rows: the chunk adds no violation document.
@task_item n=6 part=not_needed
viola verify step and interrupted output, viola wait waiting and timed-out lines, and log identity tags: the chunk changes none of those outputs.
@task_item n=7 part=not_needed
Client euid refusal strategy, link pair validation and peer reply screening: transport-side rules the chunk's tests do not reach.
