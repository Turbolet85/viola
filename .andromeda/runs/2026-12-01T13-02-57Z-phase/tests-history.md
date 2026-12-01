@history_item n=1 marker=2026-09-24-quality-gates
**2026-09-24-quality-gates** (the `viola_name` seed fuzz target) — `viola_name` became the pre-parser seed target in the separate `fuzz/` workspace. This is the precedent for a closed name-word validator under fuzz/property. The widened model-word grammar (`/` `:`) is a validator of the same kind and may owe a target or property case under decision/property-and-fuzz-layer and decision/fuzz-separate-workspace.

@history_item n=2 marker=2026-09-25-pty-wrapper-on-windows
**2026-09-25-pty-wrapper-on-windows** — Replaced the 14-name S6 literal with the measured 11-name identity floor plus the prefix and persistent-set rule, and made `IDENTITY_FLOOR` the product's strip list. The viola-agent-claude unit oracle is a literal copy. E2 checks `env_stripped_count` / `env_stripped_known` / `env_kept` and that 0 canaries reach the child. This is the origin of decision/identity-floor-tested-against-literal-copy and the process-start{claude-child} env rows, which the two-tier strip (adapter set plus viola's CLAUDE floor) restructures.

@history_item n=3 marker=2026-09-27-wrapper-channel
**2026-09-27-wrapper-channel** (E2 fd premise fix) — E2 reads the live child's `/proc/<pid>/fd` table, which must show nothing of viola's: no socket and no path under the home. This is not "fds 0/1/2 plus the slave". It is the premise behind decision/fd-test-reads-live-child-table, which the E2 strip scenario this chunk extends rests on.

@history_item n=4 marker=2026-09-29-fake-agent-drift-contract
**2026-09-29-fake-agent-drift-contract** — `contract_fake_agent_drift` compares the fake agent's hook stdin byte for byte with the recorded fixtures. This is the root of decision/fake-agent-and-verify-fixtures-are-contract. Any new launch flag or model word the fake agent is handed must not drift it from the recorded CLI.

@history_item n=5 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** (paste_text fuzz target) — `validate_paste_text` joined the fuzz targets against a per-char oracle, with byte-exact seeds under `.gitattributes` and a 512-case property. This is the template for putting a closed character-class validator (here the grown model grammar) under proptest and fuzz (decision/fuzz-corpora-byte-exact, decision/proptest-parser-invariants).

@history_item n=6 marker=2026-10-07-live-rows-and-paste-shapes-on-the-dev-host
**2026-10-07-live-rows-and-paste-shapes-on-the-dev-host** (the floor's Linux reading) — On `claude` 2.1.287 the Linux dev host showed 12 names in a hook's environment: four outside the eleven, and three of the eleven absent. The floor and the literal oracle stayed eleven. This is a trap for this chunk: which names are Claude's own strip set and which are viola's floor is a measured, OS-dependent question.

@history_item n=7 marker=2026-10-10-budget-governor
**2026-10-10-budget-governor** (out-of-range config falls back) — An out-of-range config value falls back to that key's default with exactly one `parse-rejected{config-json, malformed}` line and never refuses the start. This is the origin of decision/bad-config-value-falls-back, which binds how a config.json default model word that fails the grown grammar is read.

@history_item n=8 marker=2026-10-11-the-board-viola-list
**2026-10-11-the-board-viola-list** — `list` rows escape every control character, `\n`, `\t`, DEL and C1 included, and `wait`/`last` keep `\n` and `\t`. The board is pinned by literals in `tests/cli_list.rs`. This governs how a recorded model word holding `/` or `:` shows on the board (decision/list-row-control-escaping, decision/human-output-as-literals).

@history_item n=9 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** (test data) — The fake agent stands as `claude` in a test-scoped bin dir and answers from files beside its exe with no env var. Every test-started `list`/`revive` runs under a test-scoped `PATH`, so a test never reads the host's live sessions. This is the origin of decision/agents-stub-from-files-no-env and decision/fake-agent-on-test-path, which bound the program-resolution clause (run/open/up keep the user's resolution).

@history_item n=10 marker=2026-10-16-remove-the-browser-leg
**2026-10-16-remove-the-browser-leg** (secret-scan classes) — `secret-scan` keeps `claude-stripped` (twelve canaries) among its classes. This is the row behind contract/secret-scan-class/claude-stripped. Moving the strip into two tiers must keep every stripped CLAUDE* canary under this class.

@history_item n=11 marker=2026-10-17-end-to-end-path-binary-and-harness-legs
**2026-10-17-end-to-end-path-binary-and-harness-legs** — Widened the E2E regex to `^(path[0-9]*|tui|mcp|cross|chaos|contract)_` and made the integration layer its complement; ratified at 2026-10-20-t06-58-31-wrap. This is the base of decision/e2e-layer-by-binary-prefix: a new strip or launch test binary's prefix decides its layer.

