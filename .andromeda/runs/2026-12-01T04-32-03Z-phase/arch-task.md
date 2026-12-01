@task_prose part=chunk
Adds `--agent claude|generic|agy` to `viola run`, `viola open` and `viola hook`, `claude` the default; a call that names no agent behaves exactly as before.
An unknown agent word is refused before anything starts: before any home read, log, pin, spawn or frame.
Each started instance records its agent kind in its snapshot and in its events log; an older snapshot or log without a kind replays as `claude` with nothing else changed.
Only the `claude` adapter exists; what `generic` and `agy` do here (a closed refusal word or a flag set grown entry by entry) is P3's decision.
Re-asserts that every existing `claude` test stays green with no expectation edited, and that readers of the snapshot and log keep their output unchanged for a `claude` instance.
@task_file n=1 path=src/cmd/ mark=edits
what: the CLI verb definitions (clap) and dispatch of the root binary — edits: the run, open and hook argument definitions and dispatch, and open's closed argv to the `viola run` it spawns in its terminal
@task_file n=2 path=src/run/ mark=edits
what: the wrapper's start path (the run start order up to the child spawn) — edits: where the agent kind enters the snapshot and the launch event appended to the events log
@task_file n=3 path=crates/viola-state/ mark=edits
what: the state crate: the instance snapshot shape and writer, snapshot replay from the events log (`read_snapshot_or_replay`), the event line, and the board read model — edits: the snapshot shape, its replay, the events-log line that carries the kind
@task_item n=1 part=needs
The CLI surface of run, open and hook: a new `--agent` flag with a closed set of words and `claude` as its default, written to the CLI flag and subcommand style and parsed by clap; the CLI verb and CLI argument contracts of run, open and hook gain the flag.
@task_item n=2 part=needs
An unknown agent word is a usage refusal (exit 2) raised before any home read, strict-modes check, log open, pin, spawn or frame; its place relative to the existing exit-2 usage refusals is read at P3.
@task_item n=3 part=needs
`viola open` spawns its terminal with a closed argv to `viola run`; that argv must carry the chosen agent through, with no shell and no PATH search, and open's exit codes stay as they are.
@task_item n=4 part=needs
`viola hook` takes the flag; the hook's exit and body contract, its fail-open stance, its silence on stderr and its exit-0 paths for an untrusted or missing instance stay exactly as they are for a hook call naming no agent.
@task_item n=5 part=needs
The instance snapshot gains the agent kind: a new field in the snapshot written through the one atomic snapshot writer, its JSON field name snake_case and its value a kebab-case wire enum, absent optional fields omitted on write and missing read the same as null.
@task_item n=6 part=needs
The events log carries the kind on the wrapper-appended launch event line (its event data); no new normalised event kind is added outside viola-core, appends stay one write per line, and the log is never rewritten.
@task_item n=7 part=needs
Snapshot replay recovers the kind only from log-derived fields; a snapshot or log written before the version, with no kind, replays as `claude` with nothing else changed, and replay writes no file.
@task_item n=8 part=needs
Own formats stay versioned-tolerant across mixed versions: an older reader meets a snapshot or log line carrying the new field, a newer reader meets one without it; whether the snapshot envelope or protocol version bumps follows the version bump rule.
@task_item n=9 part=needs
The agent kind's type and its home: the agent contract crate `viola-agent` or `viola-core`, held to the crate dependency direction (viola-agent depends only on viola-core, viola-core on no viola crate, the state crate and board read model Claude-free); OF-3 stands, kept a path change either way, and the second-agent sibling-crate decision stands unamended.
@task_item n=10 part=needs
Claude-first behind one agent adapter contract: only the `claude` adapter exists; `generic` and `agy` either refuse with a word from the closed refusal set or are kept out of the flag's closed set, decided at P3 and named against each master row it reaches.
@task_item n=11 part=needs
Readers of the snapshot and events log keep their output unchanged for a `claude` instance: `list --json` and its list payload items, the MCP list item, revive (its recorded pair and single snapshot read), up, and the console board.
@task_item n=12 part=needs
Every existing `claude` test stays green with no expectation edited; recorded insta snapshots are checked, never re-accepted.
@task_item n=13 part=needs
New and changed errors follow the per-crate error rule: one thiserror enum per crate, anyhow only at the root binary's edge, messages interpolating nothing; a validated kind word may be a nutype newtype whose validation error stays out of the crate enum.
@task_item n=14 part=needs
Proof runs against the fake agent only: no live start of a real `claude`, `agy`, `pi` or `hermes`, no live arm of any rig script, no window, no mutation run.
@task_item n=15 part=needs
The carries stand unsettled: v3-01 is not claimed; the hook-order red on the one StopFailure cause case is recorded beside its carry and never re-run for green; the stale module doc of the agent-seam contract test is mended only if a step touches that test file.
@task_standing n=1
convention: each new test runs in its own isolated viola home, cleaned by its owner
home: established-decisions
@task_standing n=2
convention: each new test drives the fake agent, never a real claude CLI
home: ci-cd-approach
@task_standing n=3
convention: each new or changed source line passes formatting and clippy with warnings denied, with no print, dbg or tracing level macros
home: build-system
@task_standing n=4
convention: each new insta snapshot is checked in check mode only
home: project-directory-structure
@task_item n=1 part=not_needed
The capability ledger, its stamps envelope and `viola verify` with its probes, exit codes and refusal details: the chunk verifies no CLI version.
@task_item n=2 part=not_needed
Send, paste, the readiness gate, screen signatures and send confirmation: the chunk changes no typed text and no send path.
@task_item n=3 part=not_needed
The wheel, its claim, release and human take: untouched by an agent kind.
@task_item n=4 part=not_needed
Link, unlink, pause and switch, and their channel methods and CLI documents: no link or model switch changes here.
@task_item n=5 part=not_needed
Dialog answering: the dialog hold, answer response shapes, pending-dialog handling and the permission, plan and question event data.
@task_item n=6 part=not_needed
Trust writer code words and the trust record: no trust writing changes.
@task_item n=7 part=not_needed
The Hyprland compositor seam, its errors and focus: open's window handling is unchanged apart from the argv it hands to run.
@task_item n=8 part=not_needed
Plugin install, the marketplace tree and the plugin's MCP config: nothing about the plugin changes.
@task_item n=9 part=not_needed
Fuzzing, release builds, dist, and the weekly advisory and fuzz jobs: no job, target or release artefact is added.
@task_item n=10 part=not_needed
Launch profiles, diagnostics schemas, harness boot, hook shims or emit verbs for `generic` or `agy`: those are their own entries.
@task_item n=11 part=not_needed
MCP send, wait, answer and last tools and the MCP stdin bounds: only the MCP list item is read for unchanged output.
