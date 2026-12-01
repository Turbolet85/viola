@history_item n=1 marker=2026-09-24-three-os-ci-headless-harness-skeleton
**2026-09-24-three-os-ci-headless-harness-skeleton** (harness builds in its own target dir) — `viola-e2e` was made to declare a no-op `fake-agent` feature because cargo-mutants passes the literal feature to package-scoped runs; the origin of decision/members-declare-fake-agent-feature: any new contract crate (`viola-agent` or similar) must declare a `fake-agent` feature too, or `run --mutants --package` fails.

@history_item n=2 marker=2026-09-24-supply-chain-and-workflow-gates
**2026-09-24-supply-chain-and-workflow-gates** (Lint row from sync-crates.txt, Supply-chain stage) — the Lint `cargo check` reads one `-p` per crate in `scripts/sync-crates.txt` (an empty list fails), the `deny-sync.toml` tokio ban runs per sync crate as sole root, and `viola-e2e` is never a sole root; a new tokio-free contract crate joins `sync-crates.txt` with its creation and must pass the sole-root ban (decision/sync-crates-without-tokio, decision/tokio-banned-per-sync-crate).

@history_item n=3 marker=2026-09-24-workspace-tree-and-code-graph-planes
**2026-09-24-workspace-tree-and-code-graph-planes** (orphans gate, release-check, fuzz lock audit) — `scripts/orphans-check.sh` runs per lib/bin target and `release-check.sh` judges the release build carrying `viola` alone; a new crate adds a lib target the orphans gate walks and must stay out of the release artifact's test-only features (decision/cargo-modules-orphans-gate, decision/release-build-viola-only).

@history_item n=4 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** (identity floor, viola-agent-claude unit oracle) — the R8 strip's oracle became a literal copy of the product's `IDENTITY_FLOOR`, never imported; when the strip moves behind the adapter the test oracle must stay a literal, not re-pointed at a contract constant (decision/identity-floor-tested-against-literal-copy, decision/literal-test-oracles).

@history_item n=5 marker=2026-09-29-t15-07-57-wrap
**2026-09-29-t15-07-57-wrap** (registry migration: §2 lift) — records why `crates/viola-e2e` is the one test-only crate: tokio clients kept off the root and sync crates, never a tokio-ban root, no wrappers allowlist or `--exclude`; a new contract crate must not take a tokio dev-dependency nor become a second test-only member (decision/single-test-only-crate, decision/test-only-e2e-crate).

@history_item n=6 marker=2026-09-29-fake-agent-drift-contract
**2026-09-29-fake-agent-drift-contract** — fixed the harness-prefix list in viola-agent-claude's `prompt-submitted` normalisation and made `contract_fake_agent_drift` compare hook stdin byte for byte against recorded sets; hook parsing moving behind the adapter must leave both the M2 prefixes and the drift contract green unedited (decision/fake-agent-contract-suite, decision/harness-turn-keeps-the-wheel).

@history_item n=7 marker=2026-10-03-mutation-scoring-completion
**2026-10-03-mutation-scoring-completion** (run --mutants --package) — `--package` accepts only `viola` or a `crates/<member>` whose manifest declares `fake-agent`, else `package-refused` exit 2; a new contract crate is only scorable at the boundary audit if it declares the feature (contract/harness-run/package-refused).

@history_item n=8 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** (the typed text, the empty-text refusal) — `typed_text` gained its second product caller (the MCP side) and the send refusal order took `empty-text`; this is the typed-text normalisation `viola-mcp` imports from `viola-agent-claude` today, which the seam must re-route without moving any send expectation (decision/sent-text-typed-form, decision/send-refusal-order).

@history_item n=9 marker=2026-10-09-inner-cr-and-crlf-in-a-sent-text
**2026-10-09-inner-cr-and-crlf-in-a-sent-text** — pinned `typed_text_drops_every_trailing_newline`, `typed_text_every_inner_cr_is_one_lf` and the 512-case property in viola-agent-claude; these are the guards named on decision/sent-text-typed-form, and their module path must survive the move behind the contract.

@history_item n=10 marker=2026-10-13-epoch-4-cleanup
**2026-10-13-epoch-4-cleanup** (moved unit tests re-cited after the send and human split) — precedent for a pure-move refactor: every test kept its name and cases (223 test lines before and after) and the plan re-cited only the files; the seam's "no expectation edited" proof follows the same form, with re-cited paths an amendment, not a test edit.

