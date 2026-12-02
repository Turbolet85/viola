@history_item n=1 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** — retired decision/claude-first-no-adapter-trait for its heir decision/claude-first-behind-adapter-contract (rule and every named test-only exception passed whole), added name/crate/viola-agent and decision/agent-contract-crate-direction, widened decision/sync-crates-tokio-free and decision/fake-agent-feature-on-named-members to viola-agent, moved viola-mcp's edge off viola-agent-claude (decision/mcp-dependencies), and AgentError moved so viola-agent-claude declares no enum of its own. This is the first commit of the seam whose «before» (9cebcc926) the chunk compares against; every row it moved is a place where «unchanged» must be read as «moved behind the contract, behaviour kept».

@history_item n=2 marker=2026-12-01-agent-selection-and-kind
**2026-12-01-agent-selection-and-kind** — the launch line/snapshot gained `agent` (contract/event-data/launch, contract/instance-snapshot/launch, contract/wrapper-event-appends/launch, an absent kind read as claude), open/run/hook gained `--agent` (run-agent, open-agent, hook-agent with fail-open refusal), decision/second-agent-sibling-crate rewritten, and OF-3 ratified the contract's home. These are deliberate additive deltas on the default path: a parity check against pre-seam events/snapshots must expect the extra `agent` key (no `v` move) and the new flags, not count them as a claude behaviour change.

@history_item n=3 marker=2026-12-01-hook-delivery-waits-for-the-append
**2026-12-01-hook-delivery-waits-for-the-append** — spine-tier and SessionEnd hooks now send hook.event as a request answered null after the append (decision/sync-hooks-wait-for-the-append, contract/channel-methods/hook-event, contract/hook-event/notification, decision/hand-rolled-json-rpc-over-ndjson, decision/timestamp-field-names), SessionEnd's direct append only when the frame was never sent (contract/hook-tiers/session-end), and hook-<name>.ndjson gains channel-request/response lines with corr (contract/diagnostics-role-files/hook-name). A wire and diagnostics change made during the epoch: a «before» reading of hook frames or hook role-file lines will differ here by design.

@history_item n=4 marker=2026-12-01-launch-profile-per-adapter
**2026-12-01-launch-profile-per-adapter** — the model word grew `/` and `:` (contract/model-word/format), the launch pair goes on the child argv only for an adapter declaring the flags (contract/child-argv/launch-pair), DEFAULT_PAIR became the Claude adapter's declared default (decision/default-launch-pair), and the env strip became adapter strip + a CLAUDE* floor with claude_env_keep honoured for a claude child alone (decision/child-env-claude-strip, decision/claude-env-stripped-from-child). The claude child's argv and env must read exactly as before; these rows are the ones the proof's argv/env parity exercises.

@history_item n=5 marker=2026-12-01-diagnostics-schema-for-adapters
**2026-12-01-diagnostics-schema-for-adapters** — a connected hook always writes its frame and the deadline bounds only the reply (decision/hook-connect-deadline, decision/spine-hook-loses-event-not-turn, decision/sync-hooks-wait-for-the-append), added decision/hook-frame-send-bound and SessionEnd's never-send-deadline arms, and closed contract/diag-line/format's detail enums to the literals the code emits (PROVISIONAL, delegate). Trap: schemas/diag-line.v1.json lost unwritten words, so a pre-seam diag line carrying a removed word would fail validation today — a schema-parity check must allow for it.

@history_item n=6 marker=2026-12-01-harness-boot-per-adapter
**2026-12-01-harness-boot-per-adapter** — the hook frame write is bounded as a whole at 500 ms or the spine deadline (decision/hook-frame-send-bound rule and why), the spine-deadline exception and the sync-spine/ordering-spine past-the-deadline clauses were taken back (decision/spine-deadline, contract/hook-tiers/sync-spine, contract/hook-tiers/ordering-spine), «always writes» became «always attempts» (decision/spine-hook-loses-event-not-turn, decision/hook-connect-deadline), and viola-e2e now depends on viola-agent (decision/agent-contract-crate-direction). The last chunk before this one, HEAD 06421039b: the rows as it left them are the «after» side of every clause, and the harness boot per kind is what the proof's rehearsal runs on.

