@task_prose part=chunk
Builds one agent adapter contract that carries every agent-specific decision a wrapped session makes: default program, environment strip, launch arguments, optional plugin, hook parsing, readiness mode and resume arguments.
`run`, `hook`, `revive`, `up` and the MCP server reach those decisions only through the seam. Claude is the first adapter and the only one this chunk builds; the existing Claude agent crate answers for claude sessions behind it.
The root binary and the MCP server crate stop naming Claude behaviour directly. Each piece moves onto a contract method or stays Claude-only behind the adapter: the plugin dir, the version gate, the verify ledger and the hook shapes.
Claude sessions behave exactly as before. The proof is the whole existing suite green with no expectation edited. Any new crate stands under the dependency rules, and P3 re-measures the import sites in the root binary and the MCP server crate.
@task_file n=1 path=src mark=edits
what: the root binary's call sites into the Claude agent crate, behind run, hook, revive, up and the CLI verbs (route measured 36 files, 87 lines; re-measured at P3) — edits: the import sites of the Claude agent crate
@task_file n=2 path=crates/viola-mcp/Cargo.toml mark=edits
what: the MCP server crate's manifest, which depends on the Claude agent crate for the dialog answer parse and the typed-text normalisation — edits: its dependency on the Claude agent crate
@task_file n=3 path=crates/viola-agent-claude mark=edits
what: the Claude agent crate (launch, environment strip, plugin, hook parsing, readiness, resume, version gate, verify ledger), which becomes the Claude adapter behind the contract
@task_file n=4 path=deny.toml mark=edits
what: the cargo deny rules (licences, sources, bans) that a new crate stands under
@task_file n=5 path=deny-sync.toml mark=edits
what: the tokio ban over the sync crates
@task_file n=6 path=scripts/sync-crates.txt mark=edits
what: the sync-crates list that the tokio ban reads — edits: an entry for any new seam crate
@task_file n=7 path=scripts/channel-tokio-free.sh mark=edits
what: the tokio-free channel check over the sync crates
@task_file n=8 path=Cargo.toml mark=edits
what: the workspace manifest — edits: its workspace dependencies table and members, where a crate is added
@task_item n=1 part=needs
The restructure's invariant covers the units the chunk moves behind the contract: the claude default program, environment strip, launch arguments, plugin, hook parsing (with the hook event and dialog calls' refusals), readiness detection, resume arguments, the dialog answer parse and typed-text normalisation the MCP server uses, the version gate and the verify ledger. Each one keeps doing what it does now for claude sessions. The existing test suite holds them, green with no expectation edited, and any test whose expectation must move is named with the reason.
@task_item n=2 part=needs
A new contract crate, or the contract module, is an internal crate with no user-facing output. Like the other internal crates, it is not assertable for a11y; its proof is crate tests, not output-discipline cases.
@task_item n=3 part=needs
Readiness mode moves behind the adapter. The Claude adapter's readiness keeps the compiled shapes over the screen signatures and parses no screen content beyond those signatures. The boundary check never inspects claude content.
@task_item n=4 part=needs
Hook parsing and the claude agents read move behind the adapter. The claude agents read still fails open, and the hook-call refusals keep their order: the strict-modes refusal before any write and the socket-directory refusal before any frame.
@task_item n=5 part=needs
Any error type the contract or adapter adds follows the error rules. Its thiserror messages interpolate nothing, every error body has a writer and a witness, and a fault carries no hint.
@task_item n=6 part=needs
Any diagnostic the seam emits goes to the run log under the log identity tags (process, service_name) and never reaches the terminal. The wrapped TUI gets zero viola bytes.
@task_item n=7 part=needs
The proof runs in CI with no skips and zero flakiness: no retry rule and no loosened watch. A gate breach fails the build fail-fast, and the gate requires coverage and doctest.
@task_item n=8 part=needs
No live start: no real agent, no live arm of a round script, no window and no mutation run. Live readings never gate, and the chunk's checks are the recorded, non-live suite only.
@task_item n=9 part=needs
The mutation audit covers invariants held in crate tests. Tests that move with the Claude crate's code into the adapter, or into a new contract crate, stay within reach of that audit.
@task_item n=10 part=needs
Fixed CLI strings, reason codes and refusal layouts that run, revive, up and hook print stay pinned by their literals. Moving their source behind the adapter changes no printed word.
@task_standing n=1
convention: each new test runs inside the existing test suites under nextest. An a11y failure is a nextest failure, and no separate a11y driver or suite is added.
home: bootstrap-phases-derive-for-route-setup-project · 9-ci-integration
@task_standing n=2
convention: each new test is deterministic, with zero flakiness and no retries, and the CI test gate allows no skips
home: 10-slo-invariants-a11y-budgets · 1-a11y-scope-summary
@task_standing n=3
convention: each new error type's thiserror message interpolates nothing, and each error body has a writer and a witness
home: cognitive-accessibility
@task_standing n=4
convention: each new log line carries the log identity tags and stays off the terminal
home: a11y-scope-summary
@task_item n=1 part=not_needed
The list board's colour, SGR, bold, dim and truncation rules, and the visual design verification areas: the seam prints nothing new to the board.
@task_item n=2 part=not_needed
The screen-reader targets and manual Orca or keyboard passes: the chunk adds no output, and the manual passes gate nothing.
@task_item n=3 part=not_needed
The fleet console's keyboard navigation, key labels, editing line and key-trap rules: the chunk does not touch the console.
@task_item n=4 part=not_needed
The help, link and unlink, switch, wait and revive list output contracts: the chunk does not reshape those verbs' output.
@task_item n=5 part=not_needed
Agent selection with --agent, the recorded kind, launch profiles, the diagnostics words for adapters, the generic bridge, viola emit and the other agents' profiles: they are later entries, and this chunk shapes the seam without their behaviour.
@task_item n=6 part=not_needed
The absences of a web or graphical frontend, a rendered page, a touch surface and internationalization, and the structured violation JSON rows: nothing in the chunk reaches them.