@history_item n=11 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** (the agents parser, the fake agent's agents files) — landed `claude agents --json` parsing in viola-agent-claude (`AgentsList`, property, `claude_agents_json` fuzz target) and the fake agent as `claude` on a test-scoped PATH with no env var; revive/up/list reading agents through the seam must keep these parser surfaces and the no-env stand-in (decision/agents-stub-from-files-no-env, decision/parser-property-fuzz-coverage).

@history_item n=12 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — the controls completeness case walks `VIOLA_*` literals from the product sources (viola-e2e left out) against the `SETTINGS` table; a new product crate's sources join that walk, so no new variable may appear unlisted (decision/controls-not-disableable).

@history_item n=13 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (the CI gates: the channel tree form, rmcp features, deny-probes) — set the sync-crate check to four crates (viola-agent-claude among them), dropped `viola-channel` from the sole-root list because no listed crate depends on it, added `channel-tokio-free.sh` and moved deny-probes to 13/13; MCP handlers use the Tokio client and are tested via the transport-free `Tools` handle. A contract crate depended on by both the root and `viola-mcp` changes this graph: its place on the sync list and the channel/rmcp scripts must be re-read (decision/viola-channel-tokio-free, decision/mcp-handlers-use-tokio-client).

@history_item n=14 marker=2026-10-17-optional-plugin-install
**2026-10-17-optional-plugin-install** — added `tests/cli_plugin_install.rs` (owner-only modes, MCP-only marketplace, widened-home refusal); the plugin dir stays Claude-only behind the adapter, and these cases must stay green unedited (decision/plugin-install-owner-only, decision/plugin-marketplace-mcp-only).

@history_item n=15 marker=2026-10-25-windows-endpoint-admission
**2026-10-25-windows-endpoint-admission** (nextest the only supported runner) — plain `cargo test` is unsupported with known-cause reds; the "whole existing suite green" proof for this chunk is read under nextest / `agent-run run`, never plain cargo test.

@history_item n=16 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the start's home-tree checks; remove-the-guard witnesses bounded) — `check_home_tree` walks `plugin/<key>/` and the pinned copy before any log, and a remove-the-guard witness that lets a product process start must be bounded by `WITHIN` (an unbounded one hung 27 min); a Claude-only plugin path relocated behind the adapter must keep the tree check, and any control the chunk writes must be bounded (decision/bounded-remove-the-guard-witness, decision/widened-home-tree-refused-at-start).

@history_item n=17 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** (deny-probes 14/14; the bounded-reader enumeration) — the serde_json `unbounded_depth` ban with its probe, and `contract_bounded_readers.rs` whose census walks the product source roots with literal `BOUNDARIES` rows naming each reader's file; moving the agents drain, version-gate drain or env-keep reader into a new crate moves rows of that census (decision/bounded-readers, decision/no-serde-json-unbounded-depth).

@history_item n=18 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (`resolve_program`'s error after `Refusal`; the error-body enumeration) — `viola_agent_claude::Refusal` folded into `AgentError`, and `contract_error_bodies.rs` holds a census of every product error writer over `PRODUCT_ROOTS` with `thiserror_messages_interpolate_nothing`; a contract error type or a new crate's error writer must be named in that enumeration and interpolate nothing (decision/error-writers-each-named, decision/thiserror-messages-interpolate-nothing).

@history_item n=19 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — built `tests/cross_exit_causes.rs` with one negative per cause and its hint, `no_two_codes_share_a_hint`; the default-program and pinned-copy refusals (`program-not-found`, `pinned-hash-mismatch`) are causes of this table that must read unchanged through the seam (decision/hint-names-its-cause).

@history_item n=20 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (program resolution on PATH; the R8 strip by exact name) — `resolve_program` resolves a given path or a bare name on PATH with `AgentError::ProgramNotFound` alone, and the strip is by exact name with `claude_env_keep`; these are the default-program and env-strip decisions the contract must carry, behaviour unchanged (decision/r8-claude-env-strip, decision/claude-env-strip).

@history_item n=21 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the supply-chain advisories with no ignore) — `deny.toml` reached `ignore = []` before the rmcp exceptions; a new crate's dependencies must add no advisory ignore beyond the two ratified grounds (decision/no-advisory-ignored).

@history_item n=22 marker=2026-11-13-epoch-8-cleanup
**2026-11-13-epoch-8-cleanup** (2. Test Strategy) — added decision/os-gated-cases-in-binary-root: a split test binary keeps OS-gated cases in its root file; binds any test-file split the seam's move prompts.

@history_item n=23 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — the last seam crate added (`viola-hyprland`): fake agent extended to stand as `hyprctl`, a new BOUNDARIES row, property and fuzz targets for its parsers; the nearest precedent for how a new adapter crate's test surfaces were added and which rows moved (decision/fake-agent-as-claude, decision/fakes-for-external-services, decision/bounded-readers-keep-the-cap).

@history_item n=24 marker=2026-11-14-hyprland-exact-frame-bound-pinned
**2026-11-14-hyprland-exact-frame-bound-pinned** — `viola-hyprland`'s own unit tests serve hyprctl by a planted stub because cargo-mutants runs only the mutated package's tests, so root tests cannot kill a crate's mutants; trap for the contract crate: its own mutants need kills inside its own package (decision/fakes-for-external-services except).

@history_item n=25 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — a start writes no `settings.json` and hands the child no `--settings`; plugin rewritten on start alone; the plugin step behind the adapter must keep decision/plugin-rewritten-on-start and contract/viola-run-start/settings as they read.

@history_item n=26 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — StopFailure joined the registered hooks (ten events) with a synthetic payload and no ledger row; the hook-event registry and hook parsing the seam carries must keep that count and exception (decision/hook-payloads-recorded-by-verify).

@history_item n=27 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — local commands classified by name with per-command post-conditions and the unconfirmable cases; this is Claude-specific ledger behaviour the root reaches today, which must stay Claude-only behind the adapter with its guards unedited (decision/local-command-post-condition, decision/local-command-unconfirmable).

@history_item n=28 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — real claude is reached only locally through verify, the standing live rig and gated scripts, never CI; this chunk holds no live round, so its proof is fake-agent and recorded fixtures only (decision/real-claude-local-only, decision/standing-live-rig).

@history_item n=29 marker=2026-11-17-supply-chain-green-and-booted-tests-end
**2026-11-17-supply-chain-green-and-booted-tests-end** — widened the advisory ignore to two grounds (rmcp feature; unmaintained upstream re-read each epoch) and added the tied-verify kill witness; any new dependency the contract crate brings is held to those two grounds alone (decision/no-advisory-ignored, decision/no-ignored-advisories, decision/tied-verify-kill-witness).

@history_item n=30 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — the version gate reads verified when every relied row counts (absent only on browser-tools-prompt) and verify's step/summary lines took `absent`; the version gate and ledger stay Claude-only behind the adapter, these rows reading as before (decision/version-gate-needs-all-relied-rows, contract/verify-output/step-line).

@history_item n=31 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — the readiness gate's verdict reads compiled signatures plus compiled shapes; readiness mode is one of the contract's methods, and decision/screen-signatures-only must hold unchanged through it.

@history_item n=32 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — the identity floor grew to 13 names, rows dropped their counts, and decision/strip-control-oracle-keeps-guarded-names was added; any remove-the-guard control over the strip moved behind the adapter must use an oracle keeping the floor names.

@history_item n=33 marker=2026-11-20-permissionrequest-question-answered
**2026-11-20-permissionrequest-question-answered** — question answers gained the PermissionRequest route; the dialog answer parse `viola-mcp` takes from `viola-agent-claude` is one of the hook shapes that stays Claude-only behind the adapter (decision/dialog-answer-mapping, contract/hook-decision-body/question).

@history_item n=34 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — CLI and MCP payloads identical save MCP-only `call-deadline`; re-routing `viola-mcp` off `viola-agent-claude` must keep that parity (decision/cli-mcp-identical-payloads).

@history_item n=35 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** (built-state rows) — added decision/run-start-verify-and-trust-after-bind and widened decision/readiness-gate-tested-by-refusals and decision/screen-signatures-only; the start sequence `run`/`revive`/`adopt` share runs verify and trust steps the contract must leave in the same order.

@history_item n=36 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — launch arguments (model/effort) reach the child, recorded by a `launch` start line and the fake agent's start receipt; launch arguments are a contract method, so contract/run-start-events/order and the default-pair BOUNDARIES row stand unchanged.

@history_item n=37 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — added decision/child-argv-read-from-proc (argv claims read from `/proc` cmdline, not the receipt) and adopt's shared start; a test asserting launch or resume arguments routed by the seam must read the child's live cmdline.

@history_item n=38 marker=2026-11-27-epoch-5-cleanup-2
**2026-11-27-epoch-5-cleanup-2** — decision/unit-tests-inline gained its except: an oversize unit-test module splits into sibling path files keeping its module path; the form for any unit module the seam's move enlarges.

@history_item n=39 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — added decision/boot-paths-declared-once (the entry point and the one shared start of run/revive/adopt) and the relied-count except on decision/literal-test-oracles; routing the shared start through the adapter changes a boot path, which this row makes a declared fact of the chunk.

@history_item n=40 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — added decision/inherited-path-reads-census and decision/unit-start-read-seam-in-code (an in-process unit start kept off host tools by a seam in code, never env/flag/feature); a contract seam exercised at the unit tier must follow that injection form and any new PATH-reading test joins the census.
