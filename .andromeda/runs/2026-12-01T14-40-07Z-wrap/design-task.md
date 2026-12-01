@task_prose part=session
The session gave each agent adapter a launch profile: the adapter now declares its model and effort flags and its default model/effort pair in one declaration, or declares none.
The model word's closed class grew by slash and colon: a lowercase letter first, at most 64 bytes, then lowercase letters, digits, dot, colon, slash and hyphen; the config schema's default_model pattern and the usage refusal's fixed message for a bad model word now state that class.
The child environment strip became two-tier: the adapter's own strip joined with a floor that removes every inherited CLAUDE* name from any adapter's child; the claude_env_keep list keeps a name for a claude child alone.
A start or a switch respawn whose adapter declares no flags is refused (internal-error at the start, -32603 at the switch) before any child; no kind of the closed set reaches it, since only claude exists.
Retired: the agent contract's separate default-pair and launch-args methods and the tuple form of its flag answer. No verb, flag, config key, env var, colour, column or output line was added; CI green 7/7.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: the shared word validators of the core crate, among them the model word's closed shape that every model input is checked against
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract: the launch-flags declaration (model flag, effort flag, default model, default effort) and the strip plan an adapter answers
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter, now declaring its model and effort flags and its default launch pair
@task_file n=4 path=src/agent.rs
what: the child environment strip at a start: the adapter's own strip joined with the CLAUDE* floor and the claude-only keep list
@task_file n=5 path=src/run/launch.rs
what: the launch pair reading: the default model and effort read from config.json and the check of model and effort words named on a run or revive
@task_file n=6 path=src/run/mod.rs
what: the wrapped child's launch argv: plugin words, then the model/effort pair only for an adapter that declares flags
@task_file n=7 path=src/cmd/run.rs
what: the viola run start: program resolution, the strip, plugin files, default pair and argv from the chosen agent's adapter, and the model word's usage refusal message
@task_file n=8 path=src/run/switch.rs
what: the switch channel's model/effort switch and the child respawn from the recorded agent kind, answering -32603 for an adapter that declares no flags
@task_file n=9 path=src/cmd/revive.rs
what: the viola revive verb: its model and effort argument check against the default adapter and its recorded launch pair
@task_file n=10 path=src/cmd/adopt.rs
what: the viola adopt verb, its model argument parsed by the same model word check
@task_file n=11 path=src/cmd/run/test_cases.rs
what: unit cases of the run start's launch pair and first snapshot
@task_file n=12 path=src/cmd/run/test_cases_start.rs
what: unit cases of the run start reading the default pair
@task_file n=13 path=crates/viola-state/src/board.rs
what: the board state behind viola list: the launch it shows for a session, checked by the model word shape
@task_file n=14 path=schemas/config.v1.json
what: the config.json schema, its default_model pattern
@task_file n=15 path=tests/cli_controls_not_disableable.rs
what: the controls test suite proving guards cannot be disabled
@task_file n=16 path=tests/contract_bounded_readers.rs
what: the census suite of bounded readers, naming each bounded read by its call
@task_file n=17 path=tests/path1_run_start.rs
what: the end-to-end run start suite, now proving a provider model word with slash and colon arrives as one child argv element
@task_file n=18 path=tests/cli_open.rs
what: the viola open suite, now proving a provider model word arrives as one terminal argv element
@task_item n=1 part=touches
Any row stating the model word's character class (lowercase letters, digits, dots, hyphens) is now stale: the class adds slash and colon, first byte a lowercase letter, at most 64 bytes unchanged.
@task_item n=2 part=touches
The usage refusal (exit 2) of run, revive, adopt, open and switch for a bad model word: its fixed message now reads a model is [a-z0-9.:/-], 1-64 characters, starting with a letter; a row quoting that message or the exit-2 usage line moves.
@task_item n=3 part=touches
The viola list board and its launch display: the board shows a session's launch through the model word check, so a model word with slash or colon now shows; rows on the board's columns, cells or row escaping may need the wider class beside them (ASCII only, no control character added).
@task_item n=4 part=touches
viola run start refusals and the internal-error refusal code: a start whose adapter declares no launch flags is refused internal-error right after program resolution, before any snapshot, child or bind; unreachable by the one kind that exists.
@task_item n=5 part=touches
The wrapper fault --json detail for known codes: the switch answers -32603 for a recorded adapter that declares no flags, before the flight guard.
@task_item n=6 part=touches
viola run and revive output once the child started: the child's argv carries the model/effort pair only for an adapter that declares flags; the claude child is unchanged.
@task_item n=7 part=touches
viola revive refusals and argument check: revive checks its model and effort words against the default adapter's declared flags; its order of refusals is unchanged.
@task_item n=8 part=touches
viola open and the terminal argv it hands: a provider model word arrives as one terminal argv element; any row on open's launch words reads against the wider class.
@task_item n=9 part=touches
Indirect, through the agent selection: the --agent kind on run and open decides which adapter's strip, plugin words, default pair and argv the start uses; rows on run's flags or the agent kind word sit beside this.
@task_item n=10 part=touches
The decision that no internals appear in errors or hints: the model refusal message names the byte class, which is the validated shape and no internal; a picker checking that rule reads the new message.
@task_item n=11 part=touches
The fixed message refusal form on stderr: the model word's usage message is one of the fixed messages and changed its text.
@task_item n=12 part=touches
The colour, hint and JSON rules over the run, revive and adopt verbs stay as they are; a picker reading those verbs' rows checks only that no line, hint or document was added.
@task_item n=1 part=untouched
Brand identity, the strip and readback-box decisions, expression level and the fixed phraseology: no wording or element of the flight-progress strip changed.
@task_item n=2 part=untouched
Colour palette, typography, spacing, depth, radius and iconography: no colour token, SGR use, glyph, separator or column width moved.
@task_item n=3 part=untouched
The fleet console surface, its keys and its view: no console action or key was added or changed.
@task_item n=4 part=untouched
viola send readback, wait, last, focus, link, unlink, pause, release, answer, up and verify output and refusals: none of these verbs' lines or codes changed.
@task_item n=5 part=untouched
Exit 21 causes, strict-modes refusals, socket-dir refusals and peer reply screening: no instance-reachability path changed.
@task_item n=6 part=untouched
The command names: no verb was added, renamed or retired, and no flag or config key was added.
@task_item n=7 part=untouched
The web and rendered-page absences: viola still renders no page.
