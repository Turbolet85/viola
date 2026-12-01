@history_item n=1 marker=2026-09-24-three-os-ci-headless-harness-skeleton
**2026-09-24-three-os-ci-headless-harness-skeleton** (fake agent's print-ban exemption) — the fake agent is a `[[bin]]` of the root package, exempted from the print bans by a crate-level allow in `src/bin/viola-fake-agent.rs`; lints are per package and only `viola-e2e` carries its own table. The seam reshapes the `fake-agent` test seam, and any new crate the seam adds must take `[lints] workspace = true`, so the print and raw-tracing bans reach it.

@history_item n=2 marker=2026-09-24-observability-gates
**2026-09-24-observability-gates** — the raw-tracing ban moved to clippy `disallowed-macros` by path plus a fail-closed raw-`event!` grep in `scripts/lint-probes.sh`; an allow inside `obs_event!` exempts nothing. A new contract crate or a moved Claude module is still covered: it must emit only through `obs_event!` (rows decision/no-raw-tracing-macros, decision/obs-event-macro-only).

@history_item n=3 marker=2026-09-24-log-redaction-and-never-log-floor
**2026-09-24-log-redaction-and-never-log-floor** — anyhow is limited to the root-bin dispatch edge and its catch-site reporter. That fixes decision/anyhow-error-capture-boundary: a new `viola-agent` contract crate takes thiserror, never anyhow.

@history_item n=4 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — this added `env_kept` to claude-child `process-start` (D-34: every stripped and kept name logged, values never read). It also rejected a proposal to make `viola-pty` / `viola-agent-claude` tracing-free, because obs requires seam spans. This is the precedent for the seam: `viola-agent-claude` stays instrumentable behind the contract, and the strip's names-only fields (rows contract/claude-child-process-start/env-*) must stay exactly as they are.

@history_item n=5 marker=2026-09-29-t15-07-57-wrap
**2026-09-29-t15-07-57-wrap** (registry migration U35) — moved the R8 strip's logged lists and the identity floor (D-34) and the closed `subject` enum (D-35) into the body. The environment strip is one of the decisions the seam routes through the contract, and its log fields cannot move.

@history_item n=6 marker=2026-10-07-live-rows-and-paste-shapes-on-the-dev-host
**2026-10-07-live-rows-and-paste-shapes-on-the-dev-host** — corrected the E2 verb: the identity floor is always removed, whatever the persistent set says. A trap for moving the strip behind the adapter: the floor's removal semantics must carry over exactly.

@history_item n=7 marker=2026-10-10-self-healing-state
**2026-10-10-self-healing-state** — tracing-subscriber is a product dependency of the root bin only, and library crates may take it only as a dev-dependency for unit-test line capture. That bounds the dependency set of any new seam crate (row decision/subscriber-only-in-root-bin).

@history_item n=8 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** (§5–§11) — named the seven INFO `VIOLA_TARGETS` (`viola`, `viola_core`, `viola_pty`, `viola_channel`, `viola_state`, `viola_agent_claude`, `viola_mcp`); every other target is OFF. A new `viola-agent` crate that emits lines needs its target added, or its lines are silently dropped (rows decision/viola-crates-log-at-info, decision/unlisted-targets-log-off).

@history_item n=9 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — `run::agents::read_logged` writes the `agents-probe` pair for `list`, `revive`'s session-live reading and verify's Run B; `run_bounded`/`run_capped` stay unlogged. The `claude agents --json` probe is Claude-specific behaviour the seam must route without changing its writers or lines (rows decision/agents-cli-instrumented-at-boundary, contract/revive-process-log/agents-probe).

@history_item n=10 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (the mcp list tool's lines) — `viola mcp`'s `list` tool writes the `agents-probe` pair and board lines into `mcp.ndjson`. `viola-mcp` reaching Claude behaviour only through the contract must keep these lines and the always-file `mcp.ndjson` sink (rows decision/mcp-log-file-sink, contract/diagnostics-files/mcp).

@history_item n=11 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — `revive --list` logs as `cli` into the caller's `cli-<VIOLA_NAME>.ndjson`. Revive's resume path goes behind the seam, and the role split (start arm as `run`, `--list` as `cli`) must stand (rows contract/cli-log-file/revive-list, contract/cli-log-file/revive-start).

@history_item n=12 marker=2026-10-17-optional-plugin-install
**2026-10-17-optional-plugin-install** — `cli.plugin_install` is a span on `write_tree`, not a dispatch span. The self pair is written only under a parsed `VIOLA_NAME`, and a refused check writes no line. The optional plugin stays Claude-only behind the adapter, so this log shape and contract/plugin-install-exit-codes/21 must hold.

@history_item n=13 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** — verify logs its spawns at the call site (`version-probe`, `verify-probe`), and in CI verify runs only against the fake agent. This is the source of decision/ci-verify-fake-agent-only and decision/real-cli-verify-never-in-ci, which the seam's no-live-start boundary and `fake-agent` seam rest on.

@history_item n=14 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — `run`'s version gate reads the stamps through `read_stamps_strict` and logs `parse-rejected{parser:"ledger-stamps", detail:"strict-modes-failed"}`. The version gate stays Claude-only behind the adapter, and this line is one of only three strict-modes lines (row contract/run-log-parse-rejected/ledger-stamps).

@history_item n=15 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the hook event and dialog paths' instance check before obs init) — every hook arm but `--capture` runs the instance check before `read_diagnostics_level` and obs init, and a refused or absent instance exits 0 silently. Moving hook parsing behind the adapter must not reorder this (rows decision/hook-instance-check-before-obs-init, decision/hook-silent-without-trusted-instance, decision/hook-refused-instance-silent).

@history_item n=16 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the hook's instance check inside the timed path) — the instance check is inside the timed hook path, with `run --perf` maxima of 2.5–3.3 ms under `SPINE_DEADLINE`. Any adapter dispatch added on the hook path lands inside this budget (rows decision/hook-latency-budget, decision/spine-hook-perf-gate).

@history_item n=17 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the refusal-telemetry record) — fixed which strict-modes refusals write a line and which write none, and set Founder Direction 4's carve-out for checks refused before any log. The seam must keep these no-line refusals (rows decision/refusal-telemetry, decision/strict-modes-refusal-writes-no-line, decision/distinct-detail-code-per-exit-cause).

@history_item n=18 marker=2026-10-27-pinned-copy-race-and-reproducible-builds
**2026-10-27-pinned-copy-race-and-reproducible-builds** (pinned-exe hash-mismatch refusal telemetry through a lost placement) — a lost no-clobber placement re-hashes and adds no line, field or detail code beyond `pinned-hash-mismatch`. The default program and the pin path go through the seam with this outcome set unchanged (rows decision/pinned-copy-race-adds-no-line, decision/pinned-copy-never-replaced).

@history_item n=19 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (the nine thiserror derives, CoreError retired) — `viola_agent_claude::Refusal` was folded into `AgentError`, and the census reads 9 `thiserror::Error` derives. A contract crate's new error type, or moving `AgentError`, changes this census.

@history_item n=20 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the thiserror derive census on the product sources) — the census rule is now a grep over `src` and `crates` outside `crates/viola-e2e`, reading 9. This is the rule a new `viola-agent` crate's derives are counted by at the wrap.

