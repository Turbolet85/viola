@history_item n=1 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — landed the hook fail-open matrix, the hook stdin + prompt property at 512 cases and the `hook_stdin` fuzz target; moved the forced-panic case and the perf rows to the "Hook perf gate" tail. The hook parse this chunk moves behind the adapter seam is held by exactly these witnesses (decision/hooks-fail-open, decision/property-fuzz-for-parsers); they must stay green unedited.

@history_item n=2 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** — built `run --perf` with named hook rows and the forced-panic case `hook_forced_panic_fails_open_with_one_role_line_and_one_detail_line` behind the test-only `FAKE_AGENT_HOOK_PANIC` seam. Rerouting hook parsing must keep the timed path and the panic seam (decision/hook-panic-payload-to-detail-file, decision/fake-agent-panic-seam-test-only, perf-budgets rows).

@history_item n=3 marker=2026-09-29-fake-agent-drift-contract
**2026-09-29-fake-agent-drift-contract** — widened the harness-origin prefixes to four (raw start, no trim) and made the fake-agent drift contract byte-for-byte per recorded set. Pins contract/prompt-submitted/origin-harness and decision/fixture-drift-byte-compare, which the Claude adapter's prompt normalisation must keep.

@history_item n=4 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** — named `viola_core::SPINE_DEADLINE` (perf gate reads it) and the hook `CONNECT_DEADLINE`; landed the vt100 feed property and `vt100_feed` fuzz target. The readiness gate moving through the contract keeps these constants and the panic-poison property (decision/vt100-feed-panic-safe, decision/spine-deadline-single-source).

@history_item n=5 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** — landed Path 2 (`path2_send_confirms_with_cl1_events`), the `paste_text` fuzz target and the chaos home carve-out for `tests/chaos_feed_panic.rs`. The send confirmation path this chunk reroutes is witnessed here; the chaos home stays outside G2/G4/secret scan.

