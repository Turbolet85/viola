@task_prose part=chunk
Admits the diagnostics vocabulary the agent adapter seam needs, through Decisions Log entries and the diag-line schema: a new process role beside run, hook, mcp, cli and console; a child subject beside claude-child for an adapter's child that is not Claude; emitted-kind words and parse-rejected parser words.
Adds the rule, held by a test, that the code's event-kind enum and the schema's event enum stay equal.
Adds no emitter and no runtime path: only vocabulary, its log entries, the schema and the equality test; only the claude adapter exists, so research settles which words can be added and witnessed now.
Also takes in the intermittent CI red: the wait_human_lines_are_linear case of the cli_wait_last test timed out waiting for the session-start record. It measures what the case waits for, which events stood and what writes the missing record, then names a cause with a mend and a failing case, or leaves a named residual.
@task_file n=1 path=schemas/diag-line.v1.json mark=edits
what: the diagnostics line schema, the closed vocabulary of every diag line — edits: the process role enum, the subject enum, the event enum, the parse-rejected parser enum
@task_file n=2 path=schemas/diag-detail.v1.json mark=edits
what: the diagnostics detail-line schema, where it carries the same enum as the diag-line schema — edits: its event, process and subject enums
@task_file n=3 path=tests/support/watch.rs
what: the root test support's event watch, the bounded wait a test uses for a record such as session-start, and its watch report
@task_item n=1 part=needs
A new process role in the closed diag-line process enum, beside run, hook, mcp, cli and console: the home-level diagnostics role files and the process-log line name their role from that set.
@task_item n=2 part=needs
A new child subject in the closed diag-line subject enum, beside claude-child, for an adapter's child that is not Claude. The process-start line of the claude child, its env_kept and env_stripped_known fields, is the subject's precedent.
@task_item n=3 part=needs
New words for the kinds an adapter's emitter reports, and new words in the parser enum of the parse-rejected event. vt100-feed and the MCP stdin oversize parse-rejected line are the existing parser words.
@task_item n=4 part=needs
The code's event-kind enum (the normalised event kinds) and the schema's event enum stay equal, held by a new test. Event kinds are added only in viola-core and stay agent-neutral.
@task_item n=5 part=needs
A schema-equals-code check has a pattern to follow: config keys equal the config schema. The new equality test reads both sides, the compiled enum and the schema file, and fails on any word that only one side has.
@task_item n=6 part=needs
New wire words are kebab-case enum values. Any field name is snake_case. Wire enums are closed sets, and an unparseable external value reads as unknown.
@task_item n=7 part=needs
The vocabulary enters through Decisions Log entries of the masters that own it: the diag-line contracts and the resource registry. Each new word is one admitted row.
@task_item n=8 part=needs
Whether a word may enter the schema ahead of any emitter is left to research: only the claude adapter exists, and a closed schema word no build emits is a standing concern. The chunk records which words have a witness now and which name a kind no code emits yet.
@task_item n=9 part=needs
No emitter and no new runtime path. obs_event! remains the only event emitter, and no hidden emit verb, generic worker start or other profile comes into this chunk.
@task_item n=10 part=needs
The Claude shapes stay isolated: viola-agent-claude is not widened, no Claude payload shape leaves that crate, and the adapter contract stays Claude-first behind one agent adapter contract. A second driven agent comes as a sibling crate.
@task_item n=11 part=needs
The diagnostics floors stand: codes-only process logs per role, content-bearing detail only in the instance, the never-log floor, and default-deny for log fields. A new role or subject carries no content field.
@task_item n=12 part=needs
The diag-line format contract and the versioned-tolerant own formats: an added enum word must leave older lines readable and keep mixed-version tolerance. The question of whether the v1 schema takes the words in place is for research.
@task_item n=13 part=needs
The flaky case waits for the session-start record. That record arrives through the SessionStart hook on the sync spine tier, which waits for the wrapper's append within the spine deadline, fails open and loses the event rather than the turn. Research reads what writes the record, and whether the failed run's log names a hook fail-open detail, a deadline or a late append.
@task_item n=14 part=needs
Root test waits share one bound, and the wait report is kept on failure. A mend that only lengthens a wait is no mend: it goes to the overseer as a fork, with its measurement.
@task_item n=15 part=needs
A cause is accepted only with a case that fails for that cause on today's tree, built against the fake agent and its test seams (pump delay, hook panic). The red is never re-run for green, and it is compared against the two earlier measured flake classes.
@task_item n=16 part=needs
Host bounds: no real claude or other agent CLI, no live rig arm, no window and no mutation run. Real CLI probes run only locally, and CI runs on ubuntu against the fake agent. Where no reading reaches a cause without a live run, the item stays open as a residual naming its kept home and the role file's line.
@task_standing n=1
convention: each new test runs in its own isolated viola home, cleaned by its owner record
home: established-decisions · occupied-resources
@task_standing n=2
convention: a test gated to an OS names its reason, and no test gate names another OS
home: cross-cutting-patterns
@task_standing n=3
convention: new code and tests pass formatting and clippy with warnings denied, with no print or dbg macros and no tracing level macros
home: build-system · project-directory-structure
@task_standing n=4
convention: an end-to-end run shows zero panic lines, and the coverage floors hold
home: project-directory-structure · ci-cd-approach
@task_item n=1 part=not_needed
MCP tool contracts, MCP results and the MCP JSON-RPC errors: the chunk adds no tool and changes no MCP surface.
@task_item n=2 part=not_needed
Channel methods, channel frames, channel fault codes and the peer reply: no channel verb or frame changes.
@task_item n=3 part=not_needed
CLI verbs, CLI arguments and the per-verb exit codes and --json documents: no verb, flag or exit code is added.
@task_item n=4 part=not_needed
Wheel, send, paste, dialog-hold and answer decisions: the chunk touches no delivery or wheel behaviour.
@task_item n=5 part=not_needed
viola verify, the capability ledger rows, ledger stamps and the unclean-fixture refusals: the chunk probes nothing and records no fixture.
@task_item n=6 part=not_needed
The Hyprland compositor seam, window and focus decisions, and their seam errors: no window work.
@task_item n=7 part=not_needed
Instance snapshot fields, the board, the list payload and session liveness: the chunk writes no state field.
@task_item n=8 part=not_needed
Revive, adopt, up, switch and the trust writer code words: no start or resume path changes.
@task_item n=9 part=not_needed
Plugin install, the pinned copy and the embedded plugin decisions: nothing is installed or pinned.
@task_item n=10 part=not_needed
Release tooling, deployment, hosting and the absences of daemon, database and graphical frontend: out of the chunk's reach.
