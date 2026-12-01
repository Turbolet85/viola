@task_prose part=chunk
Builds one agent adapter contract: every agent-specific decision a wrapped session makes (default program, environment strip, launch arguments, optional plugin, hook parsing, readiness mode, resume arguments) is reached through that one seam by run, hook, revive, up and the MCP server.
Claude is the first and only adapter built: the existing Claude agent crate answers for claude sessions behind the contract; no other agent, no agent selection.
The root binary and the MCP server stop naming Claude behaviour directly; what stays Claude-only (the plugin dir, the version gate, the verify ledger, the hook shapes) sits behind the adapter.
No behaviour change for claude sessions: the whole existing suite stays green with no expectation edited; the import sites of the Claude crate are re-measured at P3.
Any new crate the seam adds stands under the dependency rules: cargo deny, the tokio ban, the sync-crates list and the fake-agent test seam.
@task_file n=1 path=src/ mark=edits
what: the root binary — the run, hook, revive and up verbs and their import sites of the Claude agent crate — edits: every import site of the Claude crate, moved behind the adapter contract
@task_file n=2 path=crates/viola-mcp/Cargo.toml mark=edits
what: the MCP server crate's manifest — edits: its dependency on the Claude agent crate (the dialog answer parse and the typed-text normalisation)
@task_file n=3 path=crates/viola-agent-claude mark=edits
what: the Claude agent crate — becomes the Claude adapter behind the contract
@task_file n=4 path=crates/viola-agent
what: possibly a new crate holding the adapter contract, or a module of an existing crate — a fork priced at P3
@task_file n=5 path=deny.toml mark=edits
what: the cargo deny rules (licences, sources, bans) a new crate stands under
@task_file n=6 path=deny-sync.toml mark=edits
what: the tokio ban over the sync crates a new crate stands under
@task_file n=7 path=scripts/sync-crates.txt mark=edits
what: the sync-crates list — edits: an entry for a new crate where one is added
@task_file n=8 path=scripts/channel-tokio-free.sh mark=edits
what: the tokio-free channel check a new crate stands under
@task_file n=9 path=Cargo.toml mark=edits
what: the workspace manifest — edits: the workspace dependencies table, where a crate is added
@task_item n=1 part=needs
The adapter contract itself: one seam carrying default program, environment strip, launch arguments, the optional plugin, hook parsing, readiness mode and resume arguments, reached by the run, hook, revive and up verbs and the hidden mcp verb.
@task_item n=2 part=needs
The restructure's invariant: the run, revive, up, hook and mcp verbs move their Claude decisions behind the adapter and each does what it does today for claude sessions — its stdout and stderr, exit codes, start refusals, automatic-verify line, outcome words, ledger rows and stamps — held by the whole existing suite green with no expectation edited; a test whose expectation must move is named with why.
@task_item n=3 part=needs
Claude-only behaviour kept behind the adapter, named by no crate outside it: the plugin dir behind viola plugin install, the version gate behind the CLI verification state (verified, unverified-cli), the verify ledger behind viola verify, and the hook shapes behind the hook verb.
@task_item n=4 part=needs
Hook parsing moved behind the seam stays inside the hook verb's rules: its silent catch site, its fixed exit code and stderr, the PermissionRequest question held for an answer, and an API-error turn end shown as any turn end.
@task_item n=5 part=needs
The MCP server reaches the dialog answer parse and the typed-text normalisation through the contract, not the Claude crate; the mcp verb's stdout stays the protocol only and the seam prints nothing to it.
@task_item n=6 part=needs
viola run prints nothing while wrapped: launch arguments, environment strip and readiness mode resolved through the adapter add no line to the wrapped terminal, and no document follows once the child held the terminal.
@task_item n=7 part=needs
Readiness mode through the adapter keeps the send refusal it feeds (not-delivered input-not-ready) and the send readback words unchanged; no optimistic send confirmation arises from the seam.
@task_item n=8 part=needs
Resume arguments through the adapter keep viola revive's refusals, their order and its --json exit-1 codes, and viola up's outcome words and line order, as they are.
@task_item n=9 part=needs
Any new refusal or fault path the seam's code adds follows the fixed refusal line and the silent catch sites: no stack traces, no internals, paths or pids in errors or hints, and a clean --json failure document.
@task_item n=10 part=needs
The colour decision order for viola run, viola hook and viola mcp is untouched by the seam: the adapter emits no SGR of its own.
@task_standing n=1
convention: every new message or log line the seam adds is ASCII-only, data on stdout and messages on stderr, escaping control characters
home: surface-cli · anti-patterns-never-do-these
@task_standing n=2
convention: every new error or hint names no internals (no crate, module, path or pid) and quotes no text
home: anti-patterns-never-do-these · surface
@task_item n=1 part=not_needed
Brand identity rows — the flight-progress strip, the readback box as signature, stable slots, the cocked dialog strip — describe the board's look, which a seam with no behaviour change does not reshape.
@task_item n=2 part=not_needed
Colour palette, typography, spacing, depth and border radius: viola renders no page and the seam adds no styling.
@task_item n=3 part=not_needed
Iconography and the viola list board and table (columns, NAME cut, skip counts, BAY line): the list verb is not reached by the seam.
@task_item n=4 part=not_needed
The web-spa surface: viola has no web surface.
@task_item n=5 part=not_needed
The fleet console surface — its keys, view and refusals: the console is not reshaped by this chunk.
@task_item n=6 part=not_needed
viola link and unlink output, viola focus exit-1 codes and the placement words, viola wait output and viola last output: verbs outside run, hook, revive, up and mcp.
@task_item n=7 part=not_needed
Self-validation protocol rows (squint, swap, readback-box signature, domain design checks): design checks of visual expression, not of a no-change restructure.
@task_item n=8 part=not_needed
The --help verb groups and flat CLI verbs: the chunk adds no verb or flag; --agent selection and the recorded kind are a later entry.
