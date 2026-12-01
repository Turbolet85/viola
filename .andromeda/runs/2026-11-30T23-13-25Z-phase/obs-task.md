@task_prose part=chunk
Builds one agent adapter contract: every agent-specific decision a wrapped session makes (default program, environment strip, launch arguments, optional plugin, hook parsing, readiness mode, resume arguments) is reached through one seam by run, hook, revive, up and the MCP server.
Claude is the first and only adapter built; the existing Claude agent crate answers for claude sessions behind the contract.
The root binary and the MCP server stop naming Claude behaviour directly; what they take from the Claude crate moves to a contract method or stays Claude-only behind the adapter (plugin dir, version gate, verify ledger, hook shapes).
Any new crate the seam adds (a contract crate or a module of an existing crate, a fork priced at P3) stands under cargo deny, the tokio ban, the sync-crates list and the fake-agent test seam.
Re-measures the import sites of the Claude crate at P3; proves no behaviour change for claude sessions by the whole existing suite green with no expectation edited.
@task_file n=1 path=src mark=edits
what: the root binary's run, hook, revive and up roles — edits: the import sites of the Claude agent crate, moved behind the adapter contract
@task_file n=2 path=crates/viola-mcp/Cargo.toml mark=edits
what: the MCP stdio server's dependency manifest, which depends on the Claude agent crate for the dialog answer parse and the typed-text normalisation — edits: that dependency
@task_file n=3 path=crates/viola-agent-claude mark=edits
what: the Claude agent crate — the CLAUDE environment strip, version gate, capability verify ledger, plugin dir and hook shapes — becomes the Claude adapter behind the contract
@task_file n=4 path=deny.toml mark=edits
what: the cargo deny rules (licences, sources, bans) — edits: entries for a crate the seam adds
@task_file n=5 path=deny-sync.toml mark=edits
what: the tokio ban over the sync crates — edits: entries for a sync crate the seam adds
@task_file n=6 path=scripts/sync-crates.txt mark=edits
what: the sync-crates list, the crates that must build without Tokio — edits: the list, where a crate is added
@task_file n=7 path=scripts/channel-tokio-free.sh mark=re-reads
what: the check that the sync crates build Tokio-free
@task_file n=8 path=Cargo.toml mark=edits
what: the workspace manifest — edits: the workspace dependencies table, where a crate is added
@task_item n=1 part=needs
The agent adapter contract: one seam carrying the default program, the environment strip, launch arguments, the optional plugin, hook parsing, readiness mode and resume arguments, reached by run, hook, revive, up and the MCP server, with Claude the only adapter.
@task_item n=2 part=needs
Restructure invariant: the claude session units moved behind the adapter keep what they do — the CLAUDE environment strip with its identity floor and names-only logging (env_kept, env_stripped_count on the claude-child process-start line), the version gate and version-probe, the capability verify ledger and its stamps, the plugin install, the hook stdin parsing and hook decision, the readiness gate, the agents probe and revive resume — held by the whole existing suite green with no expectation edited.
@task_item n=3 part=needs
The MCP server's dialog answer parse and typed-text normalisation are reached through the contract instead of the Claude crate; MCP stdout still carries frames only and MCP rejections stay codes only.
@task_item n=4 part=needs
A new crate the seam adds passes cargo deny (licences, sources, bans) and pulls in no banned telemetry or logging dependency and no C-building crate.
@task_item n=5 part=needs
A new sync crate joins the sync-crates list and builds without Tokio; the seam adds no Tokio to the run, hook or state crates, Tokio staying allowed only in the MCP server.
@task_item n=6 part=needs
Tests of the seam drive the fake-agent feature only: CI verifies against the fake agent, never a real claude CLI, and no live start, window or mutation run is made.
@task_item n=7 part=needs
Wherever the contract lives it follows its home crate's telemetry rule: viola-core emits no telemetry, and a sync crate instruments synchronously; tracing-subscriber stays only in the root binary.
@task_item n=8 part=needs
Any line or span the seam's code emits goes through the single obs event macro with a closed event value and a default-deny field allow-list; no raw tracing macros or print macros outside the obs module; instrument attributes skip all arguments.
@task_item n=9 part=needs
The hook path's lookup through the adapter adds no blocking I/O before the hook logger opens and stays inside the spine and session-end hook latency budgets; the hook still never writes stderr and fails open.
@task_item n=10 part=needs
The contract's error types carry fixed Display messages that interpolate nothing; crate-seam errors end in one logged line, serde sources never printed.
@task_item n=11 part=needs
Adapter-parsed agent output (hook stdin, agents probe output, version output) stays untrusted: a parse failure surfaces as unknown plus a parse-rejected count, never verbatim rows or content in logs.
@task_item n=12 part=needs
Stripped CLAUDE environment values, endpoint and pinned binary paths never reach a log line or span field through the new seam.
@task_item n=13 part=needs
A new crate takes the one workspace version constant and service identity from compiled constants, and inherits panic = unwind in every profile.
@task_item n=14 part=needs
A recurrence of the CI red in this chunk is read by its residual's rule: read the kept test home and the wrapper's process log, name the cause, then mend; no retry-once policy and no re-run as a substitute for diagnostics.
@task_standing n=1
convention: each new integration test keeps its home under the one integration-test root, kept until the gate steps run
home: 9-ci-integration · ci-integration
@task_standing n=2
convention: each new test that drives a process has its emitted diagnostics lines schema-checked
home: 9-ci-integration · ci-integration
@task_standing n=3
convention: a new test waits on log lines by condition, never by sleep
home: 10-slo-invariants-telemetry-budgets
@task_standing n=4
convention: each new fixture recorded from a claude session is scrub-required and is no telemetry source
home: 1-obs-scope-summary · obs-scope-summary
@task_standing n=5
convention: each new log line uses the closed event enum, carries corr where correlated, and stays path-free at home level
home: 11-obs-anti-patterns-never-do-these
@task_item n=1 part=not_needed
OTel SDKs, exporters, error reporters, network egress and pulse-class receivers: the chunk adds no telemetry endpoint.
@task_item n=2 part=not_needed
The channel JSON-RPC lines, link and unlink, wait and last, the wheel pause and release, and the send confirm window: the chunk does not reshape those paths.
@task_item n=3 part=not_needed
The console, open, focus and switch verbs and their window lines: the chunk does not reshape them.
@task_item n=4 part=not_needed
Agent selection and the recorded kind, launch profiles, diagnostics words for adapters, harness boot per adapter, the generic bridge and viola emit: later entries of the route.
@task_item n=5 part=not_needed
Derived metrics, gauges, quantiles and heartbeat liveness and staleness: the chunk changes no metric or liveness signal.
@task_item n=6 part=not_needed
State recovery and snapshot replay lines, and the events log shape: the chunk does not touch state replay.
@task_item n=7 part=not_needed
Config file keys, home resolution and log-file location rows: the chunk adds no configuration and moves no log file.
