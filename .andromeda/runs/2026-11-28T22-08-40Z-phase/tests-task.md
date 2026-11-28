@task_prose part=chunk
A verification entry over the built fleet console and the fleet starts (open, up, revive): it measures the console against keyboard reach, no keyboard trap, states by word, focus visible, consistent identification and no spinner, and reads the TUI boundary rows against the starts.
It builds only tests that witness what the console already does, driven under the console's own pseudo-terminal with a test-owned home, the test-scoped PATH and fake agents; no product change to the console (each mend is a fork for the operator).
It extends the fleet's R4b rehearsal (the after phase) with two carried items: two session-starts and a live parent edge per instance, and gone counted from the home's instances directory against the board's live names.
It re-verifies the cited rehearsal hand-control line as present, fires no live arm, and clears none of the three gated records.
@task_file n=1 path=scripts/r4-up.sh mark=edits
what: the R4 fleet live-rig script, its rehearsal form and its rehearsal's stand-ins — edits: the after phase (R4b) in its rehearsal form, its green verdict and its gone count
@task_item n=1 part=needs
Console keyboard-only reach: every console action (select, open, focus, send, answer a permission or a plan, last, pause, release, revive, switch, quit) reached by keys alone from the list, measured per mode on the built console under a real PTY.
@task_item n=2 part=needs
No keyboard trap: for each console mode (the list, a confirm, an answer prompt, the editing line, a result shown, a refusal shown, the one-line frame below the 80x24 floor) the keys that leave it and where they land, and whether q and Ctrl-C behave as the rows say in each.
@task_item n=3 part=needs
States by word: wheel, instance state, selection, refusal, result and confirm each carried by a word in the frame, never by colour or position alone; the console draws no colour SGR, and a stale row shown dim must still carry its state word.
@task_item n=4 part=needs
Focus visible: what marks the selected row, and that the mark survives the 80-column cut and a redraw; a key sent after a resize waits for the new size.
@task_item n=5 part=needs
Consistent identification: the label each verb, key and state has across the 79-column key line, the prompts, the board and the help, and where two differ for one thing; help carries no bold or underline.
@task_item n=6 part=needs
No spinner: what the console frame draws while a child action runs, up to the 53.5 s bound, read against the rows; the witness waits on logged events, never on sleeps.
@task_item n=7 part=needs
Fleet starts keep the TUI boundary: what open, up and revive write to the operator's own terminal and what they leave to the spawned terminal, read through the fake foot stand-in and its spawn record, never a real window.
@task_item n=8 part=needs
Console tests read only the console's own frame through the outer PTY; the rendered child screen is never parsed or asserted on, and console terminal restore is read on its own terminal.
@task_item n=9 part=needs
Witness tests assert what the built console already does as literal oracles (human layouts pinned by literal), never a key, mode, label or indicator the console does not have; a rule the console lacks is a fork, not a test.
@task_item n=10 part=needs
R4b-1: the after phase reads each live instance's two newest session-start lines in its own events log (same id, the newer after this boot) and prints words only, never an id's characters; green needs at least one live parent edge among the live instances, v2-12's acceptance unweakened.
@task_item n=11 part=needs
R4b-2: the after phase reads the names under the home's instances directory against the board's live names and reads red on a name not live; it states which names count against green (an instance released or gone before the reboot stands there too).
@task_item n=12 part=needs
Each R4b item built in rehearsal form only, with its own acceptance, control and witness; rig seams rehearse-only, the refusal rehearsal reads the refusal's own effects, and the rig reads no key typed from its own keys word.
@task_item n=13 part=needs
Live readings stay gated: real fleet re-open proven only by the gated live reading R4, real console actions only by v2-15; a live reading is recorded as a reading, never as verification, and R4b's live arm is not fired.
@task_item n=14 part=needs
No real host touched: every test start under a test-owned user home and test-scoped PATH with fake agents, nothing read of the real claude or viola homes or host claude sessions, no real claude, no compositor dispatch.
@task_item n=15 part=needs
Every viola the tests spawn is tied to the test (no untied root spawn, wrappers held in a drop guard), and a stand-in terminal's tree ends through the one shared teardown.
@task_item n=16 part=needs
Watch item: the pre-push coverage merge refusing a truncated fake-agent profile; test children keep LLVM_PROFILE_FILE through env_clear, and a killed test child is uninstrumented.
@task_standing n=1
convention: each new test function is named by the test-function naming rule and placed in a root integration binary prefixed by its surface, OS-gated cases kept in the binary's root file and registered with a reason
home: 2-test-strategy · test-strategy
@task_standing n=2
convention: each new test reuses the one shared copy of each E2E helper, never a copied helper
home: 2-test-strategy · test-strategy
@task_standing n=3
convention: each new test creates its own private home, seeds its own data and uses synthetic fixture text only
home: 7-test-data-fixtures · test-data-fixtures
@task_standing n=4
convention: each new test avoids the anti-patterns: no sleep synchronisation, no retries, no shared mutable state, no process-wide env mutation, literal oracles, no human-reviewed visual check
home: 11-test-anti-patterns-never-do-these
@task_standing n=5
convention: each new test holds the zero-flakiness budget and stays within its kill line and wait bounds
home: 10-quality-gates-coverage-targets · quality-gates-coverage-targets
@task_item n=1 part=not_needed
MCP surfaces (tools list, tool results, stdin line cap, invalid-params fields, fixture tap): the console and the fleet starts reach no MCP tool.
@task_item n=2 part=not_needed
Wrapper channel JSON-RPC errors, link and unlink methods and their event records: the chunk changes no channel and asserts no channel error body.
@task_item n=3 part=not_needed
Hook exec entry points, dialog decision bodies and hook performance budgets: no hook is changed or timed here.
@task_item n=4 part=not_needed
Send confirmation, paste framing and send refusal order: the chunk witnesses that the send key is reached, not how a send is confirmed.
@task_item n=5 part=not_needed
Revive and run start refusal codes and exit codes: the starts are read only for what they write to the operator's terminal.
@task_item n=6 part=not_needed
Fake agent command-line options, receipts and turn scripts as contracts: the chunk uses the fake agent and changes none of it.
@task_item n=7 part=not_needed
Mutation testing runs, verdicts and kill lines: the scope runs no mutation.
@task_item n=8 part=not_needed
Property tests and fuzzing of parser surfaces: no parser is added or changed.
@task_item n=9 part=not_needed
Process log line fields and log event corr values: the chunk adds no log line.
@task_item n=10 part=not_needed
Windows and macOS support, a browser suite, a database and outbound HTTP: absences the chunk does not approach.
