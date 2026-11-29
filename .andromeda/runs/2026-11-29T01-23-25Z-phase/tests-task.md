@task_prose part=chunk
Builds two of the operator's answers in the fleet console and viola up, over the fakes only, claiming no capability.
F2: below the console's 80x24 frame floor only q, Ctrl-C and a resize act; every other key is read and dropped, and an open prompt is kept and drawn again once the frame fits.
F8: a named viola up takes any gone instance whatever its heartbeat; the unnamed viola up after a reboot stays exactly as it is; a name the scan does not hold still reads not-taken.
F7 builds no code: R4b's live arm already runs one viola up --dry-run --json after its grant refusal; it stays unfired, and its rehearsal and grant-refusal probe are re-run green.
@task_file n=1 path=src/console/mod.rs mark=edits
what: the fleet console's state and run loop, its key dispatch and the prompt mode it keeps across a resize — edits: the key dispatch below the floor (State::press_read and press), the loop's size read ahead of the press in run
@task_file n=2 path=src/cmd/up.rs mark=edits
what: the viola up verb, its selection of the gone instances it takes — edits: pick, its named arm (called by select)
@task_file n=3 path=tests/tui_console.rs mark=edits
what: the console's PTY integration cases driven through an outer PTY over fake agents — edits: console_revive_reaches_an_ended_instance (drops its back-dated heartbeat), console_scroll_follows_the_selection (runs at 80x5, below the floor, with j and k), the new floor-key cases
@task_file n=4 path=tests/cli_up.rs mark=edits
what: the viola up CLI subprocess cases — edits: up_leaves_out_an_instance_ended_on_purpose_or_this_boot (its named half, and its unnamed half pinning the unnamed rule)
@task_file n=5 path=scripts/r4-up.sh mark=re-reads
what: the R4b live rig's after arm, its rehearsal and its grant-refusal probe, re-run green with the live arm built and not fired
@task_item n=1 part=needs
The console frame floor: below 80x24 the console acts only on q, Ctrl-C and a resize; every other key, including selection moves such as j and k and the action keys, is read and dropped.
@task_item n=2 part=needs
An open prompt (a confirm, the answer prompt, the editing line with its typed text) is kept across the stretch below the floor and drawn again as it was once the frame fits; a resize back above the floor redraws it.
@task_item n=3 part=needs
The floor check is made on the size the loop reads ahead of each press, so a key after a resize is judged against the new size; PTY test keys are given only once the previous screen stands and a key after a resize waits for the new size.
@task_item n=4 part=needs
The up selection rule changes: a named viola up <name> takes any gone instance whatever its heartbeat, including one ended on purpose or ended this boot.
@task_item n=5 part=needs
The unnamed viola up after a reboot is unchanged (a heartbeat before the boot and no end after the newest start), and a case pins it leaving out an instance ended this boot.
@task_item n=6 part=needs
The viola up outcome not-taken: a name the scan does not hold still reads not-taken; the named arm no longer yields not-taken for a gone instance with a fresh heartbeat.
@task_item n=7 part=needs
The console's v action on a gone row ended this boot now revives it, through the viola up <name> --json call the console action makes; the revive PTY case drops its back-dated heartbeat.
@task_item n=8 part=needs
Revive resumes the newest logged session id whatever the log's end, so an instance revived after its own session-end comes back through the named up.
@task_item n=9 part=needs
The existing console scroll case at 80x5 sits below the floor and moved the selection with j and k, which F2 now drops: it must be reworked so it still proves scrolling follows the selection.
@task_item n=10 part=needs
The existing CLI up case asserting a named instance killed this boot reads not-taken becomes false under F8 and is rewritten to the new named rule.
@task_item n=11 part=needs
viola up's --json document and exit codes carry the taken and not-taken outcomes the CLI cases assert, pinned by literal asserts.
@task_item n=12 part=needs
R4b's after arm: its grant refusal stays its first act and its one dry run counts gone over the home it reads; the live arm is not fired, and its rehearsal and grant-refusal probe are re-run and stay green.
@task_item n=13 part=needs
Every test start runs under a test-owned home and the test-scoped PATH against fake agents only; no real claude, nothing read of the real ~/.claude* or ~/.viola, no key to a real terminal.
@task_item n=14 part=needs
No live start, no window opened, moved, focused or closed, nothing dispatched to the compositor, no live arm of any rig script and no mutation run.
@task_item n=15 part=needs
Claims no capability: real console actions stay proven only by the gated live reading v2-15, which is not cleared or re-worded here.
@task_item n=16 part=needs
The pre-push coverage merge watch (a truncated fake-agent profile refused as a corrupt file header) is read at this chunk's pre-push, with child viola processes counted in coverage.
@task_standing n=1
convention: each new test function is named by the test-naming rule
home: 2-test-strategy
@task_standing n=2
convention: no new test retries or sleep synchronisation; test waits key on logged events or records
home: 2-test-strategy
@task_standing n=3
convention: each new test creates its own private home and runs the fake agent on a test-scoped PATH
home: test-data-fixtures · 7-test-data-fixtures
@task_standing n=4
convention: each root test that spawns viola ties it in a drop guard and drops inherited session environment, keeping LLVM_PROFILE_FILE
home: integration-test-strategy
@task_standing n=5
convention: test oracles written as literals, asserting public observable behaviour, never by Debug string
home: 11-test-anti-patterns-never-do-these
@task_standing n=6
convention: on-disk product state in a new case is produced by viola itself, never hand-written
home: test-data-fixtures
@task_item n=1 part=not_needed
The MCP server, its tools, tools/list, invalid-params fields and tool results: the chunk changes no MCP surface.
@task_item n=2 part=not_needed
The wrapper channel's JSON-RPC errors, link and unlink methods and the channel fault and reply screens: untouched.
@task_item n=3 part=not_needed
viola send, its confirmation, paste framing and refusals, and viola wait and last: not reached.
@task_item n=4 part=not_needed
Hook dialogs, hook decision bodies, hook deadlines and their perf budgets: the chunk changes no hook.
@task_item n=5 part=not_needed
viola verify, ledger stamps and recorded CLI-version fixtures and their recording and scrub refusals: not touched.
@task_item n=6 part=not_needed
The harness session record, boot readiness, cleanup document, status document and supervisor contracts: the chunk adds no harness surface.
@task_item n=7 part=not_needed
The fake agent's command-line options, receipts and turn scripts as contracts: the chunk adds no fake-agent option.
@task_item n=8 part=not_needed
Fuzz targets, corpora and property-test generators: no parser changes.
@task_item n=9 part=not_needed
CI workflow artifacts, action pinning, workflow permissions and the weekly advisory scan: no workflow changes.
@task_item n=10 part=not_needed
Live readings of real window placement, raise, re-open and adopt (R2, R3, R4, R5): none is fired or cleared here.
@task_item n=11 part=not_needed
Windows and macOS support, a database, outbound HTTP and a browser suite: absent and not reached.
