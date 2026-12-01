@task_prose part=chunk
Builds one agent adapter contract (v3-01): every agent-specific decision a wrapped session makes is reached through one seam by run, hook, revive, up and the MCP server.
Claude is the first and only adapter built; the existing Claude agent crate answers for claude sessions behind the contract.
The root binary and the MCP server crate stop naming Claude behaviour directly; what they take today is carried by a contract method or stays Claude-only behind the adapter.
Any new crate the seam adds (a contract crate or a module of an existing crate, priced at P3) stands under cargo deny, the tokio ban, the sync-crates list and the fake-agent test seam.
No behaviour change for claude sessions: the whole existing suite is re-run green with no expectation edited; the import sites are re-measured at P3.
@task_file n=1 path=src/ mark=edits
what: the root viola binary — the import sites of the Claude agent crate behind run, hook, revive and up — edits: every import site of the Claude agent crate, moved behind the adapter contract
@task_file n=2 path=crates/viola-mcp/Cargo.toml mark=edits
what: the MCP server crate's manifest, which depends on the Claude agent crate for the dialog answer parse and the typed-text normalisation — edits: its dependency on the Claude agent crate
@task_file n=3 path=crates/viola-agent-claude mark=edits
what: the Claude agent crate — default program, environment strip, launch arguments, plugin, hook shapes, version gate, verify ledger — becoming the Claude adapter behind the contract
@task_file n=4 path=deny.toml mark=edits
what: the cargo deny supply-chain gate — licences, sources, bans — where a new crate is added
@task_file n=5 path=deny-sync.toml mark=edits
what: the tokio ban over the sync crates — edits: the ban's entry for a new sync crate
@task_file n=6 path=scripts/sync-crates.txt mark=edits
what: the sync-crates list the tokio ban rules over — edits: the list's entry for a new sync crate
@task_file n=7 path=scripts/channel-tokio-free.sh mark=edits
what: the check that the channel crate's normal graph is tokio-free and that sync crates build without tokio
@task_file n=8 path=Cargo.toml mark=edits
what: the workspace manifest — workspace members and dependencies — edits: the workspace dependencies entry where a crate is added
@task_item n=1 part=needs
The adapter contract itself: one seam carrying default program, environment strip, launch arguments, the optional plugin, hook parsing, readiness mode and resume arguments, reached by run, hook, revive, up and the MCP server (v3-01).
@task_item n=2 part=needs
Claude as the only adapter: the Claude agent crate alone answers for claude sessions behind the contract; plugin directory, unverified-CLI version gate, verify ledger and hook payload shapes stay Claude-only behind the adapter.
@task_item n=3 part=needs
No crate outside the adapters names a Claude behaviour, the MCP server included: the MCP server's dialog answer parse and typed-text normalisation are reached through the contract or kept behind the adapter (v3-01 acceptance).
@task_item n=4 part=needs
The restructure's invariant: the moved units — child program default, CLAUDE* environment strip, launch arguments and settings, plugin rewrite on start, hook payload parse and decision bodies, readiness gate, revive's resume arguments, the MCP answer parse and typed-text normalisation — keep what they do; held by the whole existing suite green with no expectation edited, ledger rows and verify stamps reading as before; any expectation that must move is named with why.
@task_item n=5 part=needs
A new crate the seam adds passes the cargo deny supply-chain gate (licences, sources, bans) with no advisory ignored.
@task_item n=6 part=needs
A new sync crate joins the sync-crates list and the per-crate tokio ban, builds without tokio and compiles alone without features; the channel crate's normal graph stays tokio-free.
@task_item n=7 part=needs
Crate graph rules a new crate must stay inside: one test-only workspace member, the release build carries viola only, versions taken from one workspace dependency source.
@task_item n=8 part=needs
The fake-agent feature's test seam: a new or changed member declares the fake-agent feature where mutated, and the fake agent keeps serving the claude boundary held to its recorded verify fixtures.
@task_item n=9 part=needs
Tests of the seam run against the fake agent only: no real claude, agy, pi or hermes, no live rig arm, no mutation run, no window in this chunk; real CLI stays local-only and never in CI.
@task_item n=10 part=needs
How a test reaches a moved unit: unit tests inline in the crate the unit now lives in, test doubles only at product seam traits, tests through public behaviour, no mocking of code not owned.
@task_item n=11 part=needs
Where moved and new modules may live: no orphan modules, clippy warnings and format drift fail the build.
@task_item n=12 part=needs
Coverage over the workspace rollup includes the new or moved code; the coverage threshold is never lowered nor the ignore regex widened to absorb the move.
@task_item n=13 part=needs
A recurrence in this chunk's CI of the hung open case is read by its residual's rule: read the kept test home and the wrapper's process log, name the cause, then mend — no test retry, no loosened wait.
@task_item n=14 part=needs
The seam is shaped for later entries (agent selection and recorded kind, launch profiles, adapter diagnostics words, generic bridge, emit) but carries none of their behaviour.
@task_item n=15 part=needs
If moving every import site behind the contract does not fit one implement window, a split is proposed with its sizes and only the first part planned.
@task_standing n=1
convention: each new test function follows the test function naming rule and, as a unit test, lives inline in its module
home: 2-test-strategy
@task_standing n=2
convention: each new test creates its own fresh private home and reads no host claude session
home: 7-test-data-fixtures · test-data-fixtures
@task_standing n=3
convention: each new test uses literal oracles, waits on logged events with no sleep or retry, and runs in parallel without shared mutable state
home: 11-test-anti-patterns-never-do-these
@task_standing n=4
convention: each new deny ban a new crate adds has its own negative probe
home: ci-integration
@task_standing n=5
convention: each new workspace member declares the fake-agent feature and its mutants are tested by its own package
home: 5-command-implementation
@task_item n=1 part=not_needed
Harness session record, status document, status state and pid-file contracts: the chunk changes no harness command or record.
@task_item n=2 part=not_needed
Gated live readings and live rig rows (window placement and raise, console view and actions, adopt, KR arms, R2 refusals): the chunk holds no live round.
@task_item n=3 part=not_needed
Mutation run verdict and harness run mutants contracts: no mutation run is part of this chunk.
@task_item n=4 part=not_needed
CI artifact contracts, workflow audit, action SHA pinning and least workflow permissions: the chunk adds no workflow and no CI job.
@task_item n=5 part=not_needed
Console, link and unlink methods, list board and open contracts: the chunk does not reshape those verbs.
@task_item n=6 part=not_needed
Wrapper channel JSON-RPC error bodies, peer euid admission and socket permission rows: the chunk does not reshape the channel.