@history_item n=7 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the master's text became rows (decision · contract · absence · name · overview), each verified against the code, guards re-pointed and relied claims cut or kept. Explains the handles and `guard:` cells the picked rows carry (e.g. decision/claude-first-behind-adapter-contract's guard claude_adapter_answers_as_its_literals); a «before» reading of the architecture is a row set, not prose.

@history_item n=8 marker=2026-09-28-capability-ledger-and-viola-verify
**2026-09-28-capability-ledger-and-viola-verify** — founded the closed ledger in viola_agent_claude::ledger, `viola verify`, the stamps envelope `{"v":1,…,"data":{"versions":{…}}}` with per-version `rows` and `measured`, the `--record` scrubbed fixtures, the hidden `hook --capture` arm, and the split version gate (pure parse/verdict in the agent crate, I/O in viola_state::stamps); CI runs verify against the fake agent, the real CLI only locally. The origin of clauses 2 and 3: the relied rows, fixtures under fixtures/claude/<cli-version>/ and the stamp the gate reads.

@history_item n=9 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** — Linux only, CI on `ubuntu-latest`, the relied set all rows on every build (LedgerRow::relied() = ALL), program resolution a given path as given or a bare name on PATH, the R8 strip by exact names with claude_env_keep the one pass-list. Bounds clause 1: «every claude test» is the Linux suite on the one runner; Windows/macOS legs are not in the «before» set.

@history_item n=10 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** — removed the budget gate, budget.json, the statusline-rate-limits row and EventKind::BudgetGate, kept every own-format `v` at 1 (decision/protocol-version-bump-rule except), and widened decision/mixed-version-tolerance: a stamp holding a retired ledger row verifies on the relied rows alone. Precedent for reading an older stamp against today's relied set: retired row ids in a stamp are not a red.

@history_item n=11 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — removed the statusline override, `hook statusline` arm and its two ledger rows (absence/status-line-interception), so the relied rows moved 23 → 21 at that point; the stamps' two status-line ids were dropped with `v` kept at 1. Any «before» ledger count must be taken at the anchor commit, since the relied set's size has moved repeatedly since.

@history_item n=12 marker=2026-11-17-standing-live-rig
**2026-11-17-standing-live-rig** — registered the test-only viola-live-rig binary and AGENT_RUN_RIG (never read by viola), made vt100 the rig's screen model (decision/vt100-readiness-gate except, decision/vt100-screen-model), and read the CLI's submit trim live (decision/submitted-form-prompt-match why). The rig is the instrument for clause 4's live drive and its rehearsal under the fake agent.

@history_item n=13 marker=2026-11-17-first-readings-on-the-standing-rig
**2026-11-17-first-readings-on-the-standing-rig** — first named the rig's test-only reading of Claude payload key names outside viola-agent-claude as an exception to the one-crate rule (ratified 2026-11-22). The exception list later carried whole into decision/claude-first-behind-adapter-contract; a proof that adds new rig reads must fit inside it or name a new member.

@history_item n=14 marker=2026-11-17-trust-record-ledger-row
**2026-11-17-trust-record-ledger-row** — Run F (six interactive runs, decision/verify-child-set), decision/trust-record-ledger-row, decision/verify-own-trust-record, the closed trust-writer words reaching the stamps (contract/ledger-stamps/rows), and verify's read of a kept CLAUDE_CONFIG_DIR. The one live reading on 2.1.325 read fail; the row is a per-version question, so «green as before» for trust-record is a measurement, not an assumption.

@history_item n=15 marker=2026-11-18-trust-record-row-read-live
**2026-11-18-trust-record-row-read-live** — added the rig-only hidden `--record-first-screens` (exceptions to decision/verify-record-only-clean, decision/recorded-fixtures-scrubbed, decision/screen-fixtures-signature-rows-only, decision/run-never-reads-screen-content) and measured.first_screen / first_settle_ms in the stamp. The rig tool a red live verify on an unstamped CLI would reach for.

@history_item n=16 marker=2026-11-18-session-folder-trusted-by-viola
**2026-11-18-session-folder-trusted-by-viola** — a start on a verified CLI writes the untrusted spawn folder's trust record (decision/run-start-order), the snapshot `cwd` keys it, and run/revive read a kept CLAUDE_CONFIG_DIR. Part of the default-path start the live drive exercises; on an unverified CLI (2.1.333 with no stamp) the step does not run.

