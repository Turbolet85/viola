@task_prose part=session
The session grew the model word's closed class by slash and colon: a lowercase letter first, then lowercase letters, digits, dots, colons, slashes and dashes, at most 64 bytes, one check for the launch flags of run, revive, adopt, open and switch, the config default_model, the switch channel and the board.
Each agent adapter now declares its launch flags and default pair as one optional declaration; the retired contract methods for the default pair and the launch argv are gone, and the pair goes on the child's argv after the plugin words only for an adapter that declares flags.
An adapter that declares no flags is refused at a start with internal-error before any snapshot, child or bind, and at a switch with -32603 before the flight guard; no kind of the closed set reaches that arm today.
The child environment strip became two-tier: the adapter's own strip joined with a floor that removes every inherited CLAUDE* name from any adapter's child, the claude_env_keep list honoured for a claude child alone.
The switch's respawn now takes plugin words, resume words, flags and pair from the recorded kind's adapter; a recorded word outside the closed set falls to the default Claude adapter, carried to the Generic worker start work, not settled.
No config key, env var, flag or dependency added; parse_model's fixed refusal message now states the grown class.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: the core crate's shared validators, the model-word check of the launch pair edited (class grown by slash and colon)
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent contract crate, the Agent trait the adapters implement, edited to one optional launch-flags declaration with the default pair
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter, edited to declare its model and effort flags and its default launch pair
@task_file n=4 path=src/agent.rs
what: the child environment strip for a started child, edited to join the adapter's own strip with the CLAUDE* floor and the keep list for a claude child alone
@task_file n=5 path=src/run/launch.rs
what: the launch pair reading and checking for a start, the config default read and the pair-flag refusal, edited to take the adapter's declared flags
@task_file n=6 path=src/run/mod.rs
what: the wrapped child's argv composition, edited so the launch pair follows the plugin words only for an adapter that declares flags
@task_file n=7 path=src/cmd/run.rs
what: viola run's start, edited to reach the chosen kind's adapter for the strip, plugin files, default pair and argv, and to refuse a no-flags adapter with internal-error before any snapshot, child or bind
@task_file n=8 path=src/run/switch.rs
what: the wrapper's switch method and its respawn, edited to take plugin words, resume words and pair from the recorded kind's adapter and answer -32603 before the flight guard for a no-flags adapter
@task_file n=9 path=src/cmd/revive.rs
what: viola revive's argument check of the launch pair and its recorded-pair restart, edited to the declared flags of the default adapter
@task_file n=10 path=src/cmd/adopt.rs
what: viola adopt's launch-pair flag check, edited to the new fixed refusal message
@task_file n=11 path=src/cmd/run/test_cases.rs
what: unit cases of the start's launch pair reading, edited for the declared flags
@task_file n=12 path=src/cmd/run/test_cases_start.rs
what: unit cases of the start, edited for the declared flags
@task_file n=13 path=crates/viola-state/src/board.rs
what: the board's launch pair shown only when it re-parses, a test line edited for the grown model class
@task_file n=14 path=schemas/config.v1.json
what: the config.json schema, the default_model pattern edited to the grown model class
@task_file n=15 path=tests/cli_controls_not_disableable.rs
what: the controls-cannot-be-disabled integration cases, one line edited for the model word refusal message
@task_file n=16 path=tests/contract_bounded_readers.rs
what: the bounded-readers census, its needle for the config default read re-pointed
@task_file n=17 path=tests/path1_run_start.rs
what: the run start end-to-end cases, a case added that a provider model word with slash and colon reaches the child as one argv element
@task_file n=18 path=tests/cli_open.rs
what: viola open's end-to-end cases, a case added that a provider model word reaches the terminal argv as one element
@task_item n=1 part=touches
The launch pair flag check: the model word's class grew from lowercase letters, digits, dots and dashes to add colons and slashes; a row stating the old class is stale.
@task_item n=2 part=touches
The model word's bound and first byte are unchanged (a lowercase letter first, at most 64 bytes); a row holding that bound stands, a row naming the class moves.
@task_item n=3 part=touches
The config default_model value: its schema pattern and the tolerant config read take the grown class; rows on config bad values and config default_model reach it.
@task_item n=4 part=touches
The launch pair handed on the child's argv: now after the plugin words only for an adapter that declares model and effort flags, as separate argv elements, no shell; the argv-crossing row and the pair-refused-after-the-dashes row reach it.
@task_item n=5 part=touches
The board shows model and effort only when they re-parse: the re-parse now admits the grown class.
@task_item n=6 part=touches
The effort word check stays in the Claude adapter crate; the adapter now declares its flags and its default pair through the agent contract.
@task_item n=7 part=touches
The R8 CLAUDE environment strip: every adapter's child loses every inherited CLAUDE* name, and claude_env_keep keeps a name for a claude child alone; rows saying the child keeps a claude_env_keep name for any child are stale.
@task_item n=8 part=touches
The config.json claude_env_keep contract item: its keep now applies to a claude child only.
@task_item n=9 part=touches
Rows on inherited CLAUDE credentials stripped from the child, the strip by name only, parent identity variables stripped and credentials never serialised: the strip is now the adapter's own set joined with the floor, still names only, no value read.
@task_item n=10 part=touches
The process-start claude-child line's env_kept and env_stripped_known fields: the names-only line is unchanged, but the kept set now comes from the joined strip.
@task_item n=11 part=touches
Internal-error at the start: a new refusal arm for an adapter that declares no launch flags, after program resolution and before any snapshot, child or bind; rows on run's and revive's internal-error and the start's check order reach it.
@task_item n=12 part=touches
The channel -32603 fault and the switch refusal order: the switch answers -32603 for a no-flags adapter before the flight guard.
@task_item n=13 part=touches
The recorded agent kind authenticates nothing: the switch's respawn now chooses the adapter by the recorded kind, and a recorded word outside the closed set falls to the default Claude adapter, so the keep list and Claude's flags would reach a child of an unknown kind (carried, not settled).
@task_item n=14 part=touches
The recorded launch pair authenticates nothing and is kept to the snapshot and the event log: the pair recorded may now hold slash and colon; its keeping is unchanged.
@task_item n=15 part=touches
Shared validators in the core crate and the agent contract's shared validators: the model word check stays in the core crate, its callers unchanged.
@task_item n=16 part=touches
Fixed error display messages and messages that interpolate nothing: parse_model's fixed message is now a model is [a-z0-9.:/-], 1-64 characters, starting with a letter.
@task_item n=17 part=touches
The bounded-readers census: its needle re-pointed after the config default read took two more arguments; no reader added.
@task_item n=18 part=touches
Configuration cannot disable controls: no config key, env var or flag added; the controls-not-disableable cases moved one line for the new message.
@task_fact n=1 slug=input-validation
fact: The model word is a lowercase letter then lowercase letters, digits, dots, colons, slashes or dashes, at most 64 bytes, one core check for every launch flag, config default_model, the switch channel, the board and revive's recorded pair.
@task_fact n=2 slug=input-validation
fact: Each agent adapter declares its model and effort flags and default pair; the pair goes on the child's argv after the plugin words only for an adapter that declares flags, and the Claude adapter's declared default is DEFAULT_PAIR.
@task_fact n=3 slug=error-handling
fact: An adapter that declares no launch flags is refused at a start with internal-error after program resolution and before any snapshot, child or bind, and at a switch with -32603 before the flight guard; no kind of the closed set reaches it.
@task_fact n=4 slug=secret-management
fact: Every adapter's child loses every inherited CLAUDE* name through a floor joined to the adapter's own strip; claude_env_keep keeps a name for a claude child alone.
@task_fact n=5 slug=authentication-authorization
fact: The switch's respawn takes plugin words, resume words, flags and pair from the recorded kind's adapter; a recorded agent word outside the closed set falls to the Claude adapter, an open carry on the Generic worker start work.
@task_item n=1 part=untouched
Dependency security: no crate added or bumped, no advisory, licence, pin, toolchain or workflow change; cargo deny green.
@task_item n=2 part=untouched
API security and the MCP tools: no rmcp feature, MCP tool, tool input or MCP refusal moved.
@task_item n=3 part=untouched
Socket and peer controls: the socket directory check, owner-only modes, chmod after bind, peer euid checks and server verification before any frame are unchanged.
@task_item n=4 part=untouched
Strict-modes checks and their refusal contracts for every verb are unchanged; no new trusted read.
@task_item n=5 part=untouched
Hook parsing, hook stdin limits and hook fail-open rules are unchanged.
@task_item n=6 part=untouched
Paste text, dialog free text, control-character and empty-text refusals of send and answer are unchanged.
@task_item n=7 part=untouched
Verify, its stamps, fixtures, probes and the live rigs are unchanged.
@task_item n=8 part=untouched
CI, release, the artifact canary scan and pre-push gate rows are unchanged; no harness or gate surface moved.
@task_item n=9 part=untouched
Program resolution from PATH and the pinned binary and plugin folders: no change to how the child program is resolved or pinned.
@task_item n=10 part=untouched
The threat model's absences: no network surface, secret, account or release stage added.
