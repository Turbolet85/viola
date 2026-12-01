@history_item n=1 marker=2026-09-24-supply-chain-and-workflow-gates
**2026-09-24-supply-chain-and-workflow-gates** — trust boundary names `deny.toml` (four families) plus the sole-root `deny-sync.toml` tokio ban per sync crate, `scripts/deny-probes.sh` proving every ban live; any new adapter-contract crate the seam adds must be placed under both (decision/cargo-deny-gate, decision/sync-crates-tokio-free).

@history_item n=2 marker=2026-09-24-quality-gates
**2026-09-24-quality-gates** — the `fuzz/` workspace sits outside `cargo deny` as a test-only exemption, conditional on never linking and never joining the root `[workspace]`; the except of decision/cargo-deny-gate — a new crate must join the root workspace, never the fuzz one.

@history_item n=3 marker=2026-09-24-workspace-tree-and-code-graph-planes
**2026-09-24-workspace-tree-and-code-graph-planes** — fuzz lockfile audit wired; CI job list gains the cargo-modules orphans gate and `scripts/release-check.sh` refusing any test-only binary (decision/release-build-no-test-binaries); a new crate or module must not be an orphan and must not leak a test-only binary into the release build.

@history_item n=4 marker=2026-09-25-security-prerequisites
**2026-09-25-security-prerequisites** — 0BSD admitted only by per-crate `[[licenses.exceptions]]`, never through `allow`, each further exception needing its own entry (decision/licence-allow-list); a new crate's dependencies are held to that closed licence list.

@history_item n=5 marker=2026-09-26-local-linux-pre-push-gate
**2026-09-26-local-linux-pre-push-gate** — the `FAKE_AGENT_PUMP_DELAY_MS` seam lands `fake-agent`-only, capped at 5 s, compiled out of release, configuring nothing; another seam or env read needs its own Decisions Log entry (decision/fake-agent-pump-delay-seam, decision/test-seams-fake-agent-only) — the seam must keep the `fake-agent` feature's seams where they are gated.

@history_item n=6 marker=2026-09-27-epoch-2-cleanup
**2026-09-27-epoch-2-cleanup** — viola-channel's `test-support` feature and release-check's refusal of `test-support` / `fake-agent` artifacts (probe 5/5) recorded (decision/release-build-without-test-features, decision/test-support-dev-only); a new crate carrying a `fake-agent` arm must stay inside what release-check refuses.

@history_item n=7 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — `FAKE_AGENT_HOOK_PANIC` seam named only in `src/cmd/hook/seam.rs`, and G2's one exemption compares a panic location exactly to `src/cmd/hook/seam.rs:<digits>` (decision/fake-agent-hook-panic-seam, decision/g2-single-panic-exemption). Trap: moving hook parsing behind the adapter must not move or rename that file, or G2 counts the seam's panic and a new exemption needs its own Decisions Log entry.

