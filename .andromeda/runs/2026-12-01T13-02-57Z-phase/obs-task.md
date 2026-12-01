@task_prose part=chunk
Turns the launch profile into a declaration of the adapter behind the agent contract: whether it has model and effort launch flags, their names, and its default pair; the start injects the pair and flags only for an adapter that declares them.
Splits the child environment strip into two tiers by name only: the adapter's own strip set (Claude's for claude) and viola's CLAUDE* identity floor that every adapter's child loses.
Widens the closed model-word grammar by `/` and `:` (lowercase ASCII letters, digits, `.`, `-`, `/`, `:`, bounded length, no whitespace or control character); the word reaches the child's command line as one argv element.
Keeps the user's own program resolution on run, open and up; only the claude adapter exists, so the declaration and both tiers are built and witnessed on it alone.
@task_item n=1 part=needs
The agent contract crate (viola-agent) gains the launch-profile declaration shape: flag presence, flag names and the default model and effort pair; the agent contract crate emits no telemetry, so the declaration adds no log line or span there.
@task_item n=2 part=needs
The Claude adapter crate declares Claude's model and effort flags, its default pair (opus, medium) and its own strip names; the declaration is data, not a configuration channel.
@task_item n=3 part=needs
The start shared by run, revive and adopt injects the declared default pair and launch flags only for a declaring adapter; a claude start carries its model and effort as before, with no other change to the claude child's argv on the default path.
@task_item n=4 part=needs
The CLAUDE environment strip becomes two tiers by name: the adapter strip set plus the identity floor of CLAUDE* names that is always stripped for every adapter's child, so no child inherits the parent session's identity.
@task_item n=5 part=needs
The process-start line of the claude child reports the strip by names and counts only (env_kept, env_stripped_count, env_stripped_known); the strip is logged as names only and stripped CLAUDE values are never logged, whichever tier removed the name.
@task_item n=6 part=needs
Start spans and the child spawn carry no endpoint, binary path or environment values, and the child's settings or argv arguments are never logged; the widened model word placed on argv rides under the same ban.
@task_item n=7 part=needs
The model-word validator (beside the effort-word check in the Claude adapter crate, or in viola-core) admits `/` and `:` under a length bound; if it lands in viola-core, that crate still emits no telemetry.
@task_item n=8 part=needs
Every reader of a recorded model word (launch line, snapshot, config, events, list --json, MCP list item, switch) reads the grown grammar; an older recorded launch line or config value still reads as before, and a value outside the grammar stays a parse-rejected line with a closed detail code (unknown-value, malformed) and no value echoed.
@task_item n=9 part=needs
A model word refused by the validator surfaces through fixed, non-interpolating error messages and closed detail codes; the refused word, which may now look path-shaped, is never echoed into stderr, a detail code or a home-level line.
@task_item n=10 part=needs
The launch line that records the model word has no trace of its own, and events.ndjson stays the product record; no event payload is copied into process logs.
@task_item n=11 part=needs
open and up build the terminal argv carrying the model word while keeping the user's own program resolution; their CLI process-log files and exit-1 detail codes from viola up stay as they are, with no path or argv content added to a line.
@task_item n=12 part=needs
No new verb, no new config key and no environment variable read as configuration; log level and every launch setting stay off the environment.
@task_item n=13 part=needs
Control characters escaped in terminal rendering and the grammar's own ban on whitespace and control characters together keep a recorded model word safe on list output, the launch line and the terminal's argv.
@task_item n=14 part=needs
Wrapped claude internals are not a contract: the declared flag names and strip names are viola's declaration of the adapter, held by the adapter crate, never read from Claude Code at runtime.
@task_standing n=1
convention: Each new log line or field goes through the obs_event macro with an explicit allow-listed field set; no raw tracing macros, no bare instrument, spans skip all arguments.
home: 11-obs-anti-patterns-never-do-these
@task_standing n=2
convention: Each new or changed diagnostics field is additive only to the frozen line schema, with closed enum values; emitted lines in integration and E2E tests are schema-checked.
home: 6-log-coverage · log-coverage
@task_standing n=3
convention: Each new integration test runs under the one test-home root, kept until the gate steps run, and is read by the zero-panics and schema-conformance gates.
home: 9-ci-integration · ci-integration
@task_standing n=4
convention: Each new test of a start runs against the fake agent only; the real claude CLI is never run in CI, and any recorded claude fixture is scrub-required.
home: span-trace-coverage · 1-obs-scope-summary
@task_item n=1 part=not_needed
The dialog and hook paths (hook stdout, hook decision lines, fail-open codes, hook budgets): the chunk changes no hook delivery or dialog handling.
@task_item n=2 part=not_needed
The channel JSON-RPC lines, send, wait, last and wheel paths and their spans and refusal codes: the chunk touches no messaging or pause path.
@task_item n=3 part=not_needed
Panic capture and per-role panic outcomes, the future error reporter and OTel or Sentry decisions: the chunk adds no capture site and no exporter.
@task_item n=4 part=not_needed
Derived metrics, quantiles, gauges and heartbeat liveness thresholds: the chunk adds no counter and changes no liveness signal.
@task_item n=5 part=not_needed
Artifact upload, secret-scan scope, retention and pinned CI actions: the chunk adds no CI job and uploads nothing new.
@task_item n=6 part=not_needed
The non-Claude adapters (generic worker start, agy and its ANTIGRAVITY strip): they ride other entries and are not built here.
@task_item n=7 part=not_needed
Socket-directory, strict-modes and server-verify refusals and their exit-21 cause words: the chunk changes no home-tree or endpoint check.
@task_item n=8 part=not_needed
Link, unlink, lineage and implicit-link records and the trust-record write: the chunk changes no instance relationship.