@history_item n=21 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the `.cmd`/`.bat` start refusal retired; the refusal writer's site counts) — `AgentError`'s named variants are `ProgramNotFound` alone, and the `viola-agent-claude` entity is "child program resolution". This is the current shape of the default-program decision the seam abstracts. The `human::refuse(` census (`run` 7, `verify` 5) moves if refusals relocate.

@history_item n=22 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (one CI leg, two workflows, one deny target and one harness shim) — `cargo deny` runs on one target, `x86_64-unknown-linux-gnu`, and the OS-gated census fails any `windows`/`macos` gate. A new crate under deny is checked on that one target (row decision/obs-deps-pass-cargo-deny).

@history_item n=23 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the Windows host arms … the env strip … retired) — the strip matches `CLAUDE*` names exactly, with the persistent set in `config.json` `claude_env_keep`. This is the strip the adapter's environment-strip method must reproduce unchanged (row decision/claude-env-strip).

@history_item n=24 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (the closed words that left `diag-line.v1.json` with their emitter) — closed schema words leave with their emitter. The seam adds no emitter, and adapter diagnostics words are out of scope, so the schema must not move.

@history_item n=25 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** (1. Obs Scope Summary: 3 row(s)) — added the hyprctl replies to decision/per-parser-parse-failure-counts and its closed-error exception to decision/parse-failures-surface-as-unknown. This is the precedent for how a new seam's parsers are named in these picked rows.

