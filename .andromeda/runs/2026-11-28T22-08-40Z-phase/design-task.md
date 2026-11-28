@task_prose part=chunk
A verification entry over the fleet console as built (viola console) and the fleet starts (viola open, viola up, viola revive): it re-measures the built console against SC 2.1.1, 2.1.2, 1.4.1, 2.4.7 and 3.2.4 and the clauses keyboard-only reach, no trap, states by word, no spinner, and fleet starts keep the TUI boundary.
It builds tests that witness what the console already does, driving it under its own pseudo-terminal with a test-owned home, the test-scoped PATH and fake agents only; no product change to the console (a new key, mode, exit, label, line or busy indicator) is built, each such mend being an operator fork.
It re-reads the masters' rows that define the TUI boundary against what open, up and revive write to the operator's terminal and what they leave to the spawned terminal.
It extends the R4b after phase of the fleet-host rehearsal script, rehearsal form only, with two items: reading each live instance's two newest session-start lines and needing a live parent edge, and reading gone from the home's instances against the board's live names.
New master rows (a no key trap rule among them) are written only on the operator's word, their conservative arm stating only what the built console already does.
@task_file n=1 path=scripts/r4-up.sh mark=edits
what: the R4 fleet-host rehearsal check that starts the fleet with viola up and reads the board back after the reboot, printing a one-line green or red verdict in words — edits: the after phase (R4b) in its rehearsal form and its rehearsal's stand-ins
@task_item n=1 part=needs
SC 2.1.1: every fleet console action (select, open, focus, send, answer a permission or a plan, last, pause, release, revive, switch, quit) reachable by keys alone from the list, as the fleet console keys rows bind each key.
@task_item n=2 part=needs
SC 2.1.2: for every console mode (the list, a confirm, an answer prompt, the editing line, a result shown, a refusal shown, the one-line frame below the 80x24 floor) every key that leaves it and where it lands; q and Ctrl-C in each mode as the fleet console keys rows state them, and any other key as the unbound key row states.
@task_item n=3 part=needs
SC 1.4.1: every state the console frame conveys (wheel, instance state, selection, refusal, result, confirm) carried by a word, never by colour or position alone; the console draws no colour, and colour may only ever be a second cue.
@task_item n=4 part=needs
SC 2.4.7: what marks the selected row in the fleet console view, and whether that mark survives the 80-column line cut and a redraw.
@task_item n=5 part=needs
SC 3.2.4: every label a verb, a key or a state has across the 79-column key line, the caption row, the prompts, the board and viola --help, held to the fixed phraseology vocabulary; where two labels differ for one thing.
@task_item n=6 part=needs
No spinner: what the console draws while a child action runs (up to the 53.5 s bound), read against the no spinner or elapsed-time counter rule, busy having no animation, and one console action at a time.
@task_item n=7 part=needs
Console actions run the CLI verbs and their result rows are the verb's own output, so the witnessed result and refusal lines are the verbs' human output (refusal line, hint line, verb output rows) as the console shows them.
@task_item n=8 part=needs
The fleet console is governed by no verb-output rule; the console's own view rows (above line, more line, LAST, editing line width, line cut, selection, caption row) are what its frame is measured by.
@task_item n=9 part=needs
Fleet starts keep the TUI boundary: what viola open, viola up and viola revive write to the operator's terminal (stdout data, stderr messages, the up output line order and outcome words, the revive output after the child starts, the run and revive child-started line) and that nothing is written once the child holds the terminal; no interactive prompt or pager.
@task_item n=10 part=needs
The console's refusals (no terminal, a home failing its read rule, a home widened mid-run) as states a witness may reach under a test-owned home.
@task_item n=11 part=needs
R4b-1: the after phase reads each live instance's two newest session-start lines in its own events log (same id, the newer after this boot) and prints words only, never an id's characters; green needs at least one live parent edge among the live instances.
@task_item n=12 part=needs
R4b-2: the after phase reads the names under the home's instances against the board's live names and reads red on a name not live, since the board omits gone instances and its stale items alone undercount; which names count against green (one released or gone before the reboot) is stated at P1.
@task_item n=13 part=needs
The board R4b reads back (viola list as the board: its row order, its stale rows dimmed never deleted, its skip counts, its unwrapped rows) is read, not changed; the R4b verdict line stays one ASCII line of words.
@task_item n=14 part=needs
Any master row the operator's word lets this chunk add (a no key trap rule, a states-by-word or focus rule) states only what the built console already does and joins the fleet console keys or view boundary in the console surface.
@task_standing n=1
convention: each new console witness test reads the frame as ASCII-only words with control characters escaped, colour never the only cue
home: surface-cli · surface
@task_standing n=2
convention: each new console witness test asserts keys and frame lines against the fleet console keys and view rows, never against a key or line those rows do not state
home: surface-console
@task_item n=1 part=not_needed
Surface: web-spa and the rendered-page absences: viola renders no page, and the chunk reaches no web surface, radius or depth tokens.
@task_item n=2 part=not_needed
The self-validation protocol's design checks (squint test, swap test, design from the domain, readback box signature check): they judge a design direction, and this chunk builds no new look.
@task_item n=3 part=not_needed
Brand identity's direction rows (expression level, style direction, rejected style presets, strip-board density): the chunk re-measures behaviour, it sets no style.
@task_item n=4 part=not_needed
viola verify output and refusals, and the trust-record and stamps rows: verification of the CLI is no console action and no fleet start.
@task_item n=5 part=not_needed
The --json documents (revive --json exit-1 codes, exit 21 --json causes, wrapper fault --json detail, link and unlink --json): the console and the fleet starts are measured in their human, terminal form.
@task_item n=6 part=not_needed
viola link and unlink output, viola wait output, and the mcp and hook verbs: none is a console action or a fleet start in this chunk.
@task_item n=7 part=not_needed
Peer reply screening and the log detail codes: the chunk changes no wrapper reply handling and adds no log code.
@task_item n=8 part=not_needed
viola plugin install output and its strict-modes refusal: no plugin install is reached.
