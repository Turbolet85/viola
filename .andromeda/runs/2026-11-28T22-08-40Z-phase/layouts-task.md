@task_prose part=chunk
A verification entry over the built fleet console (viola console) and the fleet starts (viola open, viola up, viola revive), measured against SC 2.1.1, 2.1.2, 1.4.1, 2.4.7, 3.2.4 and the clauses no spinner and fleet starts keep the TUI boundary.
It builds tests that witness what the console already does, driven under its own pseudo-terminal, a test-owned home, the test-scoped PATH and fake agents only.
It re-measures, per console mode, key reach, every key that leaves a mode, state words, the selection mark, labels across key line, prompts, board and help, and what is drawn while a child action runs.
It changes the R4b after phase in its rehearsal form only: two session-starts and a parent edge (R4b-1), and gone read from the home's instances against the board's live names (R4b-2).
No product change to the console and no master row is built without the operator's word: each such mend is his fork.
@task_file n=1 path=scripts/r4-up.sh mark=edits
what: the R4 fleet rig script, its R4b after-phase check of the live fleet after a reboot, in its rehearsal form — edits: the after phase (rehearsal form) and its rehearsal's stand-ins
@task_file n=2 path=tests/tui_console.rs mark=edits
what: the fleet console's tests, viola console under an outer PTY in a test-owned home, verdicts read from the console's records — edits: new witness cases per console mode
@task_item n=1 part=needs
Keyboard reach (SC 2.1.1): every console action — select, open, focus, send, answer a permission or a plan, last, pause, release, revive, switch, quit — reachable by keys alone from the list, measured per mode.
@task_item n=2 part=needs
No keyboard trap (SC 2.1.2): for every console mode (the list, a confirm, an answer prompt, the editing line, a result shown, a refusal shown, the one-line frame below the floor) every key that leaves it and where it lands, and whether q and Ctrl-C behave as the rows say in each.
@task_item n=3 part=needs
No master row states a no-key-trap rule for the console; a new rule row is the operator's fork, its conservative arm stating only what the built console already does.
@task_item n=4 part=needs
The console's editing line for send, switch and open: Enter hands the line to the verb, Escape cancels and runs nothing.
@task_item n=5 part=needs
States by word (SC 1.4.1): every state the frame conveys — wheel, instance state, selection, refusal, result, confirm — carried by a word, never by colour or position alone; the console draws no colour.
@task_item n=6 part=needs
Focus visible (SC 2.4.7): what marks the selected row (a gutter mark on the selected row alone), and whether it survives the 80-column cut and a redraw.
@task_item n=7 part=needs
The console frame floor of 80x24 and the one-line frame drawn below it, as a mode the trap and reach measures cover.
@task_item n=8 part=needs
The console's redraw on a change, a resize or a key that moves the selection or opens a prompt, as the condition under which the selection mark must survive.
@task_item n=9 part=needs
Consistent identification (SC 3.2.4): every label a verb, a key or a state has across the 79-column key line, the prompts, the fleet board and the help, and where two differ for one thing.
@task_item n=10 part=needs
The console key line whole within 80 columns, as the surface whose labels the identification measure reads.
@task_item n=11 part=needs
No spinner: what the console draws while a child action runs, up to the 53.5 s bound, read against the no-spinner, single progress pattern and no progress glyph rules.
@task_item n=12 part=needs
Fleet starts keep the TUI boundary: the rows defining the TUI boundary read against open, up and revive — what each writes to the operator's terminal and what it leaves to the spawned terminal (window placement, passed start output, one plain line per instance from up).
@task_item n=13 part=needs
R4b-1 (a changed check): R4b also reads each live instance's two newest session-start lines in its own events log — the same id, the newer one after this boot — and prints words only, never an id's characters; green needs at least one live parent edge among the live instances, the acceptance unweakened.
@task_item n=14 part=needs
R4b-2 (a changed check): R4b reads the names under the home's instances against the board's live names instead of counting the board's stale items (the board omits gone instances), reads red on a name not live, and states which of them count against green (an instance released or gone before the reboot stands there too).
@task_item n=15 part=needs
R4b changes are built in the rehearsal form only: the live arm stays un-fired, and nothing of the operator's real home is read.
@task_item n=16 part=needs
Every test start runs under a test-owned home and the test-scoped PATH with fake agents only: no live start, no window opened, moved, focused or closed, no compositor dispatch beyond a named read-only query, no key to a real terminal, no real claude, nothing sent to a real instance.
@task_item n=17 part=needs
The console's verdicts are read from its codes-only role records, its exit and the terminal's line mode, never from the screen it draws.
@task_item n=18 part=needs
A product change found as a mend (a new key, a new mode, a mode's changed exit, a reworded label, a changed line, an indicator while an action runs) is not built here: each is the operator's fork, priced in founder-forks.md.
@task_item n=19 part=needs
The claim: which capability, if any, the entry claims, and which clauses need a live reading at the operator's host (gated then), stated at P4 / P5 from the pool, none free-typed.
@task_standing n=1
convention: a console test drives the built console under an outer PTY in a home the test owns, and reads its verdict from the console's records and the verbs it runs, never from the screen
home: surface-console
@task_standing n=2
convention: state is always a printed word and colour only a second cue beside it, for every new line or check the chunk asserts
home: surface-cli
@task_item n=1 part=not_needed
The viola mcp tools and tool results contracts: the MCP server has no human surface and the chunk measures none of it.
@task_item n=2 part=not_needed
viola verify output and refusal contracts: the chunk starts no verify of its own and measures none of its lines.
@task_item n=3 part=not_needed
viola link / unlink output and the board's links block: no link is made or measured.
@task_item n=4 part=not_needed
viola send output, the readback mirror, send refusals and send json contracts: the console's send is measured for its key reach and exit, not its result wording.
@task_item n=5 part=not_needed
The exit-21 json detail rows and the frame verb exit-21 hints: no refusal cause is added or reworded.
@task_item n=6 part=not_needed
viola plugin install contracts: the chunk does not reach the plugin install.
@task_item n=7 part=not_needed
viola revive --json error codes, the revive --list rows and the start refusals shared with run: the boundary measure reads what a start writes to the terminals, not its refusal documents.
@task_item n=8 part=not_needed
CLI token rendering for spacing, radius and motion tokens: the console draws no colour and no token is added.
@task_item n=9 part=not_needed
The web surface absence: viola renders no page and the chunk has none.
@task_item n=10 part=not_needed
CLI exit codes, the internal-error output and the --json one-document rule: no verb's exit or document changes.