@history_item n=12 marker=2026-10-17-cli-machine-contract
**2026-10-17-cli-machine-contract** — Landed the completeness case `every_flag_variable_and_config_key_is_a_row_of_the_table` over `--help` options, the `VIOLA_*` literals and `schemas/config.v1.json` (equal to `CONFIG_KEYS`). Added `config_key_does_not_disable_the_identity_strip`. A test-started viola drops `VIOLA_NAME`/`VIOLA_DIR`/`VIOLA_BIN`. This holds decision/no-switch-disables-a-control and decision/test-started-viola-drops-env: the scope's "no new config key, no env var" is checked here, and the strip control row must survive the two-tier split.

@history_item n=13 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (two entries) — First, `tests/tui_env_strip.rs` makes its home through `create_private_dir`, never `create_dir_all`, because a plain home is refused by the read rule. Second, a remove-the-guard witness that lets a product process start must be bounded by `WITHIN`, after an unbounded one hung 27 minutes. Both bind the strip guard `tui_env_strip` and decision/bounded-remove-the-guard-witness.

@history_item n=14 marker=2026-10-27-pinned-copy-race-and-reproducible-builds
**2026-10-27-pinned-copy-race-and-reproducible-builds** — The pinned copy's absent-copy write became a no-clobber placement of a closed temp file, witnessed by `place_private_new_placed_copy_execs_at_once` (ETXTBSY). This is the origin of decision/placed-copy-execs-at-once, which the start shared by run/revive/adopt relies on when it resolves and spawns the child program.

@history_item n=15 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — Added `tests/contract_bounded_readers.rs` with literal `BOUNDARIES`/`EXCEPTIONS` tables and a census of product readers: each is bounded in-statement or named with a witness. This is decision/bounded-readers. Any new reader of an adapter declaration, model word or strip-name source must join it.

@history_item n=16 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (five entries) — Landed:
- the error-body enumeration `tests/contract_error_bodies.rs`, with `product_error_writers_are_each_named` and `thiserror_messages_interpolate_nothing`;
- the planted-value boot through `OuterPty::spawn_without` env_set "as `tests/tui_env_strip.rs` does";
- `assert_error_body_clean` reporting class `planted`;
- `env_keep_keeps_no_key_past_the_frame_cap` as the `claude_env_keep` reader's cap-driving witness;
- `resolve_program` returning `AgentError` (`ProgramNotFound`).

A model-word or adapter refusal is a new error writer that must be named and must interpolate nothing (decision/error-payloads-sanitized, decision/error-writers-each-named, decision/thiserror-messages-interpolate-nothing).

@history_item n=17 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (four entries) — The OS scope is Linux only (absence/windows-and-macos-support). Program resolution is a given path as given or a bare name on `PATH` (`resolve_program`), and the `.cmd`/`.bat` refusal is retired. The R8 strip removes names by exact match, its exception is `config.json` `claude_env_keep` alone (the registry reader is retired), and the floor and its literal stay eleven. E2 holds that a `claude_env_keep` name survives. These are the standing strip and resolution semantics the two tiers and the user's program resolution must keep.

@history_item n=18 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (three entries) — The child's fd inheritance on portable-pty `=0.9.0` was read live: 31 fds, no viola socket, nothing under the home. The 11-name floor reads "measured on the retired Windows host". The CLI tests run over `std::process::Command` with literal pins; trycmd and assert_cmd are gone. These bear on E2's live fd claim, on the floor's provenance and on decision/cli-e2e-via-process and decision/cli-fixed-strings-pinned-by-literal.

@history_item n=19 marker=2026-11-06-version-done-check
**2026-11-06-version-done-check** (the leading-slash rule) — `tests/cli_slash_args.rs` holds that a leading-slash argument is never taken as a prompt; the rewritten-path warning is retired. A model word may now hold `/` and crosses onto the child's command line as one argv element, so contract/cli-argv/leading-slash is the neighbouring rule to keep distinct.

@history_item n=20 marker=2026-11-13-epoch-8-cleanup
**2026-11-13-epoch-8-cleanup** — Dropped the Cookie clause from decision/logs-carry-no-secrets, decision/no-secrets-in-logs and decision/secrets-never-in-logs, and retired contract/secret-scan-class/cookie. These no-secret rows now name only the stripped CLAUDE* values, which the two-tier strip must keep out of every log.