@history_item n=26 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** (1. Obs Scope Summary: 2 row(s)) — added the hyprctl spawn to decision/os-apis-at-call-sites and set decision/parse-failures-unknown-counter's except. Both are picked rows. Call-site-only instrumentation is the rule a new seam follows.

@history_item n=27 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (1. Obs Scope Summary: 1 row(s), decision/diag-schema-additive-only) — narrowed the rule to "must not rename or remove a field the product still emits", on the operator's word. The seam must leave the schema as it is, with no rename of `cli_version`, `cli_verified`, `env_*` or `subject`.

@history_item n=28 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (1. Obs Scope Summary: 1 row(s), decision/log-fields-additive-only) — the same narrowing for required process-log fields. It is a constraint on any adapter refactor that touches line emitters.

@history_item n=29 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (1. Obs Scope Summary: 4 row(s)) — set decision/hook-stdout-decision-body-only to "decision body only". Hook shapes stay Claude-only behind the adapter, and stdout must stay that body alone.

@history_item n=30 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** (1. Obs Scope Summary: 7 row(s)) — one `--capture` arm runs ahead of the instance check, and decision/hook-latency-budget lost its statusline except. These are the current forms of two picked hook rows the seam must keep.

@history_item n=31 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** (1. Obs Scope Summary: 2 row(s)) — gave decision/claude-internals-not-a-contract its transcript-echo exception and decision/refusal-telemetry its no-line echo-read refusal. These are picked rows that define what of Claude may be read, so the adapter must carry these bounded readings, not widen them.

@history_item n=32 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** (6. Log Coverage: 2 row(s)) — added `parse-rejected{parser:"hook-stdin", detail:"unknown-value"}` for a StopFailure error word outside the CLI's set. Hook parsing moves behind the adapter, and this line must still be written (row contract/parse-rejected/hook-stdin-unknown-value).

@history_item n=33 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** (1. Obs Scope Summary: 1 row(s)) — added the StopFailure api-error exception to decision/parse-failures-unknown-counter (and its twin, amd-lqfol5pf). Both are picked rows naming Claude-specific hook parsing.

@history_item n=34 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** (1. Obs Scope Summary: 2 row(s)) — verify writes and removes its temp folder's trust record. That is an exception in decision/claude-internals-not-a-contract and decision/refusal-telemetry, and the verify ledger stays Claude-only behind the adapter.

@history_item n=35 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** (1. Obs Scope Summary: 1 row(s)) — opened decision/r8-strip-logged-as-names-only's bounded `CLAUDE_CONFIG_DIR` value read. This is a Claude-specific environment read the seam must keep bounded and unlogged.

@history_item n=36 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** (4. Span / Trace Coverage: 1 row(s)) — added decision/trust-record-write-uninstrumented: verify's trust-record write has no line and no span, and its outcome rides the stamps. A picked row the adapter must respect.

@history_item n=37 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (1. Obs Scope Summary: 2 row(s)) — the run and revive start read `CLAUDE_CONFIG_DIR`. The start's trust step joined decision/claude-boundary-only-instrumentation's closed boundary list as one trust-record line. Both rows are picked, and the trust step is Claude behaviour reached through the seam.

@history_item n=38 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (6. Log Coverage: 1 row(s), contract/start-trust-log/trust-record) — every wrapped start on a verified CLI writes exactly one INFO trust-record line from 16 closed words. The seam must keep exactly one such line per start.

@history_item n=39 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** (4. Span / Trace Coverage: 1 row(s)) — set decision/trust-record-write-uninstrumented to: the start's trust step opens no span and writes only its one line.

