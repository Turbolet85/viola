@task_prose part=chunk
Makes the launch profile a declaration of the adapter behind the agent contract: whether it has model and effort launch flags, their names, and its default pair (opus, medium for claude); the start injects the pair and the flags only for an adapter that declares them.
Splits the child's environment strip into two tiers by name only: the adapter's own strip set, and viola's floor of CLAUDE* names every adapter's child loses so no child inherits the parent session's identity.
Grows the closed model grammar by / and : (lowercase ASCII letters, digits, . - / :, bounded length, no whitespace or control character), a word that crosses onto the child's command line as one argv element.
Keeps the user's own program resolution on run, open and up; adds no verb, no config key, no env var read as configuration, and no change to the claude child's argv on the default path beyond what the grown grammar admits.
Only the claude adapter exists, so the declaration and the two tiers are built and witnessed on that one adapter.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate, the Agent seam every adapter stands behind — edits: the launch profile declaration's shape (model and effort flags, their names, the default pair, the adapter's strip set)
@task_file n=2 path=crates/viola-agent-claude/src/lib.rs mark=edits
what: the Claude adapter crate's declared launch values — edits: the model flag, the effort flag, the effort levels, the default pair, Claude's own strip names
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter behind the agent contract — edits: its launch profile declaration, launch args and effort-word check
@task_file n=4 path=crates/viola-core/src/lib.rs mark=edits
what: the shared core vocabulary — edits: the model-word validator, its grammar and length bound
@task_file n=5 path=src/run/mod.rs mark=edits
what: the start shared by run, revive and adopt — edits: where the default pair and launch flags are injected into the child's argv, and the stripped and kept names it records
@task_file n=6 path=src/run/env.rs mark=edits
what: the child's environment strip — edits: the CLAUDE* name shape, the adapter's strip set against viola's floor
@task_file n=7 path=src/run/launch.rs mark=edits
what: the launch line and launch defaults of a start — edits: the reading of a recorded model word and default pair, the pair-after-dashes refusal
@task_file n=8 path=src/cmd/run.rs mark=edits
what: the run verb — edits: the model and effort word parsers and their usage error lines, the strip handed to the child
@task_file n=9 path=src/cmd/open.rs mark=edits
what: the open verb — edits: the terminal argv carrying the model and effort to a new window, the program resolution kept
@task_file n=10 path=src/cmd/up.rs mark=edits
what: the up verb — edits: the argv it opens each session with, the program resolution kept
@task_file n=11 path=src/run/switch.rs mark=edits
what: the model and effort switch of a running session — edits: its model-word check and effort-level check
@task_file n=12 path=src/cmd/revive.rs mark=edits
what: the revive verb — edits: the reading of a recorded model word and effort level from a logged session
@task_file n=13 path=crates/viola-state/src/board.rs mark=edits
what: the board read behind viola list and list --json — edits: the reading of a recorded model word for a row
@task_item n=1 part=needs
The model word as a value on the CLI: the grown grammar admits / and : and stays lowercase ASCII with no whitespace or control character, so every human line and --json document that carries a recorded model word stays ASCII-only and one token.
@task_item n=2 part=needs
The usage error for a refused model word on run, open and up (exit 2, one stderr error line) changes its stated grammar to the grown set and bound; it names the rule, never quotes the typed word, and carries no internals.
@task_item n=3 part=needs
The refused effort word keeps its one fixed usage line and its five levels, now read from the adapter's declaration rather than a fixed list.
@task_item n=4 part=needs
viola run and revive start: the child's argv on the default path still carries the model and the effort as before (claude start, opus and medium when none given); nothing new prints while wrapped, and the child-started output and start refusals stay as they are.
@task_item n=5 part=needs
Start refusals and any new refusal about the program or the environment strip show no path or pid, and never print a stripped name's value; the strip is recorded by names only.
@task_item n=6 part=needs
viola list board and list --json: a model word with / or : in a row is shown as recorded, escaped under the control-character rule, never wrapping the line and never widening a fixed column beyond its rule; an older recorded word reads as before.
@task_item n=7 part=needs
viola revive output --list and --list --json, and the revive --json refusal codes: a logged session's model word under the grown grammar reads back and lists as one field, an older one unchanged.
@task_item n=8 part=needs
viola up output and its outcome words and dry-run lines: the argv up would open each session with carries the model word as one element and the user's own program resolution; no new outcome word.
@task_item n=9 part=needs
The flat verb set and the help output's verb groups stay as they are: no new verb, no new flag beyond those run, open and up already carry.
@task_item n=10 part=needs
The hook verb and the mcp verb stay silent on stdout and stderr as their contracts say; the strip and the declaration add no output line to either.
@task_item n=11 part=needs
The CLI exit codes 0, 1 and 2 keep their meanings for run, open, up and revive under the declaration; a model word refused by the grown grammar is a usage error, not a refusal of the start.
@task_item n=12 part=needs
Data on stdout and messages on stderr: any new message the declaration or the strip may print (a refused model word, a refused start) goes to stderr in the fixed refusal or error-line form.
@task_item n=13 part=needs
The model switch of a running session takes the grown model word and confirms it only once the child has it, never announcing success before confirmation.
@task_standing n=1
convention: every new human-mode line, refusal or usage error stays ASCII-only, escapes control characters, prints no hint for faults or unknown, and names no internals, path or pid
home: surface-cli · surface
@task_standing n=2
convention: every new or changed --json field or document is one stdout document, clean on failure, with no hint line under it
home: surface-cli · surface
@task_standing n=3
convention: colour only as a second cue and plain output modes for any new line: no new colour, glyph, spinner or status dot
home: anti-patterns-never-do-these
@task_item n=1 part=not_needed
The brand identity's strip-bay rows (flight-progress strip fields, readback box, cocked dialog strip, pause and release as control transfer): the chunk changes no session display, only what the start launches with.
@task_item n=2 part=not_needed
The colour palette, typography, spacing, depth and border radius rows: the chunk adds no colour token, type weight or column spacing.
@task_item n=3 part=not_needed
The send readback and viola send mirror rows, refusal hints for not-delivered sends, and peer reply screening: the chunk touches no send path.
@task_item n=4 part=not_needed
viola link and unlink output and their --json documents: no link or pair changes.
@task_item n=5 part=not_needed
viola focus exit-1 codes, placement words and focus refusals: window placement is not reached.
@task_item n=6 part=not_needed
viola verify output and verify refusals (step lines, stamps, fixtures, browser-tools line), and the run and revive automatic-verify line: the chunk does not change the verify run or its stamps.
@task_item n=7 part=not_needed
viola wait output and viola last output: no event or message form changes.
@task_item n=8 part=not_needed
The fleet console surface (keys, view, console refusals, console actions): the console gains no action and shows no launch value.
@task_item n=9 part=not_needed
The wrapper fault --json detail codes and the exit 21 causes and their --json causes: the chunk changes no wrapper fault or instance-unreachable cause.
@task_item n=10 part=not_needed
The web page surface and the rendered-page absence: viola renders no page.
@task_item n=11 part=not_needed
The self-validation protocol's squint, swap and readback-box signature checks: they judge display design, which the chunk does not change.
