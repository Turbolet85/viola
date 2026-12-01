@history_item n=1 marker=2026-09-24-three-os-ci-headless-harness-skeleton
**2026-09-24-three-os-ci-headless-harness-skeleton** (test-only crate, bins, env vars, paths) — registered `viola-e2e` with its no-op `fake-agent` feature and wrote into Module Boundaries that each product crate is created by its first consumer; a new `viola-agent` contract crate (or module) must be created by the work that consumes it, with its own `fake-agent` feature shape decided as the precedent shows.

@history_item n=2 marker=2026-09-24-supply-chain-and-workflow-gates
**2026-09-24-supply-chain-and-workflow-gates** — made the tokio ban `deny-sync.toml` run once per crate in `scripts/sync-crates.txt` as the sole root (an excluded-graph check false-failed under feature unification) and set `deny.toml`'s four families; any new sync crate the seam adds must be appended to `scripts/sync-crates.txt` and pass the sole-root ban, never be checked by exclusion.

@history_item n=3 marker=2026-09-25-security-prerequisites
**2026-09-25-security-prerequisites** — put the licence `MIT OR Apache-2.0` in `[workspace.package]` with `license.workspace = true` and recorded the 0BSD exceptions per crate, never through `allow`; a new crate inherits the workspace package fields and any new dependency must fit the licence allow list.

@history_item n=4 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — landed `viola-agent-claude` (thiserror only then) and `viola-pty` with a code-free `fake-agent` feature, each registered in the rust code-graph plane and the licence list, and set the R8 `CLAUDE*` prefix strip with its identity floor; precedent for registering a new crate everywhere a landed crate stands, and the R8 strip is one of the agent-specific decisions the contract must carry.

@history_item n=5 marker=2026-09-24-workspace-tree-and-code-graph-planes
**2026-09-24-workspace-tree-and-code-graph-planes** — made `cargo modules orphans --deny` per lib/bin target (`scripts/orphans-check.sh`) a CI gate and the rust plane cover every root-workspace member; a new contract crate or module must leave no orphan module and join the plane.

@history_item n=6 marker=2026-09-27-instance-state-and-start-order
**2026-09-27-instance-state-and-start-order** — landed `viola-state` as a sync crate in the plane and licence list and registered `viola-agent-claude`'s as-landed symbols `PLUGIN_DIR_FLAG` and `plugin_files`; the plugin dir and its flag are Claude-only behind the adapter per the scope, and this is where they entered the agent crate.

@history_item n=7 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — landed hook parsing into normalised events in `viola-agent-claude` (deps `viola-core`, serde, serde_json, serde_path_to_error `=0.1.20`, thiserror), the paste unwrap and tag un-escape order, and made `viola-fuzz` depend on `viola-agent-claude` (fuzz target `hook_stdin`); hook parsing is a contract method, and the fuzz workspace's edge to the agent crate moves with it.

@history_item n=8 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** (the version gate placed and split by crate) — split the version gate: Claude parsing, rows, stamp verdict and scrub in the pure `viola-agent-claude` with no `viola-state` edge, the spawn in root `run::version_gate`, stamps I/O in `viola_state::stamps`; the scope keeps the version gate and verify ledger Claude-only behind the adapter, and this split is the boundary the seam must respect.

@history_item n=9 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** — folded `StampError` into `AgentError` under the one-enum-per-crate rule (an overseer ruling) and named `Refusal` an open divergence; a new contract crate gets one thiserror enum, and a second enum is a divergence, not a free choice.

@history_item n=10 marker=2026-09-29-fake-agent-drift-contract
**2026-09-29-fake-agent-drift-contract** — set the harness prefixes as `viola-agent-claude`'s compiled `HARNESS_PREFIXES` matched on the raw prompt start; prompt classification is Claude-specific behaviour the root bin and wheel take from the agent crate today, a call site the seam must carry.

@history_item n=11 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** — made the screen model the pure `viola_agent_claude::screen::Screen` fed by `run`'s feed thread, put vt100 `=0.16.2` into the graph through `viola-agent-claude` only, and placed `SPINE_DEADLINE` in `viola-core`; the readiness mode the scope names lives in the agent crate and the root's `src/run/gate.rs` imports it.

@history_item n=12 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** (decisions on the six-row stamp) — added the pure `dialog` module and the insta dev-dependency to `viola-agent-claude`; the dialog answer parse is one of the two things `viola-mcp` takes from the agent crate per the scope.

@history_item n=13 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — compiled `SIGNATURES` in the agent crate and has `run` pass `Some(&SIGNATURES)` exactly when `cli_verified`; the full versus partial readiness gate is an agent-specific decision the root bin makes from agent-crate constants, which the contract must keep byte-identical for claude.