@history_item n=21 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — The fake agent also stands as `hyprctl` by its file name, with its mode read from a file beside its exe. contract/fake-agent-cli/argv-only-options gained that exception, decision/fake-agent-as-claude and decision/fakes-for-external-services gained hyprctl, and decision/ci-never-real-claude extended to hyprctl. The hyprctl reply parsers joined the property and fuzz rows. This is a precedent for widening the fake-agent rows and the parser-coverage rows (decision/parser-property-fuzz-coverage, decision/property-tests-on-parsers) when a new parser or validator lands.

@history_item n=22 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — Retired the budget fields from contract/viola-list-json/items and decision/snapshot-replay-fields, and added decision/retired-words-as-fixtures: retired words live as committed fixtures outside the identifier-probed paths. This governs how an older recorded launch line or config value is kept and read under the grown model grammar.

@history_item n=23 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — Added contract/viola-run-start/settings: a start hands its child no `--settings` and writes no `settings.json`. contract/fake-agent-cli/settings stays (`--settings` accepted). Injecting the adapter's declared flags must leave the child's argv with no settings layer.

@history_item n=24 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** — Added decision/one-verify-stamp-per-build: stamped homes copy one verify stamp per build under a lock. Kept decision/verify-driven-tests-20s-kill's rationale. New strip or launch tests that start from `stamped_home` inherit this.

@history_item n=25 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — Added decision/standing-live-rig (one committed rig, `viola-live-rig`, whose rehearsals run in CI and whose live arm refuses under CI) and widened decision/real-claude-local-only to the rig's live starts. Ratified at 2026-11-22T17-29-41Z-wrap. Any live reading of the strip names or the model grammar against the real CLI goes through this rig.

@history_item n=26 marker=2026-11-17-booted-wrapper-does-not-outlive-its-test
**2026-11-17-booted-wrapper-does-not-outlive-its-test** — Reworded decision/wrapper-drop-guard to the parent-death tie, and added decision/no-untied-viola-spawn (a census over every root test source) and decision/tied-child-spawn-thread. New root tests that spawn viola with a declared launch profile must spawn through the tied builder.

@history_item n=27 marker=2026-11-17-supply-chain-green-and-booted-tests-end
**2026-11-17-supply-chain-green-and-booted-tests-end** — decision/rstest-case-tables gained its except: viola-e2e and viola-core carry no rstest, and a shared helper's own cases are labelled tables. Relevant if the model-word validator lands in `viola-core` (one of the scope's two candidate homes) or its cases go into a shared helper.

@history_item n=28 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** — Added decision/live-failing-reading-not-verification: a failing or confounded live reading is recorded as read, never as verification. This binds how a live reading of the adapter strip or the grown model word is recorded.

@history_item n=29 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — Moved decision/root-wait-bound and decision/within-7s-wait-bound to 12 s, and decision/mutants-kill-below-cargo-mutants-timeout to the 15 s default kill (below the 20 s floor). These are the bounds new strip and launch tests' waits must sit under.

@history_item n=30 marker=2026-09-28-mutation-testing-to-the-epoch-boundary
**2026-09-28-mutation-testing-to-the-epoch-boundary** — Removed every per-chunk, pre-push and CI mutation gate; `run --mutants` is named-only and the audit runs at the epoch boundary. This is the origin of decision/mutation-at-epoch-boundary, so this chunk owes no mutation run, only the per-chunk remove-the-guard controls.

@history_item n=31 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** (six entries) — The identity floor grew from 11 to 13 names. decision/r8-claude-env-strip, decision/claude-env-strip and decision/literal-test-oracles dropped their counts and name "every identity-floor name". Added contract/claude-fixtures/env-names, contract/fake-agent-hooks/session-start-env and decision/strip-control-oracle-keeps-guarded-names: a remove-the-guard control over the strip needs an oracle that keeps the guarded floor names, because an oracle keeping none cannot see the floor. All were ratified at 2026-11-22T17-29-41Z-wrap. These are the closest precedent for this chunk's split of the strip into an adapter tier and viola's CLAUDE floor.

@history_item n=32 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** — contract/fake-agent-receipt/start began carrying `pid` and the print-mode prompt, and decision/fake-agent-replays-recorded-bytes gained the synthetic send-tool exception. This is the start receipt's history before model and effort joined it.

@history_item n=33 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — Widened contract/fake-agent-cli/argv-only-options to a fake-args file beside the exe, read ahead of argv with argv winning, and gave decision/fake-agent-argv-only the matching except. This is how a test hands the fake agent declared launch flags. Unknown arguments stay ignored (contract/fake-agent-cli/unknown-arguments).

@history_item n=34 marker=2026-11-22-lineage-registry
**2026-11-22-lineage-registry** — Added `parent?`/`role?` to contract/viola-list-json/items, lineage to decision/snapshot-replay-fields with the last line winning, and the lineage line to contract/run-start-events/order and contract/boot-readiness/events. This is the pattern each start-record field has followed, the launch pair's included.