@history_item n=6 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — dialog tier fixtures, matcher evaluation in the fake agent, Path 4 (`tests/cli_answer.rs`) and the five perf rows with `pre-tool-use` on an unstamped session. `src/run/dialog.rs` moving behind the contract must keep these Path 4 and perf witnesses (contract/hook-decision/*, contract/dialog/one-pending).

@history_item n=7 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** — a running turn refuses `send` with turn-running; every test that sends twice ends the first turn with a scripted Stop; added the turn-running control negative. Bears on contract/viola-send/turn-running and the send refusal order the gate keeps.

@history_item n=8 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — `SIGNATURES` feed the full gate on a verified CLI and verify's settle; screen fixtures are signature-rows-only, checked scrub-as-detector. Screen signatures stay compiled in the Claude adapter per the scope; decision/screen-fixture-scrub-as-detector and decision/screen-signatures-only rest here.

@history_item n=9 marker=2026-10-06-local-command-and-paste-framing-rows
**2026-10-06-local-command-and-paste-framing-rows** — framing tier recorded (`UserPromptSubmit.paste-<n>`, clear variants) and replayed under `--framing`; the unwrap's framing cases in `viola-agent-claude`. The send/classify path consumes these rows; the replay contract must stay byte-exact.

@history_item n=10 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** — `send`'s local verdicts landed: `unconfirmable` exit 0 with send-confirmed{confirmed:false}, `/clear` confirmed by a new session, slash text off the list `no-prompt-submitted`, the `send_under_the_paste_hint_` pair; `send_local_command_` units. These are the witnesses of `src/run/send/classify.rs` behaviour (contract/viola-send/unconfirmable, contract/viola-send/off-list-slash-text).

@history_item n=11 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — readiness gate verdict ready / wait / input-not-ready with `GATE_MAX_WAIT` 8 500 ms pinned by a unit case; `send` re-reads human-typing and turn-running after the gate; the `verify_window_`/paste-hint kill lines moved by design. Trap: kills move only for a by-design floor with a two-sided control (contract/readiness-gate/gate-max-wait, decision/send-refusal-order).

@history_item n=12 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** — the matcher compares normalised `prompt-submitted.text` with the typed text; `typed_text` table in `viola-agent-claude`; `trailing_newline` tests. The send confirmation reached through the contract must keep the typed-text form (decision/sent-text-typed-form).

@history_item n=13 marker=2026-10-09-epoch-3-cleanup
**2026-10-09-epoch-3-cleanup** — typed text drops every trailing CR/LF; `empty-text` refusal right after control-character with five unit cases; `typed_text` has two product callers. Anchors decision/empty-text-refused-before-the-wheel and the send refusal order.

@history_item n=14 marker=2026-10-09-inner-cr-and-crlf-in-a-sent-text
**2026-10-09-inner-cr-and-crlf-in-a-sent-text** — every inner CR / CRLF is typed as one LF; `typed_text_every_inner_cr_is_one_lf` table and property; send cases in `src/run/send/relabel.rs`. Guards of decision/sent-text-typed-form and contract/viola-send/inner-cr.

@history_item n=15 marker=2026-10-13-epoch-4-cleanup
**2026-10-13-epoch-4-cleanup** — re-cited the moved unit tests after the pure-move split of `src/run/send.rs`: `trailing_newline` tests across `src/run/send/classify.rs`, `relabel.rs`, `send.rs`; `send_local_command_` in `classify.rs`, every test keeping its name and cases. Precedent for this chunk: a pure move keeps test names and cases, and the masters re-cite the new file sites.

@history_item n=16 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — the agents parser as landed (`AgentsList`/`AgentsFailure`, `agents_parse_*`, property with committed regressions, `claude_agents_json` fuzz target), the fake agent as `claude` answering from files beside its exe, the test-scoped PATH, and the board witnesses. The live-session listing this chunk reroutes with a neutral row type is held by these (decision/agents-parser-fails-to-unknown, decision/agents-proptest-reparse-oracle, decision/agents-stub-from-files-no-env).

@history_item n=17 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — `/compact` confirmed by a same-session compact session-start inside `COMPACT_CONFIRM_WINDOW`; twelve `send_local_command_` functions in `src/run/send/classify.rs`; `send_compact_confirm_window_is_its_own_bound`. Witnesses of decision/compact-confirmed-by-same-session and decision/compact-confirm-window.

@history_item n=18 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — dialog hold unit cases on the injected clock in the root bin (`read_hold`, expiry's one `dialog-expired`, `pending_dialog` before the line, hook bound, timeout margin); `dialog_hold_s` control row. `src/run/dialog.rs` moving through the contract must keep these clock-driven cases (decision/dialog-hold-read-once, decision/dialog-hold-expiry, decision/pending-dialog-before-its-line).

@history_item n=19 marker=2026-10-19-overseer-switch-to-viola
**2026-10-19-overseer-switch-to-viola** — named `question_option_details_*` (`dialog.rs`) and `turn_ended_background_tasks_*` (`hook.rs`) unit cases and the integration readings. These are the hook payload parse witnesses for contract/question-event/option-details and contract/dialog-data/null-details.

@history_item n=20 marker=2026-10-19-newer-claude-cli-rows
**2026-10-19-newer-claude-cli-rows** — the `SIGNATURES` input-box literals became two (`for agents`, `(shift+tab to cycle)`) pinned by `resting_footer`; long-turn screen arm. Screen signatures stay compiled in the Claude adapter; the gate reading them must keep these pins.

@history_item n=21 marker=2026-10-25-windows-endpoint-admission
**2026-10-25-windows-endpoint-admission** — every root-bin scoped log capture goes through `crate::test_support::with_scoped_default`; a bare `with_default` loses lines registered first on another thread. Trap if hook/dialog/gate unit tests move modules or crates: keep captures on the helper.

@history_item n=22 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** — hook impostor rows in both fail-open matrices, `hook_refuses_an_unverified_server_inside_hook_handle`, `ask_writes_no_frame_to_a_server_that_is_not_the_recorded_wrapper`, SessionEnd direct append, the hook unit impostor varying start time. `src/cmd/hook.rs` refactors must keep these (decision/hook-dialog-no-frame-to-impostor, decision/session-end-direct-append, contract/hook-decision/server-verify-failed).

@history_item n=23 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** — the hook's event and dialog paths run the instance check before any `config.json` read or obs init; `hook_refused_by_the_instance_check_fails_open_and_writes_nothing`; hook line cases run in a viola-made instance dir (`Env::Made`). Order trap for moving hook parse code (decision/hook-instance-check-first, decision/hook-line-cases-in-made-instance-dir).

@history_item n=24 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — `tests/contract_bounded_readers.rs` with literal `BOUNDARIES`/`EXCEPTIONS` tables and a census of product source roots. Moving a bounded reader (version gate drain, dialog hold reader) to another file or crate must keep its row and witness standing (decision/bounded-readers, decision/contract-tables-are-literal).

@history_item n=25 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** — cap-driving witnesses for the bounded readers (`read_hold_keeps_no_key_past_the_frame_cap` in `src/run/dialog.rs`, `drain_keeps_cap_bytes_of_an_endless_pipe` in `src/run/version_gate.rs`); `resolve_program` returns `AgentError`; `tests/contract_error_bodies.rs` census of error writers. The census reads file sites, so moves must update its tables without changing expectations.

@history_item n=26 marker=2026-10-31-exit-cause-code-catalogue
**2026-10-31-exit-cause-code-catalogue** — `unwrapped-name` built with its hint, `e1_send_naming_an_unwrapped_row_is_unreachable` holding it. Bears on decision/unwrapped-name-never-a-target and decision/row-name-never-a-target when the agents row type turns neutral.

@history_item n=27 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — program resolution on PATH (`AgentError::ProgramNotFound` alone), relied set 24 on every build with literal `STEPS_PASS`/`ROW_IDS`/`LEDGER_ROWS`, the OS-gate census. Context for the adapter's agent-specific code and the ledger rows that stay compiled in the Claude adapter.

@history_item n=28 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** — ~ contract/readiness-gate/gate-max-wait: the input box reads up on its rule and prompt rows with no footer literal; + decision/screen-fixture-box-rows-as-literals. The gate behaviour this chunk reroutes is stated by this row.

@history_item n=29 marker=2026-11-14-hyprland-seam
**2026-11-14-hyprland-seam** — added the hyprctl reader to decision/bounded-readers-keep-the-cap, hyprctl reply parsers to decision/property-tests-on-parsers and decision/parser-property-fuzz-coverage, and the fake agent as hyprctl. Precedent for a second seam crate (viola-hyprland) with its own stub tests for mutation scope.

@history_item n=30 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — removed the budget rung from decision/send-refusal-order, the thresholds reader from decision/bounded-readers-keep-the-cap, retired exit 11 (contract/viola-send/exit-11), and let a stamp holding a retired row verify (decision/version-gate-needs-all-relied-rows). The send order and version gate the contract reaches are as these rows now read.

@history_item n=31 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — narrowed contract/viola-hook/exit-code and contract/viola-hook/stdout to `viola hook <event>`, dropped the status-line shell-out from bounded readers, and left one `--capture` arm ahead of the hook instance check (decision/hook-instance-check-before-config). The hook verb's current entry-point shape this chunk preserves.

@history_item n=32 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — contract/event-data/turn-ended gained `cause` on an API-error end; contract/viola-send/turn-running accepts after an API-error end; StopFailure registered with a synthetic payload only (decision/hook-payloads-recorded-by-verify except); decision/send-cases-copy-recorded-fixtures added. Bears on cry-q23354ui's `hook_stop_failure_names_the_cause_of_each_cli_error_word` and the StopFailure parse moving into the adapter.

@history_item n=33 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — contract/event-data/turn-ended's `cause` became one of nine closed words. The StopFailure test whose causes read swapped (cry-q23354ui) checks this mapping; no order promise is stated in this row.

@history_item n=34 marker=2026-11-16-scheduled-wake-count
**2026-11-16-scheduled-wake-count** — + contract/dialog-data/scheduled-wakes and + contract/turn-ended/scheduled-wakes; turn-ended data keys four. Stop payload parsing moving into the adapter must keep `scheduled_wakes` by array length only.

@history_item n=35 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — decision/send-confirmation-exact-match replaced by decision/send-confirmation-trailing-trim-match (guards `submitted_form_takes_a_trailing_run_the_cli_trims`, `submitted_form_refuses_every_other_difference`); contract/viola-send/records holds the submitted text; fake agent `--trim-prompt-end`. The delivery confirmation reached through the contract is this match.

@history_item n=36 marker=2026-11-16T06-05-33-wrap
**2026-11-16T06-05-33-wrap** — the founder ratified StopFailure with no ledger row and the send trailing-only tolerance (state standing). Both rules this chunk carries through the seam are settled, not provisional.

@history_item n=37 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — local commands classified by name (contract/driver-send/local-command), `/mcp` confirmed by a new stdout tag (decision/local-command-post-condition), echo-confirmed with no transcript is unconfirmable (contract/send-result/unconfirmable, decision/local-command-unconfirmable); − decision/local-command-exact-match, its rule homed in architecture; + decision/stamping-verify-passes-transcript. The local-command list and post-conditions reached through the contract (`src/run/send/{classify,echo}.rs`).

@history_item n=38 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — the live rig exception added to decision/never-parse-rendered-child-screen, decision/discipline-at-every-layer, decision/no-blanket-approval-tests; decision/real-claude-local-only names the rig; the trim set read live in decision/send-confirmation-trailing-trim-match's why. No live start is in scope here, so these exceptions are not extended.

@history_item n=39 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — decision/version-gate-needs-all-relied-rows counts `absent` on the browser-tools-prompt row; decision/ledger-row-verify-probe reads pass/absent/fail. The version gate and ledger rows stay in the Claude host half per the scope's allow-list.

@history_item n=40 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** — the StopFailure exception settled on one live reading (outcome B, no recorded fixture); fake agent `--turn-fail`. The synthetic StopFailure payload remains the test input for the hook's StopFailure parse.

@history_item n=41 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — `/context` joins `/mcp` under the stdout-tag post-condition (decision/local-command-post-condition); fake agent echoes the `/context` probe (contract/fake-agent-input/echo-command). Part of the local-command list moving through the contract.

@history_item n=42 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — + decision/fired-wake-keeps-wheel (guard `path5_a_fired_wake_keeps_the_driver_wheel_its_next_send_and_its_dialog`); fake agent `--stop-crons`/`--wake-after-ms`. The prompt-submitted relabel the hook path performs must keep this.

@history_item n=43 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — decision/screen-signatures-only reads compiled shapes over the literals (modal label row's option shape, box rows below it). The readiness predicate reached through the contract evaluates exactly these signatures.

@history_item n=44 marker=2026-11-20-permissionrequest-question-answered
**2026-11-20-permissionrequest-question-answered** — a question first raised by PermissionRequest is answered PermissionRequest allow with updatedInput (contract/hook-decision-body/question, contract/hook-decision/question, decision/dialog-answer-mapping). The dialog answer body moving into the adapter must keep both routes.

@history_item n=45 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — decision/literal-test-oracles reworded with no count; + decision/strip-control-oracle-keeps-guarded-names. Tests must keep literal oracles, never import the adapter's own lists.

@history_item n=46 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** — send-tool hooks left out of the dialog tier in decision/fixture-drift-byte-compare and decision/fake-agent-matches-recordings; synthetic send-tool payloads in decision/fake-agent-replays-recorded-bytes. Bears on the hook event dispatch the adapter now owns.

@history_item n=47 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — decision/send-refusal-order gained the paste-cut rungs; contract/viola-send/paste-cut, contract/viola-send/during-a-blocked-paste, contract/send-event-log/send-issued, contract/viola-send/paste-framing. The send gating reached through the contract keeps this order.

@history_item n=48 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — decision/readiness-gate-tested-by-refusals gains one delivered case past a quoted modal label; decision/screen-signatures-only takes its full parenthetical; the rig exceptions restored and decision/live-rig-reads-compiled-shapes split out. The readiness gate's test strategy as it stands now.

@history_item n=49 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — the config.json default-pair reader joined decision/bounded-readers-keep-the-cap. Current member list of the bounded-readers row.

@history_item n=50 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — decision/session-live-read-fails-open covers adopt (a failed claude agents read passes it). The listing read reached through the contract must keep this fail-open.

@history_item n=51 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — contract/viola-send/turn-running covers a standing switch; decision/unverified-cli-send-only names switch beside answer; − decision/unverified-cli-gates-answer-only. Send gating and the unverified-CLI rule as now worded.

@history_item n=52 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — contract/event-log/start-wheel-record gains the trust-key human wheel before session-start; + decision/start-lines-read-from-start-offset. Hook session-start ordering and readers of a start's lines.

@history_item n=53 marker=2026-11-27-epoch-5-cleanup-2
**2026-11-27-epoch-5-cleanup-2** — decision/unit-tests-inline except: a too-large unit-test module splits into sibling `#[path]` files keeping its module path. Precedent if hook/dialog/gate/send test modules move with their code.

@history_item n=54 marker=2026-11-28-console-scaffold
**2026-11-28-console-scaffold** — decision/literal-test-oracles except: the relied-row count read from the ledger's count constant with one literal pin. Bound on how tests may import adapter constants.

@history_item n=55 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — decision/tests-never-read-host-sessions binds every start of a verb reading the claude agents list in the background. The listing behind the contract must still only reach the planted fake claude in tests.

@history_item n=56 marker=2026-11-29-session-workspace-restored-by-up
**2026-11-29-session-workspace-restored-by-up** — + decision/inherited-path-reads-census (guard `inherited_path_builders_plant_a_stand_in_compositor`): every inherited-PATH read under the tests is a census row. Any test moved or added for the adapter must be named there.