@history_item n=8 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** — (the `MAX_FRAME` consumers and verify's CI split) the real CLI runs only locally, verify runs in CI only against the fake agent (decision/real-cli-local-only, decision/ci-no-secrets-no-real-claude); backs the scope's "no live start" boundary and the fake-agent proof path.

@history_item n=9 marker=2026-09-29-fake-agent-drift-contract
**2026-09-29-fake-agent-drift-contract** — harness classification only by four compiled literals matched on the raw start, never runtime or upstream text (decision/harness-prefix-literals, decision/compiled-classification-sources); these literals live in `viola-agent-claude` and must stay compiled behind the adapter.

@history_item n=10 marker=2026-09-29-t15-07-57-wrap
**2026-09-29-t15-07-57-wrap** — Decisions Log moved to the archive; in-force items to the body: release-check judges the build's own artifact records, `test-support` only via root `[dev-dependencies]`, G2's one exact-path exemption with its look-alike `--probe`; the standing gates a restructured crate graph must keep green.

@history_item n=11 marker=2026-10-07-live-rows-and-paste-shapes-on-the-dev-host
**2026-10-07-live-rows-and-paste-shapes-on-the-dev-host** — the identity floor stays the eleven names (later thirteen), the four CLI-added hook names not identity names; the R8 strip is names-only (decision/r8-claude-env-strip, decision/non-identity-hook-names) — the environment strip that moves behind the adapter carries this floor unchanged.

@history_item n=12 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** — the wrapper's send takes the typed text through `viola_agent_claude::hook::typed_text`, after `validate_paste_text`; the typed-text normalisation `viola-mcp` takes from `viola-agent-claude` (a named import site) — any other removal needs its own ruling.

@history_item n=13 marker=2026-10-09-inner-cr-and-crlf-in-a-sent-text
**2026-10-09-inner-cr-and-crlf-in-a-sent-text** — typed text: every CR LF pair and lone CR as one LF, trailing CR/LF removed, after validation (decision/typed-text-line-ending-normalisation); moving `typed_text` behind a contract method must keep exactly this rule and its 512-case property.

@history_item n=14 marker=2026-10-10-viola-revive
**2026-10-10-viola-revive** — the session id on the child's argv built only by `viola_agent_claude::resume_args`, one argv element of a direct spawn, after `--plugin-dir` (decision/session-id-argv-closed-shape, decision/session-id-argv-no-shell); the resume arguments are a v3-01 contract method and must stay the one builder.

@history_item n=15 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — `claude agents --json` children parsed by `viola_agent_claude::agents::parse` into rows or closed `AgentsFailure`, direct spawn under the R8 strip, capped and killed at 5 s (decision/claude-agents-read-fail-open, decision/child-output-bounded); an import site of `viola-agent-claude` the seam reaches.

@history_item n=16 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — (the tokio ban's tree form and the rmcp release-graph gate) the sole-root tokio ban runs over `scripts/sync-crates.txt`; viola-channel left the list and is covered by `scripts/channel-tokio-free.sh`; rmcp exactly `server` + `transport-io` checked by `scripts/rmcp-features.sh` (decision/no-tokio-in-sync-crates, decision/rmcp-feature-set). Precedent for placing a new crate: a crate that cannot be a sole root needs the tree form; a new contract crate on `viola-mcp`'s side must not pull tokio into a sync crate.

@history_item n=17 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** — (MCP tool input validation as landed) handlers take raw arguments, `response` through `Response::parse` (the dialog answer parse `viola-mcp` takes from `viola-agent-claude`), then `validate_paste_text` (decision/mcp-handlers-validate-raw-arguments, contract/mcp-tool-inputs/invalid-params); the MCP-side import the seam must re-route without changing the closed field words.

@history_item n=18 marker=2026-10-26-tokio-rustsec-2026-0386-lock-bump
**2026-10-26-tokio-rustsec-2026-0386-lock-bump** — viola-channel's Tokio client pin `=1.53.3` behind its `tokio` feature; the sync-crates sole-root bans and `channel-tokio-free` stay green; a new crate must keep exact pins and leave this containment unmoved.

@history_item n=19 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — serde_json `unbounded_depth` banned in `deny.toml`; deny-probes at `14/14`, counted as the `probes=(` rows plus the planted channel probe; the bounded-reader census `tests/contract_bounded_readers.rs` requires every product reader bounded or named (decision/bounded-readers-census, decision/serde-json-unbounded-depth-banned). Trap: readers moved into a new crate must stay in the census's scan, and a sync-list change moves the probe count.

@history_item n=20 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — (the product error enums, by census; `Refusal` folded into `AgentError`) `thiserror` derives counted at nine including `AgentError`; `resolve_program` returns `AgentError::ProgramNotFound` in `viola_agent_claude`; `tests/contract_error_bodies.rs` fails on an unnamed error writer or an interpolating message (decision/every-error-writer-named, decision/error-messages-interpolate-nothing). A contract crate adding an error enum moves the census; trap: a bare `Refusal` token also matches `RefusalReason` and revive's private enum.

@history_item n=21 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — (one licence exception and one deny target triple; the R8 strip by exact name; child program resolution) `deny-sync.toml` runs for one triple, a licence exception for an absent crate is dropped (decision/no-stale-license-exceptions), the R8 strip matches names exactly, and `resolve_program` resolves a given path or a bare name on PATH (decision/run-resolves-absolute-program) — the default program and environment strip the adapter takes over.

@history_item n=22 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** — `ServeError`, `StampsError`, `PinError`, `StampsReadError`, `Refused` ratified as named exceptions to the error-enum convention, the census nine excluding `crates/viola-e2e` (decision/error-enum-convention-exceptions); any new divergence from the convention needs its own ruling.

@history_item n=23 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — the Hyprland seam's Address validator lives in the seam crate as the named exception to decision/shared-validators-in-core, and the hyprctl reply parsers join decision/parser-fuzz-scope; precedent for a seam crate holding its own validator and parser coverage.

@history_item n=24 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — API-error classes kept inside the Claude adapter crate (decision/api-error-classes-adapter-only); StopFailure joins the ten hook events (decision/hook-unknown-event-silent-exit) and the unverified-CLI gate's except; adapter-only classification the contract must not leak out of `viola-agent-claude`.

@history_item n=25 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — only one of nine closed cause words crosses out of the adapter, never the error word or text (decision/api-error-classes-adapter-only, decision/api-error-turn-end-text-dropped, contract/channel-frames/hook-event-revalidation); the hook-parsing contract method must carry exactly that word.

@history_item n=26 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — local commands classified only by compiled `viola-agent-claude` names (decision/compiled-classification-sources); the transcript path shape check lives in the Claude adapter crate, called by hook and wrapper, as a second except of decision/shared-validators-in-core (decision/transcript-path-shape-check, decision/transcript-read-bounded); the shape of the hook-event transcript param (contract/wrapper-channel-methods/hook-event).

@history_item n=27 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — delivery confirmation tolerates a trailing ASCII whitespace run, no other difference (decision/delivery-confirmation-trailing-tolerance); the confirmation reads the typed text the adapter produces.

@history_item n=28 marker=2026-11-16-scheduled-wake-count
**2026-11-16-scheduled-wake-count** — Stop's `session_crons` carried only as a count, a non-array writing one drift entry (decision/stop-session-crons-count-only); a hook-shape decision that stays with the Claude hook parsing behind the adapter.

@history_item n=29 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — question option text taken only as strings and crossing into events and `wait`; Stop's `background_tasks` a count only (decision/question-option-text-crosses-boundary, decision/stop-background-tasks-count-only); hook-shape rules the moved hook parsing must keep.

@history_item n=30 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — the start writes the Claude trust record (flag only) through the one guarded writer and reads `CLAUDE_CONFIG_DIR`'s value only when kept (decision/start-writes-trust-record-flag-only, decision/trust-record-writer-guarded, decision/r8-claude-env-strip except); a Claude-specific start step that stays behind the Claude adapter.

@history_item n=31 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — the unverified-CLI gate reads a stamp on which every relied ledger row counts, absent only on the browser-tools-prompt row (decision/unverified-cli-gate, decision/dialog-answers-need-verify-stamp); the version gate and verify ledger stay Claude-only behind the adapter.

@history_item n=32 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — the wrapper relabels a keyless human-filed prompt told as a CLI-scheduled wake origin harness, the named except of decision/harness-prefix-literals; the classification the seam's hook path must keep.

@history_item n=33 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — the identity floor grows eleven to thirteen names, the four hook names not identity (decision/non-identity-hook-names); the capture arm reads its own env names only (decision/capture-arms-isolated); the environment strip the adapter takes over carries this floor.

@history_item n=34 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** — verify's children direct spawns under the R8 strip pasting only compiled literals (decision/verify-children-direct-spawn); the capture arm's names-only mode (decision/hook-capture-arm); verify's Claude-only child set the adapter must not reshape.

@history_item n=35 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — a paste not finished within its compiled bound is cut, bracket closed with no Enter, refused `paste-cut` (decision/send-text-is-one-bracketed-paste, decision/bridge-send-one-bracketed-paste); the send path the seam must leave unchanged.

@history_item n=36 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — the effort-word check lives in the Claude adapter crate beside the claude flag literals, a named exception to shared validators in core (decision/effort-word-check-in-agent-crate); the launch pair crosses onto the child as four argv elements after `--plugin-dir` (decision/launch-pair-argv-crossing) — the launch arguments contract method must keep both.

@history_item n=37 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — adopt places an operator-typed id through the same resume builder (decision/session-id-argv-closed-shape except); adopt's live-elsewhere check joins decision/claude-agents-resolved-from-path; adopt's start runs run's start (trust step, pinned path) — another caller the adapter contract must serve.

@history_item n=38 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — the `switch` channel method mapped to the IPC controls, its params re-checked in the wrapper, and switch's `--model` / `--effort` through the same checks (contract/wrapper-channel-methods/switch, decision/launch-flags-checked); a resume-in-place path through the resume arguments.

@history_item n=39 marker=2026-11-28-console-actions
**2026-11-28-console-actions** — the console's action children are viola's own executable, never a PATH lookup, the except of decision/child-path-trust (ratified 2026-11-30); default-program resolution behind the adapter must not touch this except.

@history_item n=40 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** — decision/switch-refusal-order's running-turn rung reads another switch busy only from its request to the new child's session-start, the row set back to provisional, the operator's word owed; the seam must not move this window.
