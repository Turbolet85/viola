@task_prose part=chunk
Makes the launch profile a declaration of the adapter behind the agent contract: whether it has model and effort launch flags, their names, and its default pair; the start injects the pair and the flags only for an adapter that declares them.
Splits the child environment strip into two tiers by name only: the adapter's own strip set (Claude's for claude) and viola's CLAUDE* identity floor that every adapter's child loses.
Widens the closed model-word grammar by `/` and `:` (lowercase ASCII letters, digits, `.`, `-`, `/`, `:`, bounded length, no whitespace or control character), the word crossing onto the child's command line as one argv element.
Keeps the user's own program resolution on run, open and up; only the claude adapter exists, so the declaration and both tiers are built and witnessed on it alone.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate, the Agent seam every adapter implements — edits: the launch profile declaration's shape (model and effort flag presence and names, default pair, the adapter's strip set)
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the claude adapter behind the agent contract — edits: Claude's declared model and effort flags, its default pair (opus, medium) and its strip names
@task_file n=3 path=crates/viola-agent-claude/src/lib.rs mark=edits
what: the claude adapter crate, home of the effort-word check and a candidate home of the model-word validator — edits: the closed model-word grammar
@task_file n=4 path=crates/viola-core/src/lib.rs mark=edits
what: the shared core crate, the other candidate home of the model-word validator and its length bound
@task_file n=5 path=src/run/launch.rs mark=edits
what: the start shared by run, revive and adopt that builds the claude child's argv — edits: injection of the default pair and launch flags from the adapter's declaration
@task_file n=6 path=src/run/env.rs mark=edits
what: the child environment strip of the start — edits: the strip split into the adapter's strip set and viola's CLAUDE* floor, by name only
@task_file n=7 path=src/cmd/open.rs mark=edits
what: the open verb that places a model word on a terminal's argv and resolves the child program
@task_file n=8 path=src/cmd/up.rs mark=edits
what: the up verb that builds a fleet start's argv and resolves the child program
@task_item n=1 part=needs
The launch profile declaration on the agent contract: an adapter declares whether it has model and effort launch flags, their names and its default pair, and the start injects the pair and flags only for an adapter that declares them; a test proves a declaring adapter gets them.
@task_item n=2 part=needs
The claude child's argv on the default path is unchanged: a claude start carries its model and effort as before, proved on the live child's argv as read from its cmdline, not from viola's own record.
@task_item n=3 part=needs
The child environment strip in two tiers by name: the adapter's own strip set and viola's CLAUDE* floor for every adapter's child, so no child inherits the parent session's identity; values never read or logged.
@task_item n=4 part=needs
The identity floor and strip are proved against a literal copy of the guarded names, and the strip's control oracle keeps every guarded name; a remove-the-guard witness shows a dropped name turns a test red.
@task_item n=5 part=needs
The process-start record of the claude child keeps its env_kept, env_stripped_known and env_stripped_count fields true to the new two-tier strip.
@task_item n=6 part=needs
The closed model-word grammar widened by `/` and `:`: lowercase ASCII letters, digits, `.`, `-`, `/`, `:`, a length bound, no whitespace or control character; refusals of every other byte and of an over-long word asserted by literal case tables.
@task_item n=7 part=needs
The model-word parser is a parser surface: property tests (and fuzz where the plan's parser rule reaches it) over the widened grammar, with committed seeds.
@task_item n=8 part=needs
A model word holding `/` or `:` crosses onto the child's command line and open's terminal argv as exactly one argv element, never split or shell-interpreted.
@task_item n=9 part=needs
Every reader of a recorded model word (launch line, instance snapshot, config value, events, list --json item, MCP list item, switch) accepts the grown grammar and an older recorded value reads as before; a bad config value still falls back to its default.
@task_item n=10 part=needs
Human-mode and log output of a model word: control characters escaped and no secret carried, the word a code-like field and never a path.
@task_item n=11 part=needs
The user's own program resolution kept on run, open and up: the child program found on the inherited PATH as today, held by the census of inherited-PATH reads; the strip must not break it.
@task_item n=12 part=needs
Only the claude adapter exists: --agent claude alone is accepted on run, open and hook; the clauses needing a second adapter (no Claude flag for a non-Claude adapter, the ANTIGRAVITY_* strip) are not witnessed here.
@task_item n=13 part=needs
No new verb, no new config key and no environment variable read as configuration; the CLI argument and help surfaces stay as they are.
@task_item n=14 part=needs
Tests reach the child through the fake agent serving the claude boundary, configured by argv alone, on a test-scoped PATH; its receipt (argv, env) is what a test reads of the child.
@task_item n=15 part=needs
Test-started viola drops inherited session variables (env cleared, LLVM_PROFILE_FILE re-added) so the strip is measured, not the test host's environment.
@task_standing n=1
convention: each new test is named by the plan's test function naming rule and runs under nextest
home: 2-test-strategy
@task_standing n=2
convention: each new unit test is inline beside its unit, table-driven cases in rstest
home: 2-test-strategy
@task_standing n=3
convention: each new test creates its own fresh home and never reads the host's claude sessions
home: 2-test-strategy · test-strategy
@task_standing n=4
convention: each new test oracle is a literal, asserting on the contract, with no sleep, retry, shared mutable state or process-wide env mutation
home: 11-test-anti-patterns-never-do-these
@task_standing n=5
convention: each new test is held by the coverage floors and the chunk's mutation verdict
home: 10-quality-gates-coverage-targets · quality-gates-coverage-targets
@task_standing n=6
convention: each new log line is a structured JSON process-log line with no secret and no environment value
home: log-format
@task_item n=1 part=not_needed
Hook dialogs, decision bodies and dialog answer mapping: the chunk changes no hook payload or dialog handling.
@task_item n=2 part=not_needed
Send, confirmation, wheel and paste rules: the chunk changes no send path or wheel handling.
@task_item n=3 part=not_needed
Wrapper channel JSON-RPC errors, link and unlink methods and wait wake kinds: no channel method or error body changes.
@task_item n=4 part=not_needed
Harness boot, status, cleanup, pre-push and gate contracts: the chunk adds no harness command, reason or exit code.
@task_item n=5 part=not_needed
CI workflow, artifact, action pinning and supply-chain rows: no CI job or dependency is added.
@task_item n=6 part=not_needed
Heartbeat staleness, liveness classification and performance budgets for hooks: untouched by a launch profile change.
@task_item n=7 part=not_needed
Live rig, window placement, console and real fleet re-open readings: proven only live and not reached by this chunk.
@task_item n=8 part=not_needed
Revive refusal codes and start refusals (already-live, squatted-name, stale-heartbeat, strict-modes): the start's refusal order is not changed.
@task_item n=9 part=not_needed
MCP fixture scrub refusals and recorded hook payload fixtures: no fixture is recorded or rescrubbed.
