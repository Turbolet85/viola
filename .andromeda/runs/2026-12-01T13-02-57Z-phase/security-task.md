@task_prose part=chunk
Makes the launch profile a declaration of the adapter behind the agent contract: whether the adapter has model and effort launch flags, their names, and its default pair; the start injects the pair and the flags only for an adapter that declares them.
Splits the child environment strip into two tiers by name only: the adapter's own strip set, and viola's floor of CLAUDE* names every adapter's child loses.
Widens the closed model-word grammar by / and : (lowercase ASCII letters, digits, . - / :, bounded length, no whitespace or control character), crossing onto the child's command line as one argv element.
Keeps the user's own program resolution on run, open and up; only the claude adapter exists, so the declaration and both tiers are built and witnessed on it alone.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the agent contract crate, the adapter seam the start calls — edits: the launch declaration's shape (flags, flag names, default pair, strip set)
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter behind the agent contract — edits: Claude's declared model and effort flags, default pair and strip names
@task_file n=3 path=crates/viola-agent-claude/src/lib.rs mark=edits
what: the Claude adapter crate, home of the effort-word check and a candidate home of the model-word validator — edits: the model-word validator
@task_file n=4 path=src/run/launch.rs mark=edits
what: the start shared by run, revive and adopt that places the launch pair on the claude child's argv — edits: the injection of the default pair and launch flags
@task_file n=5 path=src/run/env.rs mark=edits
what: the child environment strip of parent identity and inherited CLAUDE credentials — edits: the strip, split into the adapter tier and the CLAUDE* floor
@task_file n=6 path=crates/viola-core/src/lib.rs mark=edits
what: the core crate of shared validators, the other candidate home of the model-word validator — edits: the model-word validator
@task_item n=1 part=needs
The launch pair handed on the claude child's argv: model and effort still cross as before on the default path, each value one argv element with no shell; the flags and default pair now come from the adapter's declaration, injected only when declared.
@task_item n=2 part=needs
The launch pair flags checked before anything is read, and refused after the dashes: the new grammar must hold at that same check, on run, revive and adopt.
@task_item n=3 part=needs
The closed model-word grammar widened by / and : — a named widening of a closed shape; the validator stays shared so the CLI, the start and every other caller run the same function; the length bound is a fixed number.
@task_item n=4 part=needs
Every reader of a recorded model word under the grown grammar: the board shows model and effort only when they re-parse; the launch pair is kept to the snapshot and the event log; the launch pair authenticates nothing; older recorded values must read the same.
@task_item n=5 part=needs
Where / and : meet a path-shaped value, a file name, a log field, open's terminal argv: instance paths come only from validated names, never from a model word; open spawns its terminal directly with its closed argument allowlist; no shell anywhere.
@task_item n=6 part=needs
The environment strip by name only: the credential strip reads names, never values; inherited credentials are never serialised; CLAUDE values never logged; the process-start claude-child line's env_kept and env_stripped_known fields stay names and counts.
@task_item n=7 part=needs
Parent identity variables stripped from the child and inherited CLAUDE credentials stripped: the CLAUDE* floor becomes viola's own tier applied to every adapter's child, while Claude's own strip set becomes the adapter tier.
@task_item n=8 part=needs
The claude_env_keep config key and the R8 CLAUDE environment strip: what a keep may still carve out of each tier, and that no config value, env var or flag switches the floor off.
@task_item n=9 part=needs
Environment variables are not configuration: the chunk adds no env var read as configuration, no new config key and no new verb; a new env read would need its log entry.
@task_item n=10 part=needs
The child program resolution on run, open and up: claude resolved from the caller's PATH, run resolving its child program itself, the pinned folder first on the child's PATH, child processes trusting PATH — the strip must not break any of these.
@task_item n=11 part=needs
The agent contract crate as the home of shared validators and the effort-word check in the Claude adapter crate: where the model-word validator may live and what the contract crate exposes for the declaration.
@task_item n=12 part=needs
The switch method re-launching a child with a model word: it reads the same declaration and the same grammar as the start.
@task_item n=13 part=needs
Refusals of a bad model word hold no paths, pids or ids and interpolate no value; the refused word is refused whole, never stripped.
@task_item n=14 part=needs
Recorded agent kind authenticates nothing and is kept to the snapshot and the event log: the declaration is chosen by that kind at start.
@task_item n=15 part=needs
The model word as a parser surface: the widened validator stays within the fuzz scope of parser surfaces.
@task_standing n=1
convention: each new test runs under its own home, never the user's, and removes only directories it created
home: secret-management
@task_standing n=2
convention: each new test seam or fake-agent behaviour compiles only under the fake-agent test feature, never into release
home: input-validation
@task_standing n=3
convention: each new or changed fixture holds names only for environment entries and is scrubbed of paths, usernames and emails
home: data-protection
@task_standing n=4
convention: each new log line or error message holds closed words and counts, no CLAUDE value and no upstream text
home: bootstrap-phases-derive-for-route-setup-project
@task_item n=1 part=not_needed
The channel socket, its directory, peer euid checks and server verification before any frame: the chunk opens no channel and sends no frame.
@task_item n=2 part=not_needed
MCP tool inputs, MCP stdin caps and the MCP error contracts: no tool gains or changes an argument.
@task_item n=3 part=not_needed
Paste, send and dialog free-text character sets and the bracketed-paste rules: typed text is not the model word.
@task_item n=4 part=not_needed
Hook payload parsing, hook stdin limits and hook refusal details: the hook path is untouched.
@task_item n=5 part=not_needed
Dependency pins, cargo-deny, licence lists, CI workflow permissions and release attestations: the chunk adds no crate and no workflow.
@task_item n=6 part=not_needed
Verify's probes, stamps, fixtures refusal codes and the live rigs: the chunk adds no verify probe or live round.
@task_item n=7 part=not_needed
Link and unlink, pause and release, the wheel and human-typing refusals: none of these carries a model word or the environment.
@task_item n=8 part=not_needed
Pinned binary placement, re-hash and plugin file rewriting: the chunk changes neither the pinned folder nor the plugin.
@task_item n=9 part=not_needed
Hyprland window placement, focus ancestry walks and window records: no window step changes.
@task_item n=10 part=not_needed
Absences of network, hosting, accounts and stored secrets: the chunk adds no surface of that kind.
