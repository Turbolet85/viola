@task_prose part=chunk
Builds one agent adapter contract: every agent-specific decision a wrapped session makes (default program, environment strip, launch arguments, the optional plugin, hook parsing, readiness mode, resume arguments) is reached through that one seam by run, hook, revive, up and the MCP server (v3-01).
Claude is the first and only adapter built: the existing viola-agent-claude crate answers for claude sessions behind the contract.
The root binary and viola-mcp stop naming Claude behaviour directly; what they take from viola-agent-claude becomes a contract method or stays Claude-only behind the adapter (plugin dir, version gate, verify ledger, hook shapes).
The contract lands either as a new crate (viola-agent) or as a module of an existing crate, a fork priced at P3; a new crate stands under cargo deny, the tokio ban, the sync-crates list and the fake-agent test seam.
Re-measures at P3 the import sites of viola_agent_claude in the root binary and the viola-mcp dependency on it; re-asserts no behaviour change for claude sessions by the whole existing suite green with no expectation edited.
@task_file n=1 path=crates/viola-agent-claude/src/lib.rs mark=edits
what: viola-agent-claude, the one Claude agent crate holding the Claude payload shapes, launch flags, env strip, hook parsing and dialog answer parse — becomes the Claude adapter behind the contract
@task_file n=2 path=crates/viola-agent-claude/Cargo.toml mark=edits
what: viola-agent-claude's manifest, its dependencies and its fake-agent feature — edits: its dependency on the contract where the contract is a new crate
@task_file n=3 path=crates/viola-mcp/Cargo.toml mark=edits
what: viola-mcp's manifest, the MCP server crate that depends on viola-agent-claude for the dialog answer parse and the typed-text normalisation — edits: its dependency on viola-agent-claude, replaced by the contract
@task_file n=4 path=Cargo.toml mark=edits
what: the workspace manifest, the flat Cargo workspace with the bin at the root and its third-party version pins — edits: workspace members and [workspace.dependencies] where a crate is added
@task_file n=5 path=deny.toml mark=edits
what: the cargo-deny dependency policy: licence allowlist, crates.io-only sources, bans
@task_file n=6 path=deny-sync.toml mark=edits
what: the tokio ban over the sync crates, the cargo-deny policy proving sync crates tokio-free
@task_file n=7 path=scripts/sync-crates.txt mark=edits
what: the sync-crates list, the crates that must compile without tokio — edits: the list entry for a new contract crate
@task_file n=8 path=scripts/channel-tokio-free.sh mark=edits
what: the check that viola-channel and the sync crates compile tokio-free without their feature
@task_item n=1 part=needs
The adapter contract itself: one seam carrying default program, environment strip, launch arguments, optional plugin, hook parsing, readiness mode and resume arguments, reached by run, hook, revive, up and the MCP server.
@task_item n=2 part=needs
The decision that viola is Claude-first with one agent crate and no adapter trait, and the decision that a second driven agent comes as a sibling crate: the chunk introduces the contract this rule withheld, with Claude its only adapter.
@task_item n=3 part=needs
The crate dependency direction: viola-core depends on no viola crate, viola-pty knows no agent, the root bin consumes only normalised events, viola-mcp takes channel with tokio; where the contract lives and what depends on it must stay inside these rules.
@task_item n=4 part=needs
Claude-specific shapes isolated in one crate: Claude payload shapes, Claude flag literals and hook shapes stay in viola-agent-claude; no crate outside the adapter, the MCP server included, names a Claude behaviour.
@task_item n=5 part=needs
viola-agent-claude does no file I/O: the adapter's contract methods stay pure; the plugin dir, version gate, verify ledger and stamps reads stay where their file I/O lives today.
@task_item n=6 part=needs
The child launch through the adapter: the compiled default launch pair, the recorded launch pair and logged session id on the child's argv, --plugin-dir, --resume and --fork-session, and viola resolving the child program itself, carried as contract methods with values unchanged.
@task_item n=7 part=needs
The child environment strip through the adapter: inherited CLAUDE names stripped by name only, claude_env_keep from config.json, the VIOLA_BIN, VIOLA_DIR, VIOLA_NAME and PATH set on the child, and the process-start line's env_kept and env_stripped_known, all unchanged.
@task_item n=8 part=needs
Hook parsing through the adapter: the hook to kind map, the hook tiers, hook output produced by one crate, exec-form hooks, hooks failing open and never writing stderr, and normalised event kinds added only in viola-core.
@task_item n=9 part=needs
The MCP server's Claude needs routed through the contract: the dialog answer parse and the typed-text normalisation viola-mcp takes from viola-agent-claude today, and the MCP list reading claude agents, with MCP tool results unchanged.
@task_item n=10 part=needs
Readiness mode through the adapter: the vt100 pre-send readiness gate, compiled screen signatures and gate timings, the partial gate and transport-only degrade on an unverified CLI, the version gate's strict stamps read; these stay Claude-only behind the adapter.
@task_item n=11 part=needs
Revive and up through the adapter: revive hands the recorded pair and resumes in place through the start path, up re-opens gone instances parents first; their resume arguments come from the contract.
@task_item n=12 part=needs
The optional plugin through the adapter: the plugin compiled into the binary, loaded only into wrapped sessions, the installed plugin carrying MCP only, and the pinned copy of the binary and plugin, kept Claude-only behind the adapter.
@task_item n=13 part=needs
No behaviour change for claude sessions: every existing claude test, ledger row and stamp reads as before; the proof is the whole existing suite green with no expectation edited, and a test whose expectation must move is named with why.
@task_item n=14 part=needs
A new contract crate stands under the dependency rules: cargo-deny licences, crates.io-only sources and bans, the tokio ban over sync crates, the sync-crates list, third-party versions pinned in the workspace, and a fake-agent feature on each named member crate.
@task_item n=15 part=needs
The crate naming register and the crate graph's name rows: a new contract crate takes the viola- prefix and is named in the plan's expected amendments for the wrap, the masters left unamended by the phase.
@task_item n=16 part=needs
The contract is shaped for later adapters and selection without their behaviour: the recorded agent kind, launch profiles and adapter diagnostics words are not built, so the contract adds no wire value, event kind, CLI flag or config key.
@task_item n=17 part=needs
Errors in the contract crate or module: thiserror one enum per crate with messages interpolating nothing, nutype errors not folded, anyhow only in the root bin.
@task_item n=18 part=needs
Tests reach the adapter through the fake agent: CI on ubuntu-latest against the fake agent, the fake agent named after --, the fake-agent test seam variables; no live claude, no live round, no mutation run in this chunk.
@task_item n=19 part=needs
A recurrence of the hung viola open case in this chunk's CI is read by its residual's rule: read the kept home and the wrapper's process log, name the cause, then mend, with no retry rule and no loosened watch.
@task_item n=20 part=needs
Sizing: if moving every import site behind the contract does not fit one implement window, a split is proposed with its sizes, the first part planned alone.
@task_standing n=1
convention: a new crate is named by the crate naming rule with the viola- prefix and standard Rust naming
home: conventions
@task_standing n=2
convention: a new workspace crate carries one thiserror error enum of its own, its messages interpolating nothing
home: conventions
@task_standing n=3
convention: a new member crate passes cargo-deny (licence allowlist, crates.io sources, banned features, no C-building or telemetry crates) and takes its third-party versions from the workspace pins
home: build-system
@task_standing n=4
convention: a new sync crate is tokio-free and joins the sync-crates list its ban is proven over
home: build-system
@task_standing n=5
convention: every new module is reached from its crate root, no orphan module, and no print macros or tracing level macros in it
home: build-system
@task_standing n=6
convention: a new named member crate carries the fake-agent feature, and its test seams stay out of product builds
home: occupied-resources
@task_standing n=7
convention: each new test runs in its own isolated viola home against the fake agent, never a live claude
home: established-decisions
@task_standing n=8
convention: an OS-gated new test names its reason, and no test gate names another OS
home: cross-cutting-patterns
@task_standing n=9
convention: new insta snapshots run in check mode only
home: project-directory-structure
@task_item n=1 part=not_needed
The Hyprland window seam, viola open and focus, window placement and the terminal fleet console: the chunk reshapes no window behaviour.
@task_item n=2 part=not_needed
Release and deployment: the dist release workflow, the release build contents, local cargo install and publishing; the chunk ships no release.
@task_item n=3 part=not_needed
Wheel, link and pause semantics: the wheel claim and release, link and unlink recording, pause, and their channel methods, refusals and exit codes; the seam moves no wheel or link logic.
@task_item n=4 part=not_needed
The wrapper channel wire: frame envelope, protocol version bump rule, fault codes, MAX_FRAME and endpoint naming; the contract adds no frame or method.
@task_item n=5 part=not_needed
Snapshot and events log storage: the instance snapshot fields, snapshot envelope, replay rules and events log never rotated; the chunk adds no field and changes no record.
@task_item n=6 part=not_needed
Weekly fuzz and advisory runs, the perf job and mutation testing at the epoch boundary: no scheduled job or mutation run belongs to this chunk.
@task_item n=7 part=not_needed
The design-philosophy and project-wide absences: no database, broker, daemon, network port, graphical frontend, mobile view, model API calls or hosting; the seam adds none of them.