@history_item n=40 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** (4. Span / Trace Coverage: 1 row(s)) — added decision/browser-tools-prompt-reading-uninstrumented. The readiness mode is a contract method, and its Claude modal readings stay uninstrumented.

@history_item n=41 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (4. Span / Trace Coverage: 1 row(s)) — added decision/standing-modal-reading-uninstrumented: the readiness gate's standing-modal reading writes nothing, and a standing modal keeps `input-not-ready`. A picked row on the readiness mode behind the seam.

@history_item n=42 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (3. Observability Harness Contract: 1 row(s)) — set contract/run-terminal-output/child-output to admit the keyed start's automatic-verify lines before the child. A picked row the run start's re-routing must not break.

@history_item n=43 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** (4. Span / Trace Coverage: 1 row(s)) — added contract/run-process-log/auto-verify-stop: a stop during the start's automatic verify writes the auto-verify `process-exit`, then re-raises, with no self exit. This is Claude-only version-gate behaviour behind the adapter.

@history_item n=44 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** (4. Span / Trace Coverage: 1 row(s), decision/env-names-only) — names-only now covers the strip, every log, the capture arm's env-names file and the verify stamp. The adapter's strip method must keep values out of all four.

@history_item n=45 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** (4. Span / Trace Coverage: 1 row(s), decision/identity-floor-always-stripped) — every floor name is always stripped, beside a compile-time `NON_IDENTITY_HOOK_NAMES` list. The floor and the list are Claude constants the seam must place behind the Claude adapter unchanged.

@history_item n=46 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** (1. Obs Scope Summary: 1 row(s), decision/claude-internals-not-a-contract) — bundle strings, including the MCP client's tool-call bound, are never a contract. This bears on `viola-mcp` no longer naming Claude behaviour directly.

@history_item n=47 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** (1. Obs Scope Summary: 1 row(s), contract/mcp-iserror/instance-unreachable) — the closed unreachable causes are now seven with `call-deadline`. A picked MCP row that must hold while `viola-mcp`'s dependency on `viola-agent-claude` is rerouted.

@history_item n=48 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** (1. Obs Scope Summary: 1 row(s)) — the start order gained a lineage line, and the later launch and window entries extend it (contract/run-start-events/order, decision/product-order-from-events-log). Launch arguments move behind the seam, and the start's product order must be unchanged.

@history_item n=49 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (4. Span / Trace Coverage: 2 row(s)) — added the launch line to the product order and decision/launch-line-untraced. Launch arguments (model and effort) are a contract method, and the launch line keeps no trace of its own.

@history_item n=50 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (1. Obs Scope Summary: 1 row(s)) — set contract/process-log/child-and-probe-lifecycle: the claude child, the agents and version probes and verify's sender each get a pair, and the terminal gets a `process-start` alone. A picked row on spawn lines the seam reroutes.

@history_item n=51 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (1. Obs Scope Summary: 2 row(s)) — added `viola up`'s home-tree refusal as a third strict-modes line (decision/strict-modes-failure-lines, contract/process-exit-detail/strict-modes-failed). `up` is one of the five seam callers, and these picked rows bound where strict-modes lines may appear.

@history_item n=52 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (4. Span / Trace Coverage: 4 row(s)) — added decision/adopt-start-logs-as-run and named adopt's start in the home-tree, launch and lineage rows. Adopt shares run's start, so the adapter serves it on the same path.

@history_item n=53 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (1. Obs Scope Summary: 1 row(s), decision/r8-strip-logged-as-names-only) — adopt's start joined the bounded `CLAUDE_CONFIG_DIR` read (ratified W5 by amd-wkkfty34). This is the row's current form.

@history_item n=54 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** (4. Span / Trace Coverage: 3 row(s) (1 of 2)) — a child that a switch respawns gets its own claude-child `process-start`, and the launch line is written at every switch (contract/claude-child-process-log/handle-wait-exit). Launch and resume arguments through the seam must keep this per-child pair.

@history_item n=55 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (1. Obs Scope Summary: 5 row(s)) — gave decision/distinct-detail-code-per-exit-cause its console terminal-check except. This is the row's current picked form, which the seam leaves as it is.