@history_item n=14 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** — made `send` consume `LOCAL_COMMANDS` and the `session-start` post-condition claim (later split into `src/run/send/classify.rs` and `slot.rs`); local-command classification is a Claude ledger shape the root's send path names directly.

@history_item n=15 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** (the typed text drops trailing CR and LF) — recorded `typed_text` with two product callers, the wrapper's `send` and the client's `refusal_of`; together with 2026-10-09-inner-cr-and-crlf-in-a-sent-text it places the typed-text normalisation in `viola_agent_claude::hook`, the other thing `viola-mcp` takes from the agent crate.

@history_item n=16 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** (child flags) — revive launches `claude` by name on its own `PATH` with `--plugin-dir` first, `--resume <id>`, `--fork-session`, then the words after `--`; the resume arguments are named by the scope as a contract method and this is their first landing.

@history_item n=17 marker=2026-10-10-statusline-pass-through
**2026-10-10-statusline-pass-through** (four crossings ratified) — made `--settings` the agent crate's `statusline::SETTINGS_FLAG`, with verify's two duplicate literals owed; precedent that a Claude flag literal outside the agent crate is a debt to move.

@history_item n=18 marker=2026-10-13-interrupted-verify-cleanup
**2026-10-13-interrupted-verify-cleanup** — moved the owed literals so verify reads `SETTINGS_FLAG` and its default program reads `viola_agent_claude::PROGRAM`; the default program is the first agent-specific decision the scope lists, already a single agent-crate constant.

@history_item n=19 marker=2026-10-14-resume-and-compact-ledger-rows
**2026-10-14-resume-and-compact-ledger-rows** (Run E's resources) — made `resume_args` the agent-crate builder with two callers, verify's Run E and `viola revive`; the contract's resume method must keep both callers' argv unchanged.

@history_item n=20 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** (Standard Contracts) — put the pure `viola_agent_claude::agents` module (`parse`, `AgentsRow`, `AgentsFailure`) behind `run::agents` (R8 strip, capped read) used by `list`, `revive`'s preflight and verify's Run B; the `claude agents --json` read is another Claude behaviour the root and the board reach directly.

@history_item n=21 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (the Tokio client and viola-channel's tree-form ban; the MCP tools' contract) — took `viola-channel` off the sole-root list (tree-form ban via `scripts/channel-tokio-free.sh`, the `channel-tokio-edge` probe), confined tokio to `viola-mcp`, and set `viola-mcp`'s edges; a seam crate that `viola-mcp` depends on must stay tokio-free in its own graph and the `scripts/channel-tokio-free.sh` premise (no listed crate depends on `viola-channel`) must be rechecked if the graph changes.

@history_item n=22 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (ServeError, a second open divergence) — `viola-mcp` landed `ServeError` beside `McpError`; precedent for how a second enum in a crate is recorded, later ratified as a named exception.

@history_item n=23 marker=2026-10-17-optional-plugin-install
**2026-10-17-optional-plugin-install** — put the pure `marketplace` module (`marketplace_files`, `NAME`, `PLUGIN_REF`) in `viola-agent-claude` with `src/cmd/plugin.rs` calling it; the optional plugin is a scope-named agent-specific decision and this is its import site.

@history_item n=24 marker=2026-10-20-epoch-5-cleanup-ii
**2026-10-20-epoch-5-cleanup-ii** (the split modules, `relied_here` and the `viola-mcp` serde edge retired) — retired `viola-mcp`'s unused serde edge (`cargo machete` clean) and noted viola-e2e's `viola-agent-claude` path edge takes no row; a precedent that dependency edges of `viola-mcp` and `viola-e2e` are re-measured when moved.

@history_item n=25 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (the serde_json unbounded_depth ban and the deny probe count) — banned serde_json `unbounded_depth`, added its probe and set the deny-probe count's rule (one per `probes=(` row plus the planted `channel-tokio-edge`, 14/14); a new crate's features and any added probe move that count by its rule; the bounded-readers census also holds any new reader the seam moves.

@history_item n=26 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (the enum census) — folded `Refusal` into `AgentError` so `resolve_program` returns `Result<PathBuf, AgentError>` in the crate and in `src/run/mod.rs`, and fixed the census of 9 `thiserror::Error` derives by grep; a new crate's enum moves that census and `contract_error_bodies`' tables must stay true.

@history_item n=27 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (child program resolution; cargo-deny one Linux triple; CI on one leg; the R8 strip exact names) — reduced `resolve_program` to a given path as given, a bare name on `PATH` (`ProgramNotFound` alone), evaluated `deny.toml` and `deny-sync.toml` for `x86_64-unknown-linux-gnu` only, ran the sync crates' check on `ubuntu-latest`, and made the R8 strip exact-name with `claude_env_keep` the one pass-list; these are the agent-specific program resolution and environment strip the contract must carry, under the one-triple deny regime.

@history_item n=28 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the one-enum divergences ratified as named exceptions) — ratified `ServeError`, `StampsError`, `PinError`, `StampsReadError` and `Refused` beside `PtyError` and reworded the census to the product sources outside `crates/viola-e2e`; any new error enum a seam crate adds is a new divergence to name, not covered by these exceptions.