@history_item n=17 marker=2026-11-18-browser-tools-prompt-modal
**2026-11-18-browser-tools-prompt-modal** — added decision/browser-tools-prompt-ledger-row, the one relied row whose `absent` counts toward verified (decision/capability-ledger, decision/cli-capability-ledger, decision/version-verified-all-relied-rows, contract/ledger-stamps/*, contract/viola-verify-output/step-line and summary-line). «Every relied row green» must read `absent` on browser-tools-prompt as green.

@history_item n=18 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** — settled StopFailure's no-ledger-row exception (outcome B) on one contained live reading on claude 2.1.328, server_error only, nothing claimed for other words or versions; widened the rig's test-only reads (StopFailure key names, error word, two lengths). The except «StopFailure is registered with no ledger row and no verify probe» is in the picked rows: no stamp covers StopFailure, so clause 2/3 cannot prove it and it stays a named exception.

@history_item n=19 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — added decision/local-command-context-probe (Run B's eighth paste, /context) and named «any listed command on an unverified CLI» unconfirmable (contract/ok-payload/unconfirmable). On a CLI the ledger holds no stamp for (2.1.333) every listed local command answers unconfirmable, which a live drive there must expect.

@history_item n=20 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — added config.json verify_new_cli (off by default), decision/start-verifies-new-cli-version, decision/no-automatic-reverify-of-red, decision/automatic-verify-attempt-lock and ledger/verify.lock, and moved the automatic verify after the bind in decision/run-start-order; contract/instance-snapshot/cli-verified reads the final verdict. The mechanism by which a live start on unstamped 2.1.333 could stamp itself — at the cost of verify's live starts the scope says P3 must price.

@history_item n=21 marker=2026-11-20-harness-prefix-and-identity-floor-ledger-rows
**2026-11-20-harness-prefix-and-identity-floor-ledger-rows** — added decision/identity-floor-ledger-row and the capture arm's env-names file (contract/hook-capture-arm/env-names-file, decision/probe-capture-arms-inert reads names only), grew the floor past eleven (decision/identity-floor-eleven-names retired) and reworded decision/r8-identity-floor (one floor name is a bundle reading, never met live). A relied row whose pass depends on the CLI's env names, so a new CLI version can turn it red without viola changing.

@history_item n=22 marker=2026-11-21-cross-session-prefix-ledger-row
**2026-11-21-cross-session-prefix-ledger-row** — added decision/cross-session-prefix-ledger-row, the print-mode verify-sender inside Run B (decision/verify-child-set), the `--names-only` capture mode, decision/cross-session-send-by-uds-address (bare session id resolves nothing on 2.1.328's bundle strings), and narrowed contract/unclean-fixture-refusal/absolute-path. The verify child set and relied rows as they stand at the anchor; a «before» stamp counts against this set.

@history_item n=23 marker=2026-11-20-permissionrequest-question-answered
**2026-11-20-permissionrequest-question-answered** — retired decision/permission-request-question-stays-null for decision/permission-request-question-answered (allow with updatedInput, its own relied row and Run C probe), with its strict-kind residual as except; later ratified with decision/permission-request-question-ledger-row. One of the relied rows clause 2 must read green.

@history_item n=24 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — local commands classified by name plus rest (decision/local-commands-by-ledger), confirmed by a transcript stdout echo (decision/local-command-echo-confirmation, decision/local-command-echo-probe), with the unconfirmable cases named (contract/send-results/unconfirmable, decision/every-send-confirmed, decision/send-confirmed-after-the-fact). Rows the live drive's send outcomes are read against.

@history_item n=25 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — replaced the exact match with decision/submitted-form-prompt-match (trailing ASCII whitespace tolerance, ratified trailing-only) and added decision/send-flight-lock. A delivered send's confirmation in the live drive rests on this match.

@history_item n=26 marker=2026-11-15-api-error-turn-end
**2026-11-15-api-error-turn-end** — registered StopFailure as the tenth hook (name/other/hook-stop-failure, contract/hook-to-kind-map/stopfailure, contract/hook-tiers/ordering-spine and sync-spine) with no ledger row (decision/capability-ledger, decision/cli-capability-ledger, decision/capability-ledger-gate excepts) and decision/api-error-turn-end-clears-turn. Origin of the StopFailure exception the picked ledger rows carry.

@history_item n=27 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — TurnEndCause grew to nine words classified inside the Claude adapter (contract/turn-end-cause/cause-set, contract/event-data/turn-ended-cause, contract/hook-to-kind-map/stopfailure) and an unknown error word reads `api-error` (decision/unparseable-external-values-unknown except). Adapter-owned classification that must read as before behind the seam.

@history_item n=28 marker=2026-11-16-scheduled-wake-count
**2026-11-16-scheduled-wake-count** — turn-ended gained `scheduled_wakes` (contract/event-data/turn-ended-scheduled-wakes, contract/event-data/turn-ended-last-assistant-message, contract/channel-methods/wait-wake-kinds), StopFailure writing it null. Part of the turn-ended shape a parity check of events reads.

@history_item n=29 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — on a verified CLI a fired scheduled wake is relabelled harness and keeps the wheel (decision/human-prompt-confirms-wheel-take except, contract/event-data/prompt-submitted-origin, contract/event-prompt-submitted/origin). Verified-only behaviour: on an unstamped CLI the live drive would not see it.

@history_item n=30 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — the readiness gate refuses only a standing modal (decision/screen-signatures-compiled rule and except, decision/vt100-readiness-gate, contract/send-results/input-not-ready, contract/human-hint-lines/input-not-ready). The gate rows the live drive's send passes through.

@history_item n=31 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** — readiness reads the box's own rule and prompt rows beside the footer literals (decision/screen-signatures-compiled, decision/verify-box-wait-for-literal), the stamp gained typed_probe.box_only_guards (contract/ledger-stamps/measured), and screen fixtures keep box rows as literals (decision/screen-fixtures-signature-rows-only). Precedent that a new CLI's screen can move readiness, read through verify.

@history_item n=32 marker=2026-10-19-newer-claude-cli-rows
**2026-10-19-newer-claude-cli-rows** — 2.1.302 hid the first footer literal, so a second input-box literal was compiled and input-box-signature reads three screens; 2.1.302's set was recorded whole and stamped. Precedent and trap for 2.1.333: a newer CLI can pass a short probe yet break the run gate later, which is why a new version is verified, not assumed.

@history_item n=33 marker=2026-11-21-mcp-calls-bounded
**2026-11-21-mcp-calls-bounded** — added decision/mcp-call-deadline (55 s), call-deadline as MCP's own unreachable cause (decision/mcp-unreachable-result-for-every-cause, contract/unreachable-cause/cause-set, contract/mcp-tool-results/instance-unreachable), and re-reasoned decision/mcp-wait-cap and decision/send-time-bound on 2.1.328/2.1.330 readings. MCP rows of the default path; their client-timeout readings are version-bound.

@history_item n=34 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — added decision/paste-bound (5 s), decision/paste-cut-mark, paste-cut detail and rungs (contract/send-refusal/order, contract/refusal-order/send, contract/refusal-reason/not-delivered, contract/send/paste-failure-after-issue) and reworded decision/human-always-wins-wheel. Send rows the live drive's sends stand on.

@history_item n=35 marker=2026-11-21-key-after-a-resize
**2026-11-21-key-after-a-resize** — measured on Linux that real claude keeps a key typed right after a resize (decision/human-key-never-held-behind-resize why) and retired decision/no-key-held-behind-resize. An existing live claude reading the proof can cite rather than repeat.

@history_item n=36 marker=2026-11-15-live-round-on-the-trimmed-product
**2026-11-15-live-round-on-the-trimmed-product** — a live round on the trimmed product set the dialog hold standing at its 3600 s ceiling (decision/dialog-hold, decision/dialog-hold-bound), named trust keys taking the wheel before session-start (decision/wheel-starts-with-driver) and the hold's expiry leaving the CLI dialog drawn (contract/dialog-hold-end/null-reply). Precedent for an earlier live drive's record a clause-4 «before» could compare to.

@history_item n=37 marker=2026-11-18-the-live-home-s-re-stamp-and-the-product-re-pin
**2026-11-18-the-live-home-s-re-stamp-and-the-product-re-pin** — the rig's vh arm reads the real config's key names and a closed needle word (exception widened in decision/claude-first-no-adapter-trait, decision/claude-shapes-in-one-crate, decision/claude-shapes-isolated). Precedent for this chunk's situation: re-stamping the live home and re-pinning the driving product, with the reads such a step may make named in the one-crate exception.

@history_item n=38 marker=2026-11-15-mutation-and-coverage-baselines-green
**2026-11-15-mutation-and-coverage-baselines-green** — the shared root wait bound WITHIN went 7 s → 12 s (decision/root-waits-share-one-bound) and test channel sockets bind under a short /tmp root. A test census across the anchor must allow for test-support changes that are not claude behaviour.

@history_item n=39 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — added the in-place switch (decision/switch-in-place, decision/switch-cli-only, decision/switch-writes-no-user-settings, contract/channel-methods/switch), refusing sends while it stands (decision/send-never-queued), re-appending launch/window and rewriting child_pid; the late session-end of the switched id dropped once. A default-path surface whose launch line now also carries the agent kind (item 2).

@history_item n=40 marker=2026-11-24-viola-adopt
**2026-11-24-viola-adopt** — added adopt (decision/adopt-refuses-live-session, ratified; decision/no-start-over-live-instance, decision/run-refuses-held-name, decision/launch-pair-handed-not-verified, contract/cli-verbs/adopt, contract/cli-json-output/adopt-refusal-codes, contract/child-argv/resume). Adopt is named in scope's «In» surfaces and its start reuses run's, so it falls inside the parity.

@history_item n=41 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — added the wrapper-only child-exited kind (contract/event-data/child-exited, contract/wrapper-event-appends/child-exited, contract/normalised-event-kinds/child-exited, decision/wrapper-events-log-only, contract/hook-event/kind) and rewrote decision/up-selection-rule and decision/one-gone-reader on it. `up` is an «In» surface; its selection now reads this record.

@history_item n=42 marker=2026-11-23-model-and-effort-at-launch
**2026-11-23-model-and-effort-at-launch** — every start hands a model/effort pair, never verified (decision/launch-pair-handed-not-verified), the launch kind/snapshot field, revive's recorded pair (decision/revive-pair-from-record, decision/recorded-pair-on-child-argv), DEFAULT_PAIR (decision/default-launch-pair) and the model word (contract/model-word/format). The pair rows the launch-profile chunk later moved behind the adapter; their «before» form is this one.

@history_item n=43 marker=2026-11-25-placing-without-moving-the-view
**2026-11-25-placing-without-moving-the-view** — verify refuses an untrusted folder (decision/verify-refuses-untrusted-folder, exit 1, no stamp, untrusted-folder code on process-exit). A live verify of 2.1.333 started from an untrusted folder writes no stamp — a cost the live-step plan must avoid.

@history_item n=44 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** — a SIGKILLed verify leaves its own one-key trust record (decision/verify-own-trust-record, decision/verify-removes-only-own-dirs excepts). Trap for a live verify stopped hard during the drive.

@history_item n=45 marker=2026-11-22T17-29-41Z-wrap
**2026-11-22T17-29-41Z-wrap** — ratified the Epoch 4 delegate marks across the ledger/verify/rig rows above and corrected decision/viola-home-resolution (verify child takes the home by --home), contract/hook-to-kind-map/permissionrequest and decision/verify-never-types-into-dialog, adding decision/permission-request-question-ledger-row. Sets the standing state of most picked ledger rows.

@history_item n=46 marker=2026-11-30-version-done-check
**2026-11-30-version-done-check** — the 0.2.0 close's version check added switch to contract/cli-exit-21/socket-dir-refused. Part of the viola-0.2.0 close the scope names as the second «before» anchor (c3b6223b9).

@history_item n=47 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — verify gained interactive PTY runs against the live installed claude, locally only, with screen signatures compiled and validated per version, the full gate on a verified CLI and the partial gate otherwise. Origin of decision/real-cli-probe-local-only and decision/partial-gate-on-unverified-cli: a live verify costs real starts and CI never runs one.

@history_item n=48 marker=2026-09-29-verify-stamped-test-homes-and-harness
**2026-09-29-verify-stamped-test-homes-and-harness** — harness homes stamped at boot by `viola verify` against the fake agent, root homes by `stamped_home` at a recorded version, `run --local-live` the one real-claude verify home, refused under CI. The harness boot path the last chunk made per-adapter; the fixture version a stamped home uses is what clause 2 replays.
