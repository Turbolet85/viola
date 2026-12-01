@task_prose part=chunk
Builds one agent adapter contract through which run, hook, revive, up and the MCP server reach every agent-specific decision of a wrapped session.
Claude is the first and only adapter built: the existing Claude agent crate answers for claude sessions behind the contract.
The root binary and the MCP server stop naming Claude behaviour directly; what stays Claude-only (plugin dir, version gate, verify ledger, hook shapes) sits behind the adapter.
Any crate the seam adds stands under the dependency, deny, tokio-ban and sync-list rules; the import sites of the Claude crate are re-measured at P3.
@task_file n=1 path=src mark=edits
what: the root binary's import sites of the Claude agent crate (run, hook, revive, up and the rest of the CLI verbs) — edits: each import site, moved behind the adapter contract
@task_file n=2 path=crates/viola-mcp/Cargo.toml mark=edits
what: the MCP server crate's manifest, which depends on the Claude agent crate for the dialog answer parse and the typed-text normalisation — edits: its dependency on the Claude agent crate
@task_file n=3 path=crates/viola-agent-claude mark=edits
what: the Claude agent crate — becomes the Claude adapter behind the contract
@task_file n=4 path=Cargo.toml mark=edits
what: the workspace manifest — edits: the workspace dependencies table, where a crate is added
@task_file n=5 path=deny.toml mark=edits
what: the cargo deny rules (licences, sources, bans) a new crate stands under
@task_file n=6 path=deny-sync.toml mark=edits
what: the tokio ban's deny rules over the sync crates
@task_file n=7 path=scripts/sync-crates.txt mark=edits
what: the sync-crates list — edits: an entry for a new crate the seam adds
@task_file n=8 path=scripts/channel-tokio-free.sh mark=re-reads
what: the tokio-free check over the sync crates, re-run where a crate is added
@task_item n=1 part=needs
The restructure's invariant: the units moved behind the contract — default program, environment strip, launch arguments, the optional plugin, hook parsing, readiness mode, resume arguments — each does for claude sessions what it does today, held by the whole existing suite green with no expectation edited; a test whose expectation must move is named with why.
@task_item n=2 part=needs
The adapter contract as one seam: every agent-specific decision a wrapped session makes is reached through it by run, hook, revive, up and the MCP server, and no crate outside the adapters names a Claude behaviour.
@task_item n=3 part=needs
The viola run start path (the launch pair after the dashes, the default program, its start refusals and passed start output) reaches the program, environment and launch arguments through the adapter.
@task_item n=4 part=needs
The viola revive start path reaches the resume arguments and the session checks through the adapter, its preflight order and refusals as they stand.
@task_item n=5 part=needs
The viola up verb reaches agent launch and readiness mode through the adapter.
@task_item n=6 part=needs
The hook path: hook parsing and the hook shapes stay Claude-only behind the adapter; the PermissionRequest question stays answerable.
@task_item n=7 part=needs
The MCP server (its hidden verb and its tools answer, send, wait, last, list) takes the dialog answer parse and the typed-text normalisation through the contract and names no Claude behaviour.
@task_item n=8 part=needs
viola plugin install and the plugin dir stay Claude-only behind the adapter, its output and refusals unchanged.
@task_item n=9 part=needs
The version gate and the verify ledger of viola verify stay Claude-only behind the adapter.
@task_item n=10 part=needs
Indirect, through the contract: the seam is shaped for later adapters (agent selection, launch profiles, adapter diagnostics, harness boot) but carries none of their behaviour; no --agent flag or recorded kind is added.
@task_item n=11 part=needs
Indirect, through the dependency rules: a new crate passes cargo deny (licences, sources, bans), joins the sync-crates list and the tokio ban, enters the workspace dependencies, and keeps the fake-agent feature's test seam.
@task_item n=12 part=needs
Tests prove through the fake-agent seam only: no real claude, agy, pi or hermes, no live arm of a round script, no window, no mutation run.
@task_item n=13 part=needs
The import sites of the Claude crate are re-measured at P3 (the route measured 36 files and 87 lines); a split is proposed with its sizes where moving them all does not fit one implement window.
@task_item n=14 part=needs
No masters amended by the phase: the master rows the seam reaches (crate graph, dependency and deny rules, sync list, tokio ban, fake agent) are named as expected amendments for the wrap.
@task_item n=15 part=needs
A recurrence of the hung viola open case in this chunk's CI is read by its residual's rule: read the kept home and the wrapper's process log, name the cause, then mend — no retry, no loosened watch.
@task_standing n=1
convention: a new test reaches agent behaviour through the fake-agent seam, never a live agent, a window or a mutation run
home: surface-cli
@task_item n=1 part=not_needed
The web surface: viola renders no page and the chunk adds none.
@task_item n=2 part=not_needed
The terminal fleet console's decisions (frame floor, key line, redraw, off-loop reads, fleet body lines): the chunk does not reshape the console.
@task_item n=3 part=not_needed
The viola list board and its --json document, the BAY line, column widths, truncation, stale rows and links block: the chunk changes no board output.
@task_item n=4 part=not_needed
viola send output, the readback mirror and its vocabulary, the send refusals before any request: send wording and layout are not reshaped.
@task_item n=5 part=not_needed
viola wait and viola last output words, and turn-ended handling: not reshaped by the seam.
@task_item n=6 part=not_needed
viola link and unlink output, viola switch output, viola focus and viola open placement: no part of the adapter seam.
@task_item n=7 part=not_needed
The wheel verbs pause and release and their spoken phraseology: not agent-specific and not reshaped.
@task_item n=8 part=not_needed
CLI token rendering and styling (colour roles, SGR module, spacing, motion, no spinner, no banner, no footer): the chunk adds no rendered output.
@task_item n=9 part=not_needed
The viola --help and per-verb help output: the chunk adds no verb and no flag.
@task_item n=10 part=not_needed
The exit-21 frame verb hints and details (endpoint lost, socket directory, server verify, strict modes): the wrapper's reachability is not reshaped.
