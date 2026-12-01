@task_prose part=session
The session gave each agent adapter a launch profile: one declaration of its model and effort flags and its default model/effort pair, replacing the default-pair and launch-args contract methods, which are retired.
An adapter that declares no flags is handed no pair; the start refuses it internal-error before any snapshot, child or bind, and the switch answers -32603 before its flight guard; no kind of the closed set reaches that arm, so it is witnessed at the unit tier only.
The child environment strip became two-tier: the adapter's own strip joined with a CLAUDE* floor every adapter's child loses; the claude_env_keep list keeps a name for a claude child alone; witnessed by four unit cases, the floor-keep and floor-join controls and the existing TUI env-strip case.
The model word's class grew from [a-z0-9.-] to [a-z0-9.:/-] (first byte a lowercase letter, at most 64 bytes, unchanged) in the validator, the fixed usage message and the config schema's default_model pattern; held by a table, a 512-case property and the model-class, model-first and model-len controls.
Two new e2e cases witness a provider model word with slash and colon reaching the child as one argv element: the run start through the live child's cmdline, and open through the stand-in terminal's argv; v3-06 is implemented, v3-05 is not claimed.
A census needle in the bounded-readers census spelled a product call's arguments verbatim and read red until re-pointed; the plan-worded diff-filter preservation guard stays red by its own wording and is no fix target.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: the shared core words and their validators, the model word format check, with its table and proptest cases
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract, the launch flags declaration and its argv builder, with unit cases
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter, its declared model and effort flags and default launch pair
@task_file n=4 path=src/agent.rs
what: the child environment strip for a started child, the adapter's own strip joined with the CLAUDE* identity floor, with its unit cases
@task_file n=5 path=src/run/launch.rs
what: the launch pair compile, the config default read and the model/effort pair check of a start
@task_file n=6 path=src/run/mod.rs
what: the child launch argv builder, plugin words then the model/effort pair, with its unit cases
@task_file n=7 path=src/cmd/run.rs
what: the viola run start, its checks before the child spawn, its strip plan, plugin files and argv
@task_file n=8 path=src/run/switch.rs
what: the switch channel method and the child respawn on the recorded kind, its -32603 internal error
@task_file n=9 path=src/cmd/revive.rs
what: the viola revive preflight and its model/effort argument check
@task_file n=10 path=src/cmd/adopt.rs
what: the viola adopt verb and its model argument parse
@task_file n=11 path=src/cmd/run/test_cases.rs
what: the unit cases of the run start's launch pair and default read
@task_file n=12 path=src/cmd/run/test_cases_start.rs
what: the unit cases of the run start path
@task_file n=13 path=crates/viola-state/src/board.rs
what: the list board's shown launch column
@task_file n=14 path=schemas/config.v1.json
what: the config.json schema, the default_model pattern
@task_file n=15 path=tests/cli_controls_not_disableable.rs
what: the controls-not-disableable integration suite
@task_file n=16 path=tests/contract_bounded_readers.rs
what: the bounded-readers census suite, its census needles naming each bounded read
@task_file n=17 path=tests/path1_run_start.rs
what: the run start critical-path e2e suite, child argv read from the live child's cmdline
@task_file n=18 path=tests/cli_open.rs
what: the viola open e2e suite, the stand-in terminal's argv
@task_item n=1 part=touches
decision/r8-claude-env-strip: stale where it says the child keeps a claude_env_keep name for any child; now every adapter's child loses every inherited CLAUDE* name and the keep list keeps a name for a claude child alone.
@task_item n=2 part=touches
decision/child-env-strip: its except clause (names kept by the keep list) now holds for a claude child only; the strip is the adapter's own set joined with the CLAUDE* floor.
@task_item n=3 part=touches
decision/claude-env-strip and decision/claude-child-env-strip: the claude child's strip is unchanged in effect but is now the floor joined with the adapter's own set; rows that name the claude child stay true, the other adapters' floor is unstated.
@task_item n=4 part=touches
decision/strip-control-oracle-keeps-guarded-names and decision/identity-floor-tested-against-literal-copy: the floor now has its own unit cases against a literal list of thirteen names and two remove-the-guard controls, floor-keep and floor-join.
@task_item n=5 part=touches
decision/bounded-remove-the-guard-witness and decision/control-edit-still-compiles: the floor-keep control was moved to the keep-list narrowing line because removing the kind match does not compile; the model-class control was anchored on the class line because the clause also stands in the code word check.
@task_item n=6 part=touches
decision/proptest-parser-invariants, decision/property-tests-on-parsers and decision/property-tests-with-proptest: the model word validator gained a 512-case property over exactly the closed class [a-z0-9.:/-].
@task_item n=7 part=touches
contract/code-word/format: shares the validator's crate but its class [a-z0-9-] is unchanged; only the model word's class grew.
@task_item n=8 part=touches
decision/bad-config-value-falls-back: the config default_model value now accepts slash and colon; a value outside the grown class still falls back to the default.
@task_item n=9 part=touches
decision/child-argv-read-from-proc and decision/e2e-over-fake-agent: a new run start case reads a provider model word as one argv element from the live child's cmdline over the fake agent.
@task_item n=10 part=touches
decision/fake-agent-as-claude: the e2e witnesses of the grown model word run over the fake agent as the claude kind; the start now reaches the adapter of its recorded kind for strip, plugin files, default pair and argv.
@task_item n=11 part=touches
decision/internal-error-held-at-unit-layer, decision/library-surface-at-unit-tier and contract/channel-errors/32603: the switch's -32603 for an adapter declaring no flags and the start's internal-error refusal are held at the unit tier only, since no kind of the closed set reaches them.
@task_item n=12 part=touches
decision/run-checks-before-child-spawn and contract/viola-run/start-refusal-exit-1: the start refuses an adapter with no declared flags internal-error right after program resolution, before any snapshot, child or bind.
@task_item n=13 part=touches
decision/child-spawn-test-layers: child launch gained a unit case that an adapter with no declared flags hands no pair; the pair goes after the plugin words only for a declaring adapter.
@task_item n=14 part=touches
decision/bounded-readers and decision/bounded-readers-keep-the-cap: the bounded-readers census needle spelling the config default read's arguments verbatim was re-pointed after that call took two more arguments.
@task_item n=15 part=touches
decision/controls-not-disableable and decision/no-switch-disables-a-control: its suite was edited for the new launch flags call shape; no control was added or disabled.
@task_item n=16 part=touches
contract/process-start-claude-child/env-kept and contract/process-start-claude-child/env-stripped-count: the names-only child start line now reports the joined strip plan; a kept name appears only for a claude child.
@task_item n=17 part=touches
contract/secret-scan-class/claude-stripped: rests on the CLAUDE* strip of the child, now the floor every adapter's child loses.
@task_fact n=1 slug=unit-test-strategy
fact: The model word is [a-z0-9.:/-], first byte a lowercase letter, at most 64 bytes, held by a table, a 512-case property over the closed class and the model-class, model-first and model-len remove-the-guard controls.
@task_fact n=2 slug=6-e2e-test-strategy
fact: A provider model word carrying slash and colon reaches the child as exactly one argv element, witnessed over the fake agent at the run start by the live child's cmdline and at open by the stand-in terminal's argv.
@task_fact n=3 slug=6-e2e-test-strategy
fact: Every adapter's child loses every inherited CLAUDE* name; claude_env_keep keeps a name for a claude child alone; the floor and its join with the adapter's own strip are witnessed at the unit tier with the floor-keep and floor-join controls, since only claude exists.
@task_fact n=4 slug=e2e-test-strategy
fact: An adapter that declares no model and effort flags is handed no pair; a start refuses it internal-error before any snapshot, child or bind and a switch answers -32603 before its flight guard; held at the unit tier because no kind of the closed set reaches it.
@task_item n=1 part=untouched
Send confirmation, the wheel, paste framing and the send refusal order: the session changed nothing about typed input or who holds the wheel.
@task_item n=2 part=untouched
Hook delivery, dialog bodies, decision-body gates and hook deadlines and perf budgets: no hook path or dialog was touched.
@task_item n=3 part=untouched
The MCP server, its tools, invalid-params fields and reply screens: no MCP surface moved.
@task_item n=4 part=untouched
The test harness contract, agent-run status, boot readiness, cleanup, pre-push, gate breaches, secret-scan exit codes and session records: harness surface none.
@task_item n=5 part=untouched
CI integration, coverage floors, mutation gate thresholds, fuzz replay, supply-chain bans and toolchain pins: no dependency, workflow, threshold or tool version moved.
@task_item n=6 part=untouched
Socket directory checks, strict modes, server identity checks, peer euid admission and the instance-unreachable causes: no IPC or filesystem permission rule changed.
@task_item n=7 part=untouched
The event log line format, process log line fields and log corr rows: no log line or event kind added or changed.
@task_item n=8 part=untouched
Fixture recording, scrubbing, hygiene walks and fake-agent command-line options: no fixture, fake-agent option or recorder changed.