@history_item n=35 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** (seven entries) — The direct predecessor of this chunk. It added:
- the launch line, third among the start records (contract/run-start-events/order, contract/boot-readiness/events at four lines);
- `model?`/`effort?` on contract/viola-list-json/items (ratified at 2026-11-27T19-07-11Z-wrap);
- the config.json default-pair reader to decision/bounded-readers-keep-the-cap;
- the model and effort handed on argv to contract/fake-agent-receipt/start;
- the launch pair to decision/snapshot-replay-from-log, proved through `list --json` after a killed wrapper's cut snapshot, because a revive over a replayed snapshot is refused cwd-missing;
- launch to decision/snapshot-replay-fields, the last launch line winning.

Every reader of a recorded model word the grown grammar must keep sits in these rows.

@history_item n=36 marker=2026-11-23-viola-open-2
**2026-11-23-viola-open-2** (six entries) — Covers:
- contract/viola-list-json/items gained `window?`/`origin?`;
- a start under `--origin` gained a window line;
- the fake agent also stands as `foot`, the terminal stand-in (decision/fake-agent-on-test-path, decision/fake-agent-as-claude, decision/fakes-for-external-services);
- the replay recovers window;
- the new decision/echo-oracle-skips-allowed-word.

`open`'s terminal argv is where the scope says a `/` or `:` model word must cross safely, and the clause that keeps the user's program resolution on `open` rests on this stand-in.

@history_item n=37 marker=2026-11-24-viola-up
**2026-11-24-viola-up** (two entries) — Added decision/child-fd-table-read-after-launch-settles (the fd guard reads the child's table once the launch settles), contract/fake-foot/spawn-record and decision/stand-in-terminal-tree-teardown (one shared teardown). All were ratified at 2026-11-27T19-07-11Z-wrap. `up`'s re-open argv is a site of the program-resolution clause, and the fd row is the E2 strip scenario's settle trap.

@history_item n=38 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** (two entries) — Added decision/child-argv-read-from-proc: a claim about the child's argv is read from the live child's `/proc` cmdline, because the start receipt records no argv. Widened decision/real-claude-local-only to the gated live-reading scripts. This is how this chunk must witness the injected flags and a model word placed as one argv element.

@history_item n=39 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — Added the switch frame verb (nine frame verbs), refused unverified-cli like answer. contract/json-rpc-errors/-32602 now carries `data: null` on a switch's invalid params. Switch is a reader and validator of the model word the grown grammar widens.

@history_item n=40 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** (two entries) — Added decision/boot-paths-declared-once: the entry point plus the one shared start of run/revive/adopt, and a chunk that changes either changes the boot path. decision/literal-test-oracles gained its except: the relied-row count is read from the ledger's constant at every test site, with one literal pin. Both were ratified at 2026-11-30T17-16-05Z-wrap. This chunk changes that shared start (the default pair and the flags injected, the strip tiers), so the boot-path rule binds it.

@history_item n=41 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — decision/tests-never-read-host-sessions widened to every start of a verb that reads the claude agents list in the background, which must run with `PATH` set to one bin dir alone. Program-resolution tests on run/open/up must keep this.

@history_item n=42 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — Added decision/events-read-after-stop-keeps-the-home: a case that reads an instance's events after stopping its wrapper uses the stop that keeps the test home. This applies to strip and launch cases that read `process-start{claude-child}` or launch lines after a stop.

@history_item n=43 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** (five entries) — Covers:
- decision/test-viola-drops-session-vars gained the origin-word except;
- decision/fresh-home-per-test gained the shared stand-in compositor under `CARGO_TARGET_TMPDIR`;
- decision/inherited-path-reads-census was added: every inherited-`PATH` read is a row of one closed census;
- decision/unit-start-read-seam-in-code was added: an in-process start is kept off host tools by a seam set in code on the launch, never by an env var, flag or feature;
- decision/rig-rehearsal-stand-in-compositor was added.

All were ratified at 2026-11-30T17-16-05Z-wrap. Program resolution "as the user's" is bounded by these test-side PATH rules, and the launch-profile declaration must not add an env/flag/feature seam.

@history_item n=44 marker=2026-12-01-hook-and-readiness-seam
**2026-12-01-hook-and-readiness-seam** — Added decision/control-edit-still-compiles. A remove-the-guard control that drops an entry of a fixed-size array moves the array's length with the line, and the adapter's mappings end in a wildcard arm so a control edit still compiles. This bears directly on controls over the identity-floor array and the adapter's declared strip set and flags behind the agent contract.
