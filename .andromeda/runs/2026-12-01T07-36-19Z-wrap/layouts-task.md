@task_prose part=session
The session added an agent-kind selection: viola run, viola open and the hidden viola hook take --agent <AGENT>, its only word claude, claude the default.
viola run and viola open refuse any other word (generic, agy, bogus) with the clap usage text and exit 2, before any home read, log, pin, spawn or frame; the value parser's text is: an agent is one of claude.
viola open passes --agent and its word to the run it spawns only when given, after --effort and before --origin; an open naming none spawns the argv it spawned before.
viola hook given a word outside the set ends as an unparsed outcome: exit 0, empty streams, no role-file line, no events line; the plugin's hooks file passes no --agent and is unchanged.
Every start (run, revive, adopt) records the kind claude in the instance snapshot's launch member and on the launch event line, whose data keys move from two to three (model, effort, agent); a switch carries the recorded kind; older state with no kind reads claude.
No reader shows the kind: viola list, list --json, the MCP list item and the switch reply are unchanged; no verb, exit code, hint or human output line was added or retired.
@task_file n=1 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract crate; now holds the closed agent kind (one variant, the word claude) and its word parsing
@task_file n=2 path=crates/viola-core/src/lib.rs
what: the core catalog of event kinds and their data keys; the launch event's data keys gain agent
@task_file n=3 path=crates/viola-state/src/board.rs
what: the state crate's board read model, built from the instance state (a test literal gains the kind)
@task_file n=4 path=crates/viola-state/src/replay.rs
what: the state replay of the events log; the last launch line's agent becomes the held launch's kind
@task_file n=5 path=crates/viola-state/src/snapshot.rs
what: the instance snapshot schema; its launch member gains an optional agent field, envelope version unchanged
@task_file n=6 path=crates/viola-state/tests/state_replay.rs
what: the state replay tests; two cases added for the logged kind and an older launch line with none
@task_file n=7 path=src/agent.rs
what: the agent selection point; maps a kind to its adapter and holds the shared --agent value parser
@task_file n=8 path=src/cmd/adopt.rs
what: the viola adopt verb; its start records the kind claude
@task_file n=9 path=src/cmd/hook.rs
what: the hidden viola hook verb; takes --agent and answers through the kind's adapter
@task_file n=10 path=src/cmd/open.rs
what: the viola open verb and its closed spawned argv; takes --agent and passes it on only when given
@task_file n=11 path=src/cmd/revive.rs
what: the viola revive verb; its start records the kind claude
@task_file n=12 path=src/cmd/run.rs
what: the viola run verb and the shared start; takes --agent and writes the kind into the first snapshot and the launch line
@task_file n=13 path=src/cmd/run/test_cases.rs
what: the viola run start unit cases (literals gain the kind)
@task_file n=14 path=src/cmd/run/test_cases_start.rs
what: the viola run start-state unit cases; oracles read the recorded kind claude
@task_file n=15 path=src/run/launch.rs
what: the wrapper's launch pair handling (model and effort) for the snapshot and the launch line; now carries the kind
@task_file n=16 path=src/run/mod.rs
what: the wrapper run loop module (launch literals gain the kind)
@task_file n=17 path=src/run/switch.rs
what: the viola switch handling in the wrapper; carries the recorded kind onto the new pair, its launch line and the snapshot; the switch reply unchanged
@task_file n=18 path=tests/chaos_snapshot_replay.rs
what: the chaos snapshot-and-replay integration test (an expectation gains the kind)
@task_file n=19 path=tests/cli_instance_state.rs
what: the CLI instance state integration test; the pinned launch data gains agent claude
@task_file n=20 path=tests/cli_revive.rs
what: the viola revive integration tests; expectations read the recorded kind
@task_file n=21 path=tests/contract_agent_seam.rs
what: the agent adapter seam census test; its module doc mended, the census list unchanged at eleven
@task_file n=22 path=tests/path1_run_start.rs
what: the viola run start integration test; asserts the recorded kind on a default start
@task_file n=23 path=tests/cli_agent_kind.rs
what: new integration test of --agent on run and open: refusal of words outside the set, the recorded kind for run and adopt
@task_file n=24 path=tests/hook_agent_kind.rs
what: new integration test of viola hook --agent: a word outside the set is silent, claude answers as with none
@task_item n=1 part=touches
contract/cli-verbs/run: the run verb's usage gains --agent <AGENT>, default claude, any other word exit 2 with the clap usage text before any home is touched.
@task_item n=2 part=touches
contract/cli-verbs/open: the open verb's usage gains an optional --agent <AGENT>, passed to the spawned run only when given.
@task_item n=3 part=touches
contract/viola-open/parent-default and any row fixing the open spawned argv order: --agent and its word sit after --effort and before --origin when given; an open naming none spawns the argv unchanged.
@task_item n=4 part=touches
contract/viola-verb-help/usage: the per-verb usage of run and open now lists --agent <AGENT> (hook stays hidden).
@task_item n=5 part=touches
decision/clap-derive-cli-parsing: the three --agent flags use one shared clap value parser over a closed kind set; its error text is: an agent is one of claude.
@task_item n=6 part=touches
contract/run-revive-usage/pair-after-dashes and contract/viola-revive/usage: run's usage now carries a flag before the dashes beside the launch pair; revive takes no --agent and starts as claude.
@task_item n=7 part=touches
contract/viola-run/start-output and contract/viola-revive/start-output: a start with no --agent behaves as before, its human and --json output unchanged; only the recorded kind is new.
@task_item n=8 part=touches
contract/cli-verbs/adopt: viola adopt's start now records the kind claude; its usage and output unchanged.
@task_item n=9 part=touches
contract/cli-verbs/switch and contract/viola-switch-output/json-ok: a switch carries the recorded kind onto its launch line and snapshot; the reply stays model and effort only.
@task_item n=10 part=touches
decision/mcp-verb-hidden and any row on hidden verbs: the hidden viola hook gains a hidden --agent flag; an unknown word is silent, exit 0, no line written.
@task_item n=11 part=touches
contract/viola-list-json/document, contract/viola-list/columns and contract/mcp-tools/list: confirm no kind column or field was added; list output and its unknown-field count unchanged.
@task_item n=12 part=touches
contract/cli-exit-codes rows: a word outside the agent set is a usage error (clap, exit 2) on run and open, and exit 0 silent on hook; no exit code added.
@task_fact n=1 slug=surface-cli
fact: viola run and viola open take --agent <AGENT>, whose only word is claude (the default); any other word is refused with the clap usage text, exit 2, before any home read, log or spawn.
@task_fact n=2 slug=surface-cli
fact: The hidden viola hook takes --agent <AGENT>, default claude; a word outside the set ends silently (exit 0, empty streams, nothing written), and the plugin passes no --agent.
@task_fact n=3 slug=surface-cli
fact: No CLI or MCP reader shows the agent kind: viola list, list --json, the MCP list item and the switch reply carry no kind.
@task_item n=1 part=untouched
surface-console: the terminal fleet console, its frame floor, keys and redraw are not reached; it shows no kind.
@task_item n=2 part=untouched
surface-web-spa and absence/cli-deep-links: no web surface or link coupling was added.
@task_item n=3 part=untouched
The board, BAY line, strip, styling, token rendering and colour rows: no column, word or style was added to the board or viola list.
@task_item n=4 part=untouched
The send, wait, last, answer, link, pause and release output and refusal rows, the readback mirror and its vocabulary: those verbs are unchanged.
@task_item n=5 part=untouched
The hint rows, refusal line form, exit-21 frame-verb hints and details, and the viola verify output and refusal rows: none moved.
@task_item n=6 part=untouched
viola plugin install output rows: the plugin hooks file is unchanged and passes no --agent.
