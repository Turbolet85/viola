@task_prose part=session
The session added a closed agent kind with one member, claude, and an --agent flag on viola run, viola open and the hidden viola hook; claude is the default and the only word accepted.
viola run and viola open refuse any other agent word (generic, agy, anything) with clap's usage text and exit 2, before any home read, log line, pin, spawn or frame; the value parser's text is an agent is one of claude.
viola hook given any other agent word ends as an unparsed call: exit 0, empty stdout and stderr, no role-file line, no events line; the plugin's hook registration passes no --agent and is unchanged.
Every start (run with or without --agent claude, revive, adopt) records the kind claude in the instance snapshot's launch member and on the launch event line; a switch carries the recorded kind; older state with no kind reads as claude.
No reader shows the kind: viola list, list --json, the MCP item and the switch reply are unchanged; no verb, exit code, colour, glyph or column was added or retired.
@task_file n=1 path=crates/viola-agent/src/lib.rs
what: edited — the agent adapter contract; now holds the closed agent kind (one word, claude) and its reading of a recorded word
@task_file n=2 path=crates/viola-core/src/lib.rs
what: edited — the core catalog of event kinds; the launch event line's data keys gain agent
@task_file n=3 path=crates/viola-state/src/board.rs
what: edited — the board state read that viola list renders from instance state (a launch literal gains the kind)
@task_file n=4 path=crates/viola-state/src/replay.rs
what: edited — the instance-state replay from the events log; the last launch line's agent becomes the held launch's
@task_file n=5 path=crates/viola-state/src/snapshot.rs
what: edited — the instance snapshot; its launch member gains an optional agent
@task_file n=6 path=crates/viola-state/tests/state_replay.rs
what: edited — the instance-state replay checks; two cases for the logged and the absent kind
@task_file n=7 path=src/agent.rs
what: edited — the one agent selection point; the adapter chosen by kind and the shared --agent value parser with its refusal text
@task_file n=8 path=src/cmd/adopt.rs
what: edited — the viola adopt verb; its start records the kind claude
@task_file n=9 path=src/cmd/hook.rs
what: edited — the hidden viola hook verb; takes --agent and answers through that kind's adapter, an unknown word silent exit 0
@task_file n=10 path=src/cmd/open.rs
what: edited — the viola open verb and its closed argv; takes --agent and passes it on only when given
@task_file n=11 path=src/cmd/revive.rs
what: edited — the viola revive verb; its start records the kind claude
@task_file n=12 path=src/cmd/run.rs
what: edited — the viola run verb and the start; takes --agent, writes the kind into the first snapshot and the launch line
@task_file n=13 path=src/cmd/run/test_cases.rs
what: edited — the viola run start's unit checks
@task_file n=14 path=src/cmd/run/test_cases_start.rs
what: edited — the viola run start's unit checks of the recorded launch
@task_file n=15 path=src/run/launch.rs
what: edited — the launch spec of a wrapped child start; gains the kind
@task_file n=16 path=src/run/mod.rs
what: edited — the wrapper run loop; carries the kind in its launch records
@task_file n=17 path=src/run/switch.rs
what: edited — the model and effort switch; carries the recorded kind onto its launch line and snapshot, its reply unchanged
@task_file n=18 path=tests/chaos_snapshot_replay.rs
what: edited — the snapshot-replay chaos check
@task_file n=19 path=tests/cli_instance_state.rs
what: edited — the instance-state checks; the pinned launch data gains agent claude
@task_file n=20 path=tests/cli_revive.rs
what: edited — the viola revive checks; revive records claude
@task_file n=21 path=tests/contract_agent_seam.rs
what: edited — the agent adapter seam census check; its module note mended
@task_file n=22 path=tests/path1_run_start.rs
what: edited — the viola run start checks; the default start records claude
@task_file n=23 path=tests/cli_agent_kind.rs
what: added — the agent-kind CLI checks: run and open refuse an outside word with exit 2, run and adopt record claude
@task_file n=24 path=tests/hook_agent_kind.rs
what: added — the hook agent-kind checks: an outside word is silent exit 0, --agent claude answers as with none
@task_item n=1 part=touches
decision/fixed-phraseology-vocabulary: the fixed vocabulary gains the agent word claude, the one wire word of the agent set, and the refusal text an agent is one of claude.
@task_item n=2 part=touches
name/command/run, name/command/open and name/command/hook: each verb gains an --agent flag (run and hook default claude; open optional); no verb name taken or freed.
@task_item n=3 part=touches
contract/cli-exit-codes/2: run and open now exit 2 on an agent word outside the set, through clap's usage text, before any home is read or created.
@task_item n=4 part=touches
contract/hook-verb/exit-code and contract/hook-verb/stderr: hook given an outside agent word exits 0 with empty streams and writes nothing, the unparsed outcome.
@task_item n=5 part=touches
decision/silent-catch-sites and contract/cli-catch-site/silent-verbs: the hook's new refusal of an agent word is one more silent path.
@task_item n=6 part=touches
contract/cli-start-refusal/fixed-message, decision/start-refusals-show-no-path-or-pid and the viola run start refusals: the agent-word refusal is clap's usage refusal before the start, not a start refusal; it shows no path or pid.
@task_item n=7 part=touches
contract/cli-streams/stderr and decision/stdout-data-stderr-messages: the agent-word refusal prints clap's usage text on stderr, nothing on stdout.
@task_item n=8 part=touches
decision/clap-without-colour-feature: the --agent flags are clap value parsers; clap's refusal text must stay uncoloured.
@task_item n=9 part=touches
decision/no-internals-in-errors: the new refusal text names the allowed words only.
@task_item n=10 part=touches
decision/flat-cli-verbs, decision/mcp-hidden-verb and contract/help-output/verb-groups (and contract/viola-help/verb-groups): a flag was added to run, open and the hidden hook verb; no verb or group moved, hook stays hidden.
@task_item n=11 part=touches
decision/list-is-the-board, decision/list-six-fixed-columns, contract/viola-list-table/columns and contract/viola-list/columns: the board state now holds the kind, yet the board shows no kind; the six columns and list --json are unchanged.
@task_item n=12 part=touches
contract/viola-run-output/child-started, decision/run-prints-nothing-while-wrapped and the viola revive output rows: a start now records the kind, its printed output unchanged.
@task_item n=13 part=touches
contract/viola-adopt-refusals rows and absence/console-adopt: adopt's start records claude as its kind; its refusals and the console's lack of adopt unchanged.
@task_item n=14 part=touches
decision/console-actions-run-cli-verbs and decision/console-result-rows-are-verb-output: the console's open and run actions reach verbs that now take --agent; the console passes none and its rows are unchanged.
@task_fact n=1 slug=surface-cli
fact: viola run and viola open take --agent from a closed set holding claude alone, claude the default; any other word is refused with clap's usage text and exit 2 before any home read, log line, spawn or frame.
@task_fact n=2 slug=surface-cli
fact: The hidden viola hook takes --agent (default claude); any other word ends silent, exit 0 with empty streams and no line written.
@task_fact n=3 slug=surface-cli
fact: The agent kind a session was started with is recorded only in its instance state and events log; no human or --json output shows it, an unrecorded kind reads as claude.
@task_item n=1 part=untouched
Color Palette, Typography, Spacing, Depth Strategy and Border Radius: no colour, token, SGR span, font or width moved.
@task_item n=2 part=untouched
Iconography glyphs and separators: no glyph, arrow or separator added or changed.
@task_item n=3 part=untouched
The send readback rows, the readback box and the viola send mirror: sending and its confirmation are unchanged.
@task_item n=4 part=untouched
The flight-progress strip contracts and the strip decisions (cocked strip, stale dimming, stable slots): no strip field shows the kind.
@task_item n=5 part=untouched
exit 21 causes, wrapper fault detail, peer reply screening and refusal hints: no cause, code word or hint added.
@task_item n=6 part=untouched
viola verify, link, unlink, up, wait, last, focus, pause, release and plugin install output: none of these verbs changed.
@task_item n=7 part=untouched
The fleet console keys and view rows: no key, caption or view line moved.
@task_item n=8 part=untouched
The web surface absence, the rendered-page absence and the self-validation protocol: no surface added.
