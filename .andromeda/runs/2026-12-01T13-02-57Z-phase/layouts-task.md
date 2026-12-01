@task_prose part=chunk
Turns the launch profile into a declaration the adapter makes behind the agent contract: whether it has model and effort launch flags, their names, and its default pair; the start injects the pair and flags only for an adapter that declares them.
Splits the child's environment strip into two tiers by name only: the adapter's own strip set (Claude's for claude) and viola's floor, the CLAUDE* names every adapter's child loses.
Widens the closed model-word grammar by / and : (lowercase ASCII letters, digits, . - / :, bounded length, no whitespace or control character), crossing onto the child's command line as one argv element.
Keeps the user's own program resolution on run, open and up; only the claude adapter exists, so the declaration and both tiers are built and witnessed on it alone.
@task_file n=1 path=crates/viola-agent mark=edits
what: the agent contract crate, the boundary every adapter stands behind — edits: the launch-profile declaration's shape (launch flags, their names, the default pair, the strip set)
@task_file n=2 path=crates/viola-agent-claude mark=edits
what: the Claude adapter behind the agent contract — edits: Claude's declared model and effort flags, its default pair, its strip names, and the model-word check beside the effort-word check
@task_file n=3 path=src/run mark=edits
what: the shared start used by run, revive and adopt — edits: the default-pair and launch-flag injection and the child's environment strip
@task_item n=1 part=needs
viola run <name> -- claude: the start still carries the model and effort as before on the default path; the child's argv changes only by what the grown model grammar admits.
@task_item n=2 part=needs
viola revive and viola adopt starts, which share the run start: they inject the declared default pair and flags and apply both strip tiers the same way.
@task_item n=3 part=needs
A launch pair after the dashes on run and revive usage: the model and effort words given there are read against the grown grammar.
@task_item n=4 part=needs
viola open <name> and viola up: the terminal argv carries a model word with / or : as one argv element, and the user's own program resolution is kept.
@task_item n=5 part=needs
viola switch <name> --model <MODEL> --effort <EFFORT>: the model word it accepts and records follows the grown grammar; its switched and --json ok output carry the widened word.
@task_item n=6 part=needs
The model-word validator: lowercase ASCII letters, digits, . - / :, a length bound, whitespace and control characters refused; a word outside it is refused as before.
@task_item n=7 part=needs
Every reader of a recorded model word — the launch line of a passed start, the snapshot, config, events, viola list --json document, the MCP list tool's item — reads a word with / or : and an older recorded word reads as before.
@task_item n=8 part=needs
The passed start output of viola run and viola revive, where the launch line shows the model and effort the start carried.
@task_item n=9 part=needs
The environment strip: the adapter's own strip set plus viola's CLAUDE* floor, by name only, so no child inherits the parent session's identity; no env var is read as configuration.
@task_item n=10 part=needs
The default pair (opus, medium) moves behind the adapter's declaration; an adapter declaring no flags gets no model or effort flag injected.
@task_item n=11 part=needs
No new verb, no new config key, no new global flag: the CLI verb set and its --help verb groups and per-verb usage stay as they are.
@task_item n=12 part=needs
Refusals of a malformed model word on run, revive, open, up and switch keep their refusal line form, hint and exit code; the hint names no path and quotes no text.
@task_item n=13 part=needs
--json on every data verb: a widened model word in a --json document is one string field, escaped as any other.
@task_standing n=1
convention: human output is a contract — any line a new or changed start, switch or listing prints keeps its fixed form, field separators and word column
home: surface-cli
@task_standing n=2
convention: every refusal cause carries a hint as the last stderr line, naming the next verb and never quoting the text or naming a path
home: surface-cli
@task_item n=1 part=not_needed
The web surface: viola renders no page, and this chunk adds none.
@task_item n=2 part=not_needed
Send, readback mirror and readback vocabulary rows: the chunk changes no prompt delivery or its read back.
@task_item n=3 part=not_needed
viola wait, viola last and viola answer output and the dialog attention rows: no turn, message or dialog behaviour changes.
@task_item n=4 part=not_needed
viola link and unlink output and the LINKS block: no link behaviour changes.
@task_item n=5 part=not_needed
viola verify output and refusals, and viola plugin install output: neither the verify fixture nor the plugin install is touched.
@task_item n=6 part=not_needed
Wheel verb output (pause, release) and the handoff verbs: no wheel or handoff behaviour changes.
@task_item n=7 part=not_needed
CLI token rendering, SGR styling, colour depth and spacing rows: no styling changes.
@task_item n=8 part=not_needed
Frame verb exit-21 hints and the exit-21 --json detail rows: no endpoint, socket or wrapper reachability behaviour changes.
