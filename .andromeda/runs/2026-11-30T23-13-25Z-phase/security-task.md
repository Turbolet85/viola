@task_prose part=chunk
Builds one agent adapter contract: every agent-specific decision a wrapped session makes (default program, environment strip, launch arguments, optional plugin, hook parsing, readiness mode, resume arguments) is reached through that one seam by run, hook, revive, up and the MCP server.
Claude is the first and only adapter built: the existing Claude adapter crate answers for claude sessions behind the contract; the root binary and the MCP server stop naming Claude behaviour directly.
Claude-only parts (plugin dir, version gate, verify ledger, hook shapes) stay behind the adapter; a new contract crate or a module of an existing crate is a fork priced at P3.
Any new crate stands under the dependency rules (cargo deny, the tokio ban over the sync-crates list, exact pins) and the fake-agent test seam.
Re-measures at P3 the root binary's Claude import sites and the MCP server's dependency on the Claude adapter; proves no behaviour change by the whole existing suite green with no expectation edited.
@task_file n=1 path=src mark=edits
what: the root viola binary — run, hook, revive, up and the MCP entry — the import sites of the Claude adapter crate — edits: every Claude import site, moved behind the adapter contract
@task_file n=2 path=crates/viola-mcp/Cargo.toml mark=edits
what: the MCP server crate's manifest, its dependency on the Claude adapter crate (the dialog answer parse and the typed-text normalisation) — edits: that dependency
@task_file n=3 path=crates/viola-agent-claude mark=edits
what: the Claude adapter crate — becomes the Claude adapter behind the contract
@task_file n=4 path=Cargo.toml mark=edits
what: the workspace manifest and its exact-pinned workspace dependencies — edits: the workspace members and workspace dependencies where a crate is added
@task_file n=5 path=deny.toml mark=edits
what: the cargo deny gate on the root graph — licence allow list, crates.io-only sources, bans — edits: entries where a new crate is added
@task_file n=6 path=deny-sync.toml mark=edits
what: the tokio ban over the sync crates — edits: entries where a new sync crate is added
@task_file n=7 path=scripts/sync-crates.txt mark=edits
what: the sync-crates list the tokio ban reads — edits: the list, where a new sync crate is added
@task_file n=8 path=scripts/channel-tokio-free.sh mark=edits
what: the check that the sync crates are free of tokio — edits: the crates it walks, where a new sync crate is added
@task_item n=1 part=needs
The adapter contract itself: one seam carrying the default program, the child environment strip, the launch arguments, the optional plugin, the hook payload parsing, the readiness mode and the resume arguments, called by run, hook, revive, up and the MCP server; Claude the only adapter behind it.
@task_item n=2 part=needs
Restructure invariant: the units moved behind the contract (claude program resolution from PATH, the parent identity and CLAUDE credential strip with claude_env_keep, the launch pair and session id argv, the plugin files rewritten each start, the tolerant fail-open hook parse with closed security fields, input box readiness from compiled literals, revive's resume arguments, the version gate with its strict stamps read, the verify ledger, and the MCP server's dialog answer parse and typed-text normalisation) each keep what they do; the whole existing suite green with no expectation edited holds them, and any expectation that must move is named with why.
@task_item n=3 part=needs
Where Claude values may live: Claude-specific checks and classes (the effort-word check, API-error classes, harness prefix literals, verify screen literals) stay inside the Claude adapter crate; the contract crate or module names no Claude behaviour and exposes no Claude value.
@task_item n=4 part=needs
Shared validators (names, paste text, frame cap) stay in the one core crate; the contract re-implements none and the adapter calls the same functions the CLI, MCP server and wrapper call.
@task_item n=5 part=needs
The MCP server stops depending on the Claude adapter crate: what it takes from it (dialog answer parse, typed-text normalisation) reaches it through the contract, with its rmcp feature set unchanged and no rmcp HTTP or auth feature pulled in by the new dependency.
@task_item n=6 part=needs
A new crate added by the seam stands under the cargo deny gate on the root graph: crates.io as the only source, the closed licence allow list, no C-building crates, no licence exception for an absent crate.
@task_item n=7 part=needs
A new crate or new dependency carries exact third-party pins through the workspace dependencies and passes manual dependency update review; no unbounded JSON depth feature enters the graph.
@task_item n=8 part=needs
The tokio ban: a new sync crate (the contract, if it is a crate) joins the sync-crates list and stays tokio-free, checked by the tokio-free script and the sync deny config.
@task_item n=9 part=needs
The fake-agent feature's test seams: any seam the contract or the adapter needs for tests lives only under the fake-agent feature, is compiled out of release, and the release check refuses a test-only feature in a release target; test-support stays development-only.
@task_item n=10 part=needs
No crate is published: a new crate is marked unpublishable like the rest of the workspace.
@task_item n=11 part=needs
The contract adds no environment read, config key, flag or listener of its own; a new seam or environment read needs its log entry, and nothing it adds can switch off a control.
@task_item n=12 part=needs
Error handling in moved and new code: fixed error display messages that interpolate no paths, pids, ids or upstream text, the error-enum convention and its named exceptions, full detail only in diagnostics.
@task_item n=13 part=needs
The zero-panics gate with its single exemption holds over the new crate or module and every moved unit; screen parsing stays inside its panic catch.
@task_item n=14 part=needs
No live start: proof runs on the fake agent with no real claude CLI in CI, no secrets, tests on their own home; no live arm of a live-round script is run.
@task_item n=15 part=needs
Child spawning moved behind the adapter keeps trusting PATH for the program, resolves the absolute program itself, spawns directly with no shell and launches nothing as root.
@task_item n=16 part=needs
Master rows the seam reaches (crate graph, dependency and deny rules, sync list, tokio ban, fake agent) are named as expected amendments for the wrap; the phase amends no master.
@task_standing n=1
convention: every new test runs under its own home, never the user's viola home or Claude home
home: secret-management
@task_standing n=2
convention: every new test seam sits only under the fake-agent feature
home: security-anti-patterns
@task_standing n=3
convention: every new crate is unpublishable, built locally from source
home: threat-model-summary
@task_standing n=4
convention: every new dependency is exact-pinned, crates.io-sourced and inside the deny graph
home: dependency-security
@task_standing n=5
convention: every new error type follows the error-enum convention with fixed display messages
home: error-handling
@task_item n=1 part=not_needed
Channel peer authentication: socket directory checks, peer euid checks, server verification before a frame, socket modes and bind rules; the seam reshapes no channel endpoint.
@task_item n=2 part=not_needed
Wrapper channel method contracts, channel frame params and channel error codes; no channel method is added or changed.
@task_item n=3 part=not_needed
Live-round rig rows (credentials copy, arms that keep attributes, kept stamps, network-closed arms, own-pty keying) and live plugin-install rounds; this chunk runs no live round.
@task_item n=4 part=not_needed
Board and list rows (board re-parse of launch pair, lineage, window, colour facts, whole-board refusal); the board is not reshaped.
@task_item n=5 part=not_needed
Console rows (key reader, editing line, action children, diagnostics lines); the console is not reshaped.
@task_item n=6 part=not_needed
Window and focus rows (Hyprland recorder, window step, focus ancestry, open's terminal spawn and argument allowlist); open and window placement are not reshaped.
@task_item n=7 part=not_needed
Link and unlink rows, release-from-driver guard, pause and release from rows; these verbs are not reshaped.
@task_item n=8 part=not_needed
CI workflow rows: actions pinned by SHA, least workflow permissions, zizmor, artifact canary scan, scheduled fuzzing and advisory runs, no CI job being added.
@task_item n=9 part=not_needed
Release stage rows: dist, attestations, signed self-update, rust-cache in release; no release stage exists or is added.
@task_item n=10 part=not_needed
Fuzz workspace rows (its lockfile, nightly pin, exemption from the root deny graph); the fuzz workspace is not touched.
@task_item n=11 part=not_needed
Agent selection, recorded agent kind, launch profiles, adapter diagnostics words, the generic bridge, viola emit and other adapters; later entries, out of scope.
@task_item n=12 part=not_needed
Event log growth, rotation and torn-line rows; the event store is not reshaped.
@task_item n=13 part=not_needed
Absences of hosting, network listeners, databases, uploads, webhooks, accounts and regulated data; nothing here adds such a surface.
