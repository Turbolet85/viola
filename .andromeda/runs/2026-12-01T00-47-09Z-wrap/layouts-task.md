@task_prose part=session
Put one agent adapter contract, the trait Agent in a new sync crate viola-agent, behind run, hook, revive, up, open, focus, adopt, switch, the console's actions and the MCP server; Claude is the only adapter built.
The dialog response types, the typed-text line-ending rule, the strip plan and the agent error enum moved into the contract crate with their bodies, docs and six error messages byte-equal; the old paths stay by re-export.
The MCP server now depends on the contract crate and no longer on the Claude adapter crate.
No CLI verb, flag, output wording, refusal, hint, exit code, JSON field, MCP tool or IPC method was added or changed.
Measured: sync crates 5 to 6; a census of the files allowed to name the Claude adapter (21 entries); the MCP deadline test moved token-equal to its own test file.
@task_file n=1 path=crates/viola-agent/Cargo.toml
what: the manifest of the new agent contract crate, a sync crate with the fake-agent feature
@task_file n=2 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract: the Agent trait, the strip plan, the agent error enum, the dialog kinds, the permission and plan verdicts, the dialog response parse, and the typed-text line-ending rule
@task_file n=3 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter, answering the contract with the Claude CLI's program, flags, launch pair, resume and session id literals
@task_file n=4 path=src/agent.rs
what: the binary's single handle on the agent adapter
@task_file n=5 path=tests/contract_agent_seam.rs
what: the seam census: only the named files name the Claude adapter, and the MCP server depends on the contract
@task_file n=6 path=tests/contract_mcp_deadline.rs
what: the check that the MCP call deadline sits between the wrapper bounds and the client read
@task_file n=7 path=Cargo.toml
what: the workspace manifest, its member list
@task_file n=8 path=Cargo.lock
what: the workspace lockfile
@task_file n=9 path=scripts/sync-crates.txt
what: the list of sync crates kept free of the async runtime
@task_file n=10 path=crates/viola-agent-claude/Cargo.toml
what: the Claude adapter crate's manifest, its edge to the contract crate
@task_file n=11 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate's root: the claude program, launch flags, strip plan and resume literals, re-exporting the contract's items at their old paths
@task_file n=12 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude dialog mapping, its response types now re-exported from the contract
@task_file n=13 path=crates/viola-agent-claude/src/hook.rs
what: the Claude hook parsing, its typed-text rule now re-exported from the contract
@task_file n=14 path=crates/viola-mcp/Cargo.toml
what: the viola mcp server's manifest, its dependency edges
@task_file n=15 path=crates/viola-mcp/src/tools.rs
what: the viola mcp tools: list, send, wait, last, answer and their results
@task_file n=16 path=crates/viola-state/src/stamps.rs
what: the state stamps module, its module doc only
@task_file n=17 path=src/main.rs
what: the viola binary's entry and module tree
@task_file n=18 path=src/run/mod.rs
what: the wrapper start for viola run and viola revive
@task_file n=19 path=src/run/launch.rs
what: the agent launch: the program, the launch pair, the plugin arguments and the stripped flags
@task_file n=20 path=src/run/switch.rs
what: the viola switch model and effort change in the wrapper, its effort and session id checks
@task_file n=21 path=src/run/window.rs
what: the window placement of a started agent
@task_file n=22 path=src/cmd/run.rs
what: the viola run verb: its usage, the launch pair after the dashes, and its start refusals
@task_file n=23 path=src/cmd/revive.rs
what: the viola revive verb: --list, --id, its preflight order and refusals
@task_file n=24 path=src/cmd/adopt.rs
what: the viola adopt verb
@task_file n=25 path=src/cmd/up.rs
what: the viola up verb, starting the named instances
@task_file n=26 path=src/cmd/open.rs
what: the viola open verb, its strip of the agent's flags
@task_file n=27 path=src/cmd/focus.rs
what: the viola focus verb, its strip of the agent's flags
@task_file n=28 path=src/cmd/answer.rs
what: the viola answer verb, its dialog response parse
@task_file n=29 path=src/cmd/send.rs
what: the viola send verb, its typed-text rule
@task_file n=30 path=src/console/action.rs
what: the console's actions on an instance
@task_file n=31 path=tests/contract_error_bodies.rs
what: the census of error bodies across the product roots
@task_file n=32 path=tests/contract_bounded_readers.rs
what: the census of bounded readers across the product roots
@task_item n=1 part=touches
viola run and viola revive starts (contract/cli-verbs/run, contract/cli-verbs/revive, contract/viola-run/start-output, contract/viola-revive/start-output, contract/viola-revive/preflight-order): the start side now reaches the agent through the adapter contract; wording and order unchanged, so a row naming the claude program or its launch literals as the wrapper's own may be stale.
@task_item n=2 part=touches
The launch pair after the dashes (contract/run-revive-usage/pair-after-dashes): the default pair, the effort-level check and the model and effort flags are now the adapter's answers.
@task_item n=3 part=touches
viola switch (contract/cli-verbs/switch, contract/viola-switch-output/switched, contract/viola-switch-output/json-ok): the effort-level and session id checks go through the adapter; output unchanged.
@task_item n=4 part=touches
viola revive malformed --id (contract/viola-revive/malformed-id) and the session id checks: the session id shape is now the adapter's answer.
@task_item n=5 part=touches
viola plugin install (contract/cli-verbs/plugin-install, contract/viola-plugin-install/output): the plugin files and the plugin dir argument are now the adapter's answers.
@task_item n=6 part=touches
viola answer (contract/viola-answer-output/answered, contract/viola-answer-output/unknown-dialog, decision/permission-request-question-answerable): the dialog response parse, the dialog kinds and the permission and plan verdicts moved into the contract crate, unchanged.
@task_item n=7 part=touches
viola send refusals and the typed text (contract/send-refusals/control-character, decision/wrapper-repeats-send-refusals): the typed-text line-ending rule moved into the contract crate, unchanged.
@task_item n=8 part=touches
The viola mcp server (decision/mcp-server-without-human-surface, decision/mcp-hides-wheel-and-handoff-verbs, contract/mcp-tools/answer, contract/mcp-tool-results/invalid-params): it now depends on the contract crate, not the Claude adapter; its tools and results unchanged.
@task_item n=9 part=touches
viola open, viola focus, viola up and viola adopt (contract/cli-verbs/open, contract/cli-verbs/focus, contract/cli-verbs/up, contract/cli-verbs/adopt, contract/viola-open/parent-default): their strip of the agent's flags and their launch go through the adapter; output unchanged.
@task_item n=10 part=touches
Any row whose rule names the Claude adapter crate as the home of the dialog response, the typed-text rule, the strip plan or the agent error messages: those now live in viola-agent, re-exported at the old paths.
@task_item n=1 part=untouched
The web surface absence: no page, no web surface added.
@task_item n=2 part=untouched
CLI token rendering, colour roles, SGR styling and the human TTY expression level: no styling changed.
@task_item n=3 part=untouched
The viola list board and its BAY line, columns, truncation, stale rows and --json document: no board code changed.
@task_item n=4 part=untouched
CLI exit codes, the refusal line form, the internal-error output and the exit-21 hints and details: no code, word or hint changed.
@task_item n=5 part=untouched
viola link and unlink output, viola wait output, viola last output and the wheel verb output: not reached.
@task_item n=6 part=untouched
viola verify output and refusals: not reached.
@task_item n=7 part=untouched
The console frame floor, key line, fleet body lines and redraw rules: no drawing or key change.
