@task_prose part=chunk
Turns the launch profile into a declaration of the adapter behind the agent contract: whether it has model and effort launch flags, their names, and its default pair; the start injects the pair and the flags only for an adapter that declares them.
Splits the child's environment strip into two tiers by name only: the adapter's own strip set (Claude's for claude) and viola's own CLAUDE-name floor that every adapter's child loses.
Grows the closed model word grammar by `/` and `:` (lowercase letters, digits, `.`, `-`, `/`, `:`, bounded length, no whitespace or control character), crossing onto the child's command line as one argv element.
Keeps the user's own program resolution on run, open and up; only the claude adapter exists, so the declaration and both tiers are built and witnessed on that one adapter.
@task_file n=1 path=crates/viola-agent mark=edits
what: the agent adapter contract crate, the one contract every driven agent sits behind — edits: the shape of the launch profile declaration (launch flags present or absent, their names, the default pair, the adapter's strip set)
@task_file n=2 path=crates/viola-agent-claude mark=edits
what: the Claude adapter crate holding Claude-specific shapes and the Claude flag literals — edits: Claude's declared model and effort flags, its default pair, its strip names, and the model word check beside the effort word check
@task_file n=3 path=src/run mark=edits
what: the start shared by run, revive and adopt, which builds the child's argv and environment and spawns the child — edits: where the launch pair and flags are injected and where the environment strip is applied
@task_file n=4 path=crates/viola-core
what: the core domain crate of shared newtypes and normalised events, the possible home of the model word validator and the recorded model word read by the launch event, snapshot, config and list
@task_item n=1 part=needs
The launch profile as a declaration on the agent adapter contract: model and effort flags present or absent with their names, and a compiled default pair (opus, medium); the start injects the pair and the flags only when the adapter declares them.
@task_item n=2 part=needs
The launch pair on the child's command line: a claude start carries its model and effort exactly as before on the default path; revive still hands the recorded pair; the pair is handed, never verified.
@task_item n=3 part=needs
Claude flag literals and Claude-specific shapes stay in the Claude adapter crate; the contract crate carries only the adapter-neutral declaration.
@task_item n=4 part=needs
Crate dependency direction: the agent contract crate depends on viola-core alone among viola crates; the Claude adapter crate does no file I/O; viola-core depends on no viola crate.
@task_item n=5 part=needs
The child environment strip in two tiers, read by name only and never by value: the adapter's own strip set, and viola's floor of CLAUDE-prefixed names stripped for every adapter so no child inherits the parent session's identity (the R8 identity floor).
@task_item n=6 part=needs
The claude_env_keep config value and the claude child's process-start line fields env_kept and env_stripped_known, which report what the strip kept and removed, by name.
@task_item n=7 part=needs
The variables viola sets on the wrapped child (PATH, VIOLA_BIN, VIOLA_DIR, VIOLA_NAME) stay as they are under the new strip.
@task_item n=8 part=needs
The model word format: the closed grammar widened by `/` and `:`, bounded in length, refusing whitespace and control characters (refused, never stripped), validated through a nutype newtype whose validation errors stay out of the crate error enum.
@task_item n=9 part=needs
The model word crosses onto the child's argv, and onto open's terminal argv, as one argv element: no shell, a closed argv for the terminal spawn.
@task_item n=10 part=needs
Every reader of a recorded model word under the grown grammar: the launch event data, the instance snapshot launch field, the config default_model, the list payload item model on CLI list --json and MCP list, and switch's model in place.
@task_item n=11 part=needs
Older recorded launch lines and config values under the grown grammar: own formats read versioned-tolerant, a bad config value falls back to the default, an unparseable external value becomes unknown.
@task_item n=12 part=needs
viola resolves the child program itself on run, open and up, with the user's own resolution kept; revive resolves from its own PATH; hooks and MCP never search PATH.
@task_item n=13 part=needs
The CLI arguments run --model, run --effort, and --agent on run, open and hook, with claude the only accepted agent.
@task_item n=14 part=needs
No new verb, no new config key, no environment variable read as configuration; config keys stay equal to the config schema.
@task_item n=15 part=needs
The start order: the child is spawned last, after the argv and environment are built.
@task_item n=16 part=needs
The clauses that need a second adapter (a non-Claude adapter passing the user's arguments with no Claude flag, an ANTIGRAVITY strip) are not built here; a second agent arrives later as a sibling crate.
@task_standing n=1
convention: tests run against the fake agent on ubuntu, never a live claude in CI; fake-agent seams are test seams, not configuration
home: ci-cd-approach · occupied-resources
@task_standing n=2
convention: each new test runs in its own isolated viola home, cleaned by its owner
home: established-decisions
@task_standing n=3
convention: a test gated on the OS names its reason
home: cross-cutting-patterns
@task_standing n=4
convention: home-level process log lines hold codes only, content only in the instance detail file
home: occupied-resources
@task_standing n=5
convention: new code meets formatting and clippy with warnings denied, no print macros, and the coverage floors
home: build-system · ci-cd-approach
@task_standing n=6
convention: insta snapshots run in check mode only
home: project-directory-structure
@task_item n=1 part=not_needed
The wheel, its claims, release and human take: the chunk changes no wheel state or rule.
@task_item n=2 part=not_needed
Send, paste, typed text normalisation, confirmation windows and readiness gate rows: no send path changes.
@task_item n=3 part=not_needed
Dialog hold, hook tiers, the hook-to-kind map and hook exit codes: hook delivery is untouched.
@task_item n=4 part=not_needed
Channel framing, protocol versioning, fault codes and peer admission: no channel method or frame changes.
@task_item n=5 part=not_needed
Links, lineage and up's parent ordering: no link or lineage behaviour changes.
@task_item n=6 part=not_needed
Verify, its probes, ledger stamps, trust records and recorded fixtures: no capability ledger row or probe is added.
@task_item n=7 part=not_needed
Pinned binary copies, plugin install and the marketplace tree: the start's pinning is not touched.
@task_item n=8 part=not_needed
Fuzz workspace, release tooling, dist and mutation-testing rows: no such job or tool changes.
@task_item n=9 part=not_needed
Socket directory checks, endpoint naming and strict-modes rules: no endpoint or file mode changes.
