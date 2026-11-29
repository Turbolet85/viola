@task_prose part=chunk
Builds two of the operator's answers to the fleet a11y verification forks, over the fakes, and claims no capability.
F2: below the fleet console's 80x24 floor only q, Ctrl-C and a resize act; every other key is read and dropped, and an open prompt (a confirm, the answer prompt, the editing line with its text) is kept and drawn again as it was once the frame fits.
F8: a named viola up takes any gone instance whatever its heartbeat; the unnamed viola up after a reboot stays exactly as it is; a name the scan does not hold still reads not-taken; so the console's v on a gone row ended this boot revives it.
F7 builds no code: R4b's after arm already runs its one dry run; its live arm stays unfired and its rehearsal and grant-refusal probe are re-run green.
@task_file n=1 path=src/console/mod.rs mark=edits
what: the fleet console's loop and key dispatch, the one interactive input with its editing line, prompts and kept mode — edits: State::press_read and press (the dispatch below the floor), the loop's size read ahead of the press in run
@task_file n=2 path=src/cmd/up.rs mark=edits
what: the viola up verb, its selection of gone instances and its outcome lines (instance line, not-taken) — edits: pick's named arm
@task_file n=3 path=tests/tui_console.rs mark=edits
what: the fleet console's PTY boundary tests over fake agents — edits: console_revive_reaches_an_ended_instance (drops its back-dated heartbeat), console_scroll_follows_the_selection (runs at 80x5, below the floor, where j and k are now dropped), new floor-key cases
@task_file n=4 path=tests/cli_up.rs mark=edits
what: the viola up CLI literal tests — edits: up_leaves_out_an_instance_ended_on_purpose_or_this_boot (its named half now taken, its unnamed half pinning the unnamed rule), a case pinning the unnamed up leaving out an instance ended this boot
@task_file n=5 path=scripts/r4-up.sh mark=re-reads
what: R4b's after arm, its rehearsal and its grant-refusal probe re-run green, the live arm kept unfired
@task_item n=1 part=needs
Below the console's 80x24 floor the dispatch acts only on q, Ctrl-C and a resize; every other key is read and dropped, never left queued or applied once the frame fits.
@task_item n=2 part=needs
q and Ctrl-C keep working below the floor, so the console still has no key trap at any terminal size.
@task_item n=3 part=needs
An open prompt (a confirm, the answer prompt, the editing line with its typed text) is kept across the stretch below the floor and drawn again unchanged once the frame fits; the editing line stays the one interactive input and its text is not lost or altered by dropped keys.
@task_item n=4 part=needs
The console's closed key classes and its key labels stay as they are: the chunk adds no key and renames no label, it only gates which classes act below the floor.
@task_item n=5 part=needs
A resize below the floor is a key that acts: the loop's size read ahead of the press decides floor or fit, and focus, mouse and other terminal events below the floor move nothing.
@task_item n=6 part=needs
A named viola up takes any gone instance whatever its heartbeat; a name the scan does not hold still reads not-taken, its fixed outcome word and line unchanged.
@task_item n=7 part=needs
The unnamed viola up after a reboot keeps its rule exactly (a heartbeat before the boot and no end after the newest start), so it still leaves out an instance ended on purpose or this boot; a test pins that.
@task_item n=8 part=needs
The console's v on a gone row ended this boot now revives it through viola up with the name and --json; the PTY case reaches that without back-dating the heartbeat.
@task_item n=9 part=needs
viola up's human and --json output keep their fixed shapes and literals; changed outcomes are pinned by literal in the existing CLI tests.
@task_item n=10 part=needs
The console PTY tests drive the console through the outer-PTY boundary driver and assert boundary output only, sequenced on records, never by parsing screen content beyond signatures; the scroll case moves out from below the floor or asserts j and k dropped there.
@task_item n=11 part=needs
Every test start runs under a test-owned home and the test-scoped PATH against fake agents; no live start, no real terminal, compositor, claude, instance or the operator's real home is touched; no live arm of any r script fires.
@task_item n=12 part=needs
R4b's after rehearsal and its grant-refusal probe are re-run and stay green; the grant refusal stays the live arm's first act, and the live arm is not fired.
@task_item n=13 part=needs
No capability is claimed and no live reading gates the chunk; the console-actions capability stays gated on the operator's own live re-reading, not re-worded here.
@task_item n=14 part=needs
The new and edited cases run in the existing suites under the CI test gate: no skip, no retry, no flaky case, a failure fails the build.
@task_item n=15 part=needs
The pre-push coverage merge is read for the watched truncated fake-agent profile refusal; a recurrence is recorded, a green run counted.
@task_standing n=1
convention: each new a11y case lands inside an existing test suite and runs in the coverage suite, with no separate a11y driver, suite or artifact
home: 9-ci-integration
@task_standing n=2
convention: each new test is deterministic, never skipped or retried, and its failure fails the build
home: 10-slo-invariants-a11y-budgets
@task_standing n=3
convention: each new console boundary test drives the outer PTY, is sequenced on records and never inspects agent content
home: keyboard-test-harness
@task_standing n=4
convention: each fixed CLI string a new case asserts is pinned by its literal
home: 8-cognitive-accessibility · cognitive-accessibility
@task_standing n=5
convention: each a11y failure surfaces as an ordinary nextest failure in the existing suites
home: bootstrap-phases-derive-for-route-setup-project
@task_item n=1 part=not_needed
The viola run TUI passthrough rows (entry, human keystrokes, vendor content, own terminal bytes, feed panic, refused peer): the chunk changes the fleet console and viola up, not the wrapped passthrough.
@task_item n=2 part=not_needed
The viola list board and stale-row rows (caption, order, colour, unwrapped separator, dim, escape sequences) and NAME truncation: no board output is changed.
@task_item n=3 part=not_needed
viola link and unlink, plugin install, hook event and dialog calls, MCP frame tools and frame-verb refusals: none of those verbs is reached.
@task_item n=4 part=not_needed
The instance-unreachable details and exit 21 document, send refusals, wait and verify output lines: the chunk sends nothing and adds no verify or wait step.
@task_item n=5 part=not_needed
The compositor and window time bounds (each compositor read, window step wait, open's live wait, switch reap wait): nothing is dispatched to the compositor.
@task_item n=6 part=not_needed
The manual Orca and keyboard passes and their screen-reader targets: no manual pass is run in this chunk.
@task_item n=7 part=not_needed
The absences of a web or graphical frontend, a touch surface and internationalization, and the N/A web harness areas (contrast, focus management, WCAG mapping, structured violation JSON): nothing of them is reached.
@task_item n=8 part=not_needed
The strategy-level scope and tier rows (tier Standard, no compliance regime, no WCAG claim, no AAA cognitive escalation, no reading-level gate): the chunk sets no a11y scope or tier.