@history_item n=29 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — added the workspace crate `viola-hyprland` as the one compositor seam with a closed request set, registered its name, and dropped «depends on all members» from `decision/root-bin-consumes-normalised-events`; the nearest precedent for adding a seam crate: its name row, a dependency-direction decision row, and the root's dependency claim kept true.

@history_item n=30 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (Infrastructure Patterns) — narrowed `decision/agent-claude-pure` (stamps and settings files written by `viola-state` and the root bin) and `decision/root-bin-consumes-normalised-events` (dispatch, pump, wheel); both rows bind where the adapter contract may live and what it may write.

@history_item n=31 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (Occupied Resources) — left `--settings` a flag verify alone reads from the agent crate and removed the per-session settings override and child `--settings`; the launch arguments the contract carries no longer include settings for run.

@history_item n=32 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — registered StopFailure as a tenth hook (`hook stop-failure`) mapping to `turn-ended` with `TurnEndCause` in `viola-core` and no Claude-specific name; with 2026-11-16-granular-api-error-cause the cause is classified from the CLI's error word inside the Claude adapter, the hook-parsing half the seam carries.

@history_item n=33 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — replaced the exact prompt match with `decision/submitted-form-prompt-match`, compared inside the agent crate after its normalisation, and put the send's post-gate section under the flight lock; the match predicate is agent-crate behaviour the root's send slot calls.

@history_item n=34 marker=2026-11-17-first-readings-on-the-standing-rig
**2026-11-17-first-readings-on-the-standing-rig** — gave `decision/claude-first-no-adapter-trait` and `decision/claude-shapes-in-one-crate` their first except, a test-only rig in `viola-e2e` reading Claude hook key names; the chunk reshapes the very row that says «no adapter trait», and every later test-only member of that except (2026-11-17-trust-record-ledger-row, 2026-11-18-trust-record-row-read-live, 2026-11-18-browser-tools-prompt-modal, 2026-11-18-the-live-home-s-re-stamp-and-the-product-re-pin, 2026-11-19-a-live-stopfailure-payload, 2026-11-19-context-as-a-local-command) must survive the amendment.

@history_item n=35 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — restored «private» to the shared except of `decision/claude-first-no-adapter-trait`, `decision/claude-shapes-in-one-crate` and `decision/claude-shapes-isolated` inside a 200-character bound with every member kept; trap for the wrap: the except is at its length bound, so amending these rows for the seam must keep every member.

@history_item n=36 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — added a start step writing the CLI's trust record for an untrusted spawn folder on a verified CLI, keyed by the spawn directory, and made run and revive read a kept `CLAUDE_CONFIG_DIR`; a Claude-specific start behaviour in the root that the contract must reach or keep Claude-only, with 2026-11-20-a-new-cli-version-stamped-automatically placing it after the automatic verify in `decision/run-start-order`.

@history_item n=37 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — reordered `decision/run-start-order` (bind, automatic verify, trust record on the final verdict) and added `ledger/verify.lock`; the start order is the frame every contract call in `run`, `revive` and `adopt` must fit without moving a step.

@history_item n=38 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — put `--model`/`--effort` literals, `DEFAULT_PAIR` and `EFFORT_LEVELS` in the agent crate as their one home and placed the pair on the child argv after the plugin flag; the launch arguments are a scope-named contract method and `decision/claude-flag-literals-in-agent-crate` / `decision/default-launch-pair` bind where they live.

@history_item n=39 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — added adopt's start through run's start with `--resume <typed id>` and adopt among the starts reading `CLAUDE_CONFIG_DIR`; adopt is a further start path whose launch and resume arguments the seam reaches, though the scope names only run, hook, revive, up and MCP.

@history_item n=40 marker=2026-11-24-adopt-s-resume-folder
**2026-11-24-adopt-s-resume-folder** (Occupied Resources) — gave `decision/claude-flag-literals-in-agent-crate` the except that adopt's fixed hint names `claude --resume <id>` as human text outside the agent crate; a known Claude literal outside the agent crate the scope's «no crate outside the adapters names a Claude behaviour» must account for.

@history_item n=41 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — added the in-place switch whose respawn hands `--resume` and the new pair, and the wrapper dropping the old child's late `session-end`; a respawn path in the root that also takes launch and resume arguments from the agent crate.

@history_item n=42 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — added `viola console` to the ungated `claude agents --json` readers in `decision/agents-join-read-ungated`; the console is one more caller of the agents read the seam must route.
