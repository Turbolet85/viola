@task_prose part=session
The session made the launch profile a declaration of each agent adapter: an adapter now declares its model flag, effort flag and default model/effort pair, or declares none; the Claude adapter declares --model, --effort and its default pair opus/medium as before.
The model word accepted by --model on run, revive, adopt, open and switch, and by default_model in config.json, grew its class from lowercase letters, digits, dots and hyphens to also take slash and colon (a provider model word); first byte a letter and 64 bytes at most are unchanged, and the usage refusal now reads: a model is [a-z0-9.:/-], 1-64 characters, starting with a letter.
The child's environment strip became two-tier: every adapter's child loses every inherited CLAUDE* name, and the claude_env_keep list keeps a name for a claude child alone.
The model and effort pair is handed after the plugin words only for an adapter that declares flags; a start of an adapter that declares none is refused with the existing internal-error before any snapshot, child or bind, and the switch answers -32603; no kind of the closed set reaches that arm.
Retired: the adapter contract methods for the default pair and the launch args. No verb, flag, config key, exit code, output line or board column was added or removed; CI green.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: the shared core types and validators — the model word validator (the model word's format) used by every --model flag and config default_model
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract — the Agent trait and the new launch flags declaration (model flag, effort flag, default pair)
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude agent adapter — its answers to the adapter contract, now declaring the --model and --effort flags and the default launch pair
@task_file n=4 path=src/agent.rs
what: the agent selection in the wrapper — picks the adapter for a kind and now builds the child environment strip (the adapter's own strip joined with the CLAUDE* floor, the keep list for a claude child only)
@task_file n=5 path=src/run/launch.rs
what: the launch pair reading at a start — the default model/effort pair read from config.json and the check that refuses a launch pair named after the dashes
@task_file n=6 path=src/run/mod.rs
what: the wrapped child's launch — the child argv built from the program, plugin words, the launch pair and the user's words
@task_file n=7 path=src/cmd/run.rs
what: the viola run start — program resolution, the child environment strip, plugin files, the default pair and the child argv, and the start refusals
@task_file n=8 path=src/run/switch.rs
what: the switch channel — viola switch of model and effort, respawning the child with the recorded agent kind's words and pair
@task_file n=9 path=src/cmd/revive.rs
what: the viola revive start — its usage check of a launch pair and the recorded model/effort pair it restarts with
@task_file n=10 path=src/cmd/adopt.rs
what: the viola adopt verb — its --model argument parse
@task_file n=11 path=src/cmd/run/test_cases.rs
what: the unit cases of the run start's launch pair reading
@task_file n=12 path=src/cmd/run/test_cases_start.rs
what: the unit cases of the run start's sequence
@task_file n=13 path=crates/viola-state/src/board.rs
what: the board read of viola list — the shown launch model/effort of a row
@task_file n=14 path=schemas/config.v1.json
what: the config.json schema — the default_model pattern
@task_file n=15 path=tests/cli_controls_not_disableable.rs
what: the check that the safety controls cannot be disabled from the CLI
@task_file n=16 path=tests/contract_bounded_readers.rs
what: the census check that every boundary names a bounded read
@task_file n=17 path=tests/path1_run_start.rs
what: the end-to-end check of the viola run start — the child argv handed, now a provider model word as one argv element
@task_file n=18 path=tests/cli_open.rs
what: the end-to-end check of viola open — the terminal argv, now a provider model word as one terminal argv element
@task_item n=1 part=touches
The run/revive usage contract on a launch pair after the dashes: the pair words are now the declared flags of the adapter (Claude's --model and --effort); still refused for claude, an adapter with no flags refuses nothing — check the row still says what is built.
@task_item n=2 part=touches
The usage line or argument text of every verb that takes --model (run, revive, adopt, open, switch) where a row states the model word's shape or class: the class now takes slash and colon, the fixed refusal message reads a model is [a-z0-9.:/-], 1-64 characters, starting with a letter.
@task_item n=3 part=touches
The viola switch verb and its output (switched, --json ok): the switch's respawn now takes plugin words, resume words and the pair from the recorded agent kind's adapter; an adapter declaring no flags answers -32603 before the flight guard.
@task_item n=4 part=touches
The internal-error refusal of a run or revive start, human and --json: it now also covers an adapter that declares no launch flags, refused right after program resolution before any snapshot, child or bind (unreachable by any kind today).
@task_item n=5 part=touches
The viola run start's passed output and the viola run and viola revive start refusals where a row states the start order or what the start hands the child: the pair goes after the plugin words only for an adapter that declares flags.
@task_item n=6 part=touches
The viola list board and its --json document where a row shows the launch model and effort of a row: the shown model word may now hold slash and colon, still within 64 bytes — check any width or truncation stated for it.
@task_item n=7 part=touches
The viola open verb and its --parent default: open hands a provider model word as one terminal argv element; open keeps the Claude adapter's own environment strip.
@task_item n=8 part=touches
The viola mcp tool results invalid-params and the switch's -32603 answer, where a row states which JSON-RPC code a switch refusal carries.
@task_item n=9 part=touches
The viola revive verb's usage and preflight order: revive still reads no recorded agent word and restarts as claude; its launch pair argument check now goes through the default adapter's declared flags.
@task_item n=10 part=touches
Any row naming the default launch pair opus/medium: it stays the Claude adapter's declared default, unchanged in value.
@task_item n=1 part=untouched
The surface-web-spa absence: no web surface came in.
@task_item n=2 part=untouched
The console surface rows (frame floor, key line, fleet body lines, redraw): the console's drawing and keys did not move.
@task_item n=3 part=untouched
The token rendering, colour, SGR styling, banner, spinner, progress glyph and footer decisions: no styling or output line changed.
@task_item n=4 part=untouched
The CLI exit codes 10 through 21, the refusal line form, the hint decisions and the frame verb exit-21 hints and details: no exit code, hint or refusal cause was added.
@task_item n=5 part=untouched
The send, wait, last, answer, link/unlink, pause/release and readback mirror output contracts: the send path and the dialog path did not move.
@task_item n=6 part=untouched
The viola verify output and refusals, and the viola plugin install output: verify and plugin install keep their strip and output unchanged.
@task_item n=7 part=untouched
The viola --help and per-verb help rows: no verb, flag or group was added, renamed or removed.
