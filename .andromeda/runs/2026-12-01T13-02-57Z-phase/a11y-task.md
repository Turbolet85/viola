@task_prose part=chunk
Makes the agent launch profile a declaration on the agent contract: whether an adapter has model and effort launch flags, their names, and its default pair; the start injects them only for an adapter that declares them.
Splits the child's environment strip into two name-only tiers: the adapter's own strip set (Claude's for claude) and viola's floor of CLAUDE* names every adapter's child loses.
Widens the closed model-word grammar by / and : (lowercase ASCII letters, digits, . - / :, length-bounded, no whitespace or control character), crossing to the child's command line as one argv element.
Keeps the user's own program resolution on run, open and up; only the claude adapter exists, adds no verb, config key or env var, and leaves the default claude argv as it is.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate — edits: the launch-profile declaration's shape (model and effort flags, default pair, strip set)
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter — edits: Claude's declared model and effort flags, its default pair and its strip names, and the model-word check beside the effort-word check
@task_file n=3 path=src/run/launch.rs mark=edits
what: the start shared by run, revive and adopt — edits: the injection of the default pair and launch flags, and the child's argv
@task_file n=4 path=src/run/env.rs mark=edits
what: the child's environment strip — edits: the adapter strip tier and the CLAUDE* floor
@task_item n=1 part=needs
The model word as a validated input: a value outside the widened grammar (whitespace, control character, uppercase, over-length) is refused before any start, as a CLI usage refusal with exit 2 and its unable line, reason code and hint.
@task_item n=2 part=needs
The refusal of a bad model word under --json: one clean failure document with its code word, no hint and no bare error text.
@task_item n=3 part=needs
Every reader that prints a recorded model word — the launch line, snapshot, config, events, list --json, the MCP list item and switch — prints the widened word as the parsed argument, with no C0/C1 control character reaching CLI output unescaped.
@task_item n=4 part=needs
The model word crosses onto the child's command line and open's terminal argv as one argv element, never through a shell, so / and : carry no path or shell meaning.
@task_item n=5 part=needs
An older recorded launch line or config value still reads under the grown grammar; a reader meeting it neither fails nor prints a bare error.
@task_item n=6 part=needs
The environment strip removes names only, so no child inherits the parent session's identity, and no strip change makes the child print viola bytes or diagnostics to the terminal it owns.
@task_item n=7 part=needs
Run, open and up keep the user's own program resolution; a strip that broke it would surface as a start refusal, which must keep its unable/hint layout and exit code.
@task_item n=8 part=needs
No new verb, so the --help usage line and served-verb list stay as they are; no new config key or env var read as configuration.
@task_item n=9 part=needs
Any fixed refusal or hint string the model-word refusal adds comes from design and is pinned by literal in a test, one hint per code, the hint naming no release.
@task_item n=10 part=needs
thiserror messages for the model-word or declaration errors interpolate nothing; the rejected word reaches output only through the escaped detail path.
@task_item n=11 part=needs
New tests of the declaration, the two strip tiers and the widened grammar run inside the existing test suites as nextest failures, with no skips and no retries.
@task_standing n=1
convention: each new a11y-relevant assertion lives inside the existing test suites and fails as a nextest failure, with no separate a11y driver or artifact
home: bootstrap-phases-derive-for-route-setup-project · 9-ci-integration
@task_standing n=2
convention: each new fixed CLI string is pinned by its literal in a test
home: 8-cognitive-accessibility · cognitive-accessibility
@task_standing n=3
convention: each new refusal ends with a hint beside its reason code, its failure word never coloured
home: 11-a11y-anti-patterns-never-do-these
@task_standing n=4
convention: each new test is deterministic, with zero flakiness and no retry
home: 10-slo-invariants-a11y-budgets
@task_item n=1 part=not_needed
The list board's colour, SGR, dim, bold, amber and truncation rules: the chunk changes no board layout or colouring.
@task_item n=2 part=not_needed
Keyboard navigation and the fleet console's editing line, key labels and gutter mark: the chunk adds no interactive input.
@task_item n=3 part=not_needed
The wheel, human keystrokes and focus, mouse and resize handling of the TUI passthrough: who holds the wheel is untouched.
@task_item n=4 part=not_needed
Dialog hold, wait, window, reap and open live-wait time bounds and the compositor read deadline: no time bound changes.
@task_item n=5 part=not_needed
Link and unlink, plugin install and revive --list outputs and their exit codes: none of those verbs changes.
@task_item n=6 part=not_needed
Socket-directory, strict-modes and server-verify refusals on frame verbs, hook calls and MCP frame tools: the chunk adds no frame path.
@task_item n=7 part=not_needed
Manual Orca and keyboard passes and their screen-reader setups: they gate nothing and the chunk adds no surface to them.
@task_item n=8 part=not_needed
Absences of a web, graphical or touch frontend and of internationalization, and the WCAG and compliance-claim decisions: nothing here changes them.
