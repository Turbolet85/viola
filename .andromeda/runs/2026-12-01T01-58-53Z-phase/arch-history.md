@history_item n=1 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Established Decisions: 3 rows) — retired `decision/claude-first-no-adapter-trait` into its heir `decision/claude-first-behind-adapter-contract` (all Claude-specific logic, the hook JSON parsing, dialog answer mapping, identity strip, program resolution and the Claude half of the version gate, lives only in `viola-agent-claude`, the one adapter; other layers speak normalised events), keeping every named test-only exception whole. This chunk is that row's Part 2: moving hook, dialog, gate, send and listing calls behind the contract is what the heir promises, and its guard `claude_adapter_answers_as_its_literals` and except list must survive unchanged. The heir deliberately leaves the contract's home crate unnamed (OF-3 owed).

@history_item n=2 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Infrastructure Patterns + Occupied Resources: the contract crate) — added `decision/agent-contract-crate-direction` (viola-agent sync, std-only, depends on viola-core alone; root bin, viola-agent-claude and viola-mcp depend on it) and `name/crate/viola-agent`, both PROVISIONAL on the delegate's word (OF-3); widened `decision/sync-crates-tokio-free` and `decision/fake-agent-feature-on-named-members` to name viola-agent; rewrote `decision/mcp-dependencies` (viola-mcp takes viola-agent, no normal edge to viola-agent-claude). The `Agent` trait growth here must keep viola-agent tokio-free and viola-core-only, and OF-3 stays the operator's open fork this chunk carries (cry-gefgqk4y).

@history_item n=3 marker=2026-11-30-agent-adapter-seam
**2026-11-30-agent-adapter-seam** (Conventions + Established Decisions: error enums) — `AgentError` moved to viola-agent and viola-agent-claude only re-exports it, so `decision/one-error-enum-per-crate`, `decision/thiserror-per-crate-anyhow-in-bin` and `decision/thiserror-one-enum-per-crate` gained «viola-agent-claude declares none of its own». Any error the new hook/dialog/readiness/send/listing trait methods return must stay in viola-agent's one enum, not reopen an enum in the adapter.

@history_item n=4 marker=2026-11-12T03-23-49-rows
**2026-11-12T03-23-49-rows** — the masters became rows (1062), each handle verified against the code; every later entry names what it changed by handle. The picked rows (e.g. `decision/claude-shapes-in-one-crate`, `decision/hook-output-one-crate`, `decision/root-bin-consumes-normalised-events`, `decision/second-agent-sibling-crate`) are the rows this chunk's expected amendments must cite.

@history_item n=5 marker=2026-09-27-hooks-to-normalised-events
**2026-09-27-hooks-to-normalised-events** — built the hook verb's map to normalised kinds and the served `hook.event` (re-validated 5 hook kinds, appended `source:"hook"`, `-32603` on append failure), the CLI paste pair unwrap and the classify-raw-prefix → unwrap → un-escape order, with viola-agent-claude gaining serde/serde_path_to_error. Origin of the parse that `src/cmd/hook.rs` still reaches by name; the order (`decision/prompt-normalise-order`) and tolerant drift-reporting parse must survive the move behind the contract.

@history_item n=6 marker=2026-09-28-hook-perf-gate
**2026-09-28-hook-perf-gate** (the `FAKE_AGENT_HOOK_PANIC` seam) — the hook panic seam lives in `src/cmd/hook/seam.rs`, called in `hook()` right after obs init and before the stdin lock, the one exact-path G2 exemption. Re-plumbing `src/cmd/hook.rs` must keep the seam's place and file, or G2 and the fail-open panic proof break.

@history_item n=7 marker=2026-10-04-readiness-gate-and-timing-constants
**2026-10-04-readiness-gate-and-timing-constants** — the screen model is the pure `viola_agent_claude::screen::Screen`, fed on `run`'s feed thread in `src/run/gate.rs` through the tee, each feed under `catch_unwind`, poisoning until resize; `SPINE_DEADLINE` lives in viola-core and the hook's 750 ms `CONNECT_DEADLINE` is crate-private, asserted below it. This is the readiness split (screen in the adapter, gate thread in the root) the chunk reaches through the contract; vt100 stays only in the adapter crate.

@history_item n=8 marker=2026-10-04-confirmed-send-with-cl-1-records
**2026-10-04-confirmed-send-with-cl-1-records** — landed `send-issued`/`send-confirmed`/`send-refused`, the wrapper-only `driver` relabel of the in-flight prompt and the partial gate on an unverified CLI. Sets the send/confirmation records and relabel that `src/run/send.rs` and `slot.rs` implement and that must behave identically after the seam move.

@history_item n=9 marker=2026-10-04-wait-and-last
**2026-10-04-wait-and-last** — `WaitFeed` wake under one Mutex+Condvar, the hook line appended inside that lock, `last` updated under the append's lock (fold of a macOS red where `last` read an older turn). The ordering mechanism behind events reaching the log; bears on carried freight cry-q23354ui (hook fire-and-forget, one server thread per connection) and on whether any master row promises event order.

@history_item n=10 marker=2026-10-04-dialog-answers-by-dialog-id
**2026-10-04-dialog-answers-by-dialog-id** — served `hook.dialog` `{kind, data, hook_event, tool?, input?, continuation?}`, the PermissionRequest continuation rule, `src/run/dialog.rs`'s `DialogSlot` and viola-agent-claude's pure `dialog` module (insta snapshots in `src/snapshots/`). The dialog mapping and answer body this chunk routes through the contract; the continuation and exactly-once rules must not move.

@history_item n=11 marker=2026-10-04-running-turn-refusal
**2026-10-04-running-turn-refusal** — `run::send::append_hook_event` marks the running turn before the hook line is appended, keyed on kind alone (prompt-submitted starts, turn-ended/session-start/session-end end, activity leaves). Kind-keyed logic now lives in `slot.rs`; once the hook path yields contract-normalised events this keying must still read viola-core kinds, not Claude names.

@history_item n=12 marker=2026-10-04-the-wheel
**2026-10-04-the-wheel** — a human-filed `prompt-submitted` moves the wheel before its line is appended (a CI-measured race); the wheel in `src/run/wheel.rs`. An order promise (`decision/human-prompt-confirms-wheel-take`) the refactor of the hook→append path must preserve; relevant to cry-q23354ui's fork on ordered events.

@history_item n=13 marker=2026-10-05-real-cli-verify-probes
**2026-10-05-real-cli-verify-probes** — compiled `SIGNATURES` in the adapter and `run` passes `Some(&SIGNATURES)` exactly when `cli_verified`, so a verified CLI gets the full gate and an unverified one the partial gate. That switch in `src/run/gate.rs`/`run.rs` is a named session-path use of `viola_agent_claude` the contract must now carry, signatures staying compiled in the adapter.

@history_item n=14 marker=2026-10-19-newer-claude-cli-rows
**2026-10-19-newer-claude-cli-rows** — `SIGNATURES.input_box` gained `(shift+tab to cycle)` because 2.1.302 hides `for agents`; the readiness rule unchanged. Precedent that signature literals change per CLI version inside the adapter only, which the seam must keep invisible to `gate.rs`.

@history_item n=15 marker=2026-11-13-verify-readiness-on-the-input-box
**2026-11-13-verify-readiness-on-the-input-box** (Established Decisions: 2 rows) — `decision/screen-signatures-compiled` reads the box's own rule and prompt rows beside footer literals (rule ≥ 40 chars). Part of the readiness predicate this chunk moves behind the contract; ratified 2026-11-27.

@history_item n=16 marker=2026-11-20-a-quoted-modal-never-blocks-a-send
**2026-11-20-a-quoted-modal-never-blocks-a-send** — `decision/screen-signatures-compiled`, `decision/vt100-readiness-gate` and `contract/send-results/input-not-ready` now read a standing modal, with the quote except (not option-shaped, box rows below). The current readiness predicate the contract's readiness method must return unchanged.

@history_item n=17 marker=2026-10-07-send-waits-out-the-paste-hint
**2026-10-07-send-waits-out-the-paste-hint** — `GATE_MAX_WAIT` 8.5 s; on a verified CLI a quiet screen with no box waits in `Screen::verdict`, `Gate::wait_ready` unchanged; second wheel/turn read after the gate. Trap stated: any case reading a verified literal-less screen through a clock that never advances now waits forever — test fakes for a contract readiness method must advance the clock.

@history_item n=18 marker=2026-10-06-local-command-send-outcomes
**2026-10-06-local-command-send-outcomes** — `send` consumes `LOCAL_COMMANDS`; classification at slot reservation, `/clear` claimed by a session-start of a new id against the remembered id held in memory under the in-flight lock, unconfirmable cases answered at once. The local-command list and post-condition claims this chunk reaches through the contract from `classify.rs`/`slot.rs`.

@history_item n=19 marker=2026-10-18-compact-post-condition-ledger-row
**2026-10-18-compact-post-condition-ledger-row** — `PostCondition::CompactedSession` on `/compact`, its own 40 s `COMPACT_CONFIRM_WINDOW`, `SendSlot::window()` the one bound. Another post-condition kind the contract's confirmation surface must express beside new-session and none.

@history_item n=20 marker=2026-11-16-local-command-delivery
**2026-11-16-local-command-delivery** — by-name local-command classification, stdout-echo confirmation by counting transcript tags (`src/run/send/echo.rs`), the optional `transcript` param on `hook.event`. `echo.rs` is a scope file; the echo post-condition and transcript shape check move behind the contract without behaviour change; ratified 2026-11-17.

@history_item n=21 marker=2026-10-07-a-send-ending-in-a-newline-is-confirmed
**2026-10-07-a-send-ending-in-a-newline-is-confirmed** — the typed text is taken once by `viola_agent_claude::hook::typed_text` and is the only text `send` uses (classification, match, `text_bytes`, paste). A direct adapter call in `send.rs` that the contract must carry.

@history_item n=22 marker=2026-10-09-inner-cr-and-crlf-in-a-sent-text
**2026-10-09-inner-cr-and-crlf-in-a-sent-text** — `typed_text` maps CR LF and lone CR to LF and strips trailing CR/LF (`decision/typed-text-normalisation`); `typed_text` has two product callers (wrapper `send` and client `refusal_of`). Both callers move behind the seam together.

@history_item n=23 marker=2026-10-07-live-rows-and-paste-shapes-on-the-dev-host
**2026-10-07-live-rows-and-paste-shapes-on-the-dev-host** — `hook::unwrap_pastes` frame rules (two newlines before, one/two after) and the measured cross-session form. The normalisation the hook parse performs inside the adapter; unchanged by the move.

@history_item n=24 marker=2026-11-16-send-confirmation
**2026-11-16-send-confirmation** — `decision/submitted-form-prompt-match` (compared inside the agent crate after normalisation, trailing whitespace tolerance) and `decision/send-flight-lock` (post-gate section, hook.event claim, turn and wheel moves under one flight lock). The match stays in the adapter; the flight lock bounds how the seam may reorder the claim path.

@history_item n=25 marker=2026-11-22-paste-write-bounded
**2026-11-22-paste-write-bounded** — `decision/paste-bound`, `decision/paste-cut-mark`, `paste-cut` detail and the full send refusal order. Agent-neutral send rules in the root; the seam must not move them into the adapter.

@history_item n=26 marker=2026-11-14-budget-gate-removed
**2026-11-14-budget-gate-removed** (Conventions/Established Decisions: send refusal order) — removed the budget rung from `contract/refusal-order/send` and `contract/send-refusal/order`. Today's order is the one the send path must keep.

@history_item n=27 marker=2026-10-16-unwrapped-sessions-on-the-board
**2026-10-16-unwrapped-sessions-on-the-board** — the agents read: spawned by `list`, `revive`'s preflight and verify's Run B through `run::agents` (`read_logged`: R8 strip, `take(MAX_FRAME + 1)`, 5 s kill, `agents-probe` pair), parsed by the pure `viola_agent_claude::agents::parse` into rows or `AgentsFailure`; joined by `viola_state::board::join`. The exact listing this chunk re-types with a neutral row; the join on pid and session id and the failure-degrades rule must survive.

@history_item n=28 marker=2026-10-17-mcp-server-for-drivers
**2026-10-17-mcp-server-for-drivers** (MCP list builds the board and reads agents) — MCP `list` makes the same agents read through `list::board_document` and `run/agents.rs` on a blocking thread. A further consumer of `src/run/agents.rs` and `src/cmd/list.rs` the neutral row must serve.

@history_item n=29 marker=2026-11-28-fleet-console-view
**2026-11-28-fleet-console-view** — `decision/agents-join-read-ungated` now names `viola console`, which runs the same agents read on its own thread. One more caller of the listing the seam changes.

@history_item n=30 marker=2026-10-19-dialog-hold-for-the-driver
**2026-10-19-dialog-hold-for-the-driver** — configurable `dialog_hold_s` (`DialogHold`), `dialog-expired`, `pending_dialog` written before the dialog line, hook reply bound `DIALOG_HOLD_MAX + 5 s` with `hooks.json` timeout 3615. The dialog hold the scope says goes through the contract; the hold is agent-neutral and its ceiling now standing (2026-11-15-live-round).

@history_item n=31 marker=2026-11-20-permissionrequest-question-answered
**2026-11-20-permissionrequest-question-answered** — retired `decision/permission-request-question-stays-null` for `decision/permission-request-question-answered`: allow with `updatedInput` = tool input plus answers, through its own ledger row. Part of the dialog answer mapping that moves behind the contract.

@history_item n=32 marker=2026-11-22-epoch-4-cleanup
**2026-11-22-epoch-4-cleanup** (Conventions: PermissionRequest map) — `contract/hook-to-kind-map/permissionrequest` gains the `plan` arm for an unmatched ExitPlanMode (unmeasured live). The current hook→kind map the adapter's hook parse must still produce.

@history_item n=33 marker=2026-11-16-granular-api-error-cause
**2026-11-16-granular-api-error-cause** — `contract/hook-to-kind-map/stopfailure` classifies the CLI's error word inside the Claude adapter into one of nine `TurnEndCause` words held in viola-core; unknown words read `api-error`. Precedent for the split this chunk generalises: Claude names parsed in the adapter, neutral cause in core; ratified 2026-11-17.

@history_item n=34 marker=2026-11-19-a-live-stopfailure-payload
**2026-11-19-a-live-stopfailure-payload** — settled StopFailure as registered with no ledger row and no verify probe (outcome B), and extended the test-only except of `decision/claude-shapes-in-one-crate`/`decision/claude-shapes-isolated`/claude-first to the rig's StopFailure readings. That except list is the census allow-list's analogue; the move must not grow it.

@history_item n=35 marker=2026-11-19-context-as-a-local-command
**2026-11-19-context-as-a-local-command** — restored «private» in the claude-shapes excepts by dropping separators' spaces to fit the 200-character bound; added `decision/local-command-context-probe`. Trap: the except cell is at its length bound, so naming the PROVISIONAL host-half allow-list there will not fit.

@history_item n=36 marker=2026-11-17-first-readings-on-the-standing-rig
**2026-11-17-first-readings-on-the-standing-rig** — first test-only exception to `decision/claude-shapes-in-one-crate` (the rig reads captured UserPromptSubmit key names, never a value). Origin of the named-exception pattern for Claude shapes outside the adapter that this chunk's census allow-list follows.

@history_item n=37 marker=2026-11-16-wait-wake-condition
**2026-11-16-wait-wake-condition** — `wait` wakes by event kind alone (whatever `background_tasks`), activity and harness prompts never wake. Hook events reaching `WaitFeed` must stay viola-core kinds for this rule to hold after the move.

@history_item n=38 marker=2026-11-16-scheduled-wake-count
**2026-11-16-scheduled-wake-count** — `turn-ended` gains `scheduled_wakes` (session_crons length, count only) and StopFailure writes it null. A field the adapter's Stop parse produces that must survive.

@history_item n=39 marker=2026-11-19-a-fired-scheduled-wake-keeps-the-wheel
**2026-11-19-a-fired-scheduled-wake-keeps-the-wheel** — on a verified CLI an unsent human-filed prompt with no key since and a counted wake is relabelled `harness`, wheel kept. Wrapper relabel logic tied to `cli_verified` and the counted wake that the seam must keep in the root.

@history_item n=40 marker=2026-09-29-fake-agent-drift-contract
**2026-09-29-fake-agent-drift-contract** — the four compiled `HARNESS_PREFIXES` in viola-agent-claude, matched on the raw start; escaped cross-session prefix files `harness`. The classification the hook parse does in the adapter.

@history_item n=41 marker=2026-11-24-switching-a-session-s-model-and-effort
**2026-11-24-switching-a-session-s-model-and-effort** — `decision/send-never-queued` refuses a send while a switch stands; `contract/hook-event/appended-line` drops the old child's late `session-end` once after a respawn. Wrapper-side screening of hook events on the append path this chunk re-plumbs.

@history_item n=42 marker=2026-11-29-up-after-a-graceful-shutdown
**2026-11-29-up-after-a-graceful-shutdown** — `contract/hook-event/kind`: a `hook.event` may carry only the five hook kinds, never the wrapper kind `child-exited`. Constraint on what the contract's hook method may yield.

@history_item n=43 marker=2026-11-14-status-line-interception-removed
**2026-11-14-status-line-interception-removed** — removed the `hook statusline` arm; the word now takes the unknown-event exit 0; `--capture` is one arm. Defines the hook verb's current arm set in `src/cmd/hook.rs`.

@history_item n=44 marker=2026-10-26-server-verification-before-any-frame
**2026-10-26-server-verification-before-any-frame** (the hook's one connect) — event and dialog paths share one connect: snapshot read, `connect_by`, `verify_server`; failure records `server-verify-failed` and fails open. Hook transport stays agent-neutral in the root while only parsing moves.

@history_item n=45 marker=2026-10-26-home-and-code-bearing-file-integrity
**2026-10-26-home-and-code-bearing-file-integrity** (the hook's instance check) — `canonical`/`trusted` in `src/cmd/hook.rs` run before diagnostics level and obs init on every arm; snapshot read through `read_snapshot_or_replay`. Order in `hook.rs` (`decision/hook-without-trusted-instance-exits-silently`) the refactor must not disturb.

@history_item n=46 marker=2026-11-01-unix-endpoint-and-home-hardening
**2026-11-01-unix-endpoint-and-home-hardening** (a client's refused socket directory) — the hook's `NotSent::SocketDir`/`Asked::SocketDir`, one `hook-decision` with `socket-dir-refused`. Another hook-path outcome in `hook.rs` that stays unchanged.

@history_item n=47 marker=2026-10-27-bounded-inputs-at-every-boundary
**2026-10-27-bounded-inputs-at-every-boundary** — `decision/bounded-readers` census (`tests/contract_bounded_readers.rs` names each bounded read and its witness); [Screen Model] parse-rejected detail `panicked`/`oversize` in `src/run/gate.rs`. Moving the hook stdin read or the agents read must keep each read bounded in its statement or the census table must follow.

@history_item n=48 marker=2026-10-13-epoch-4-cleanup
**2026-10-13-epoch-4-cleanup** (send and human split by phase) — split `src/run/send.rs` into `send/{slot,classify,params,budget,relabel,test_support}.rs`. Defines the file layout the scope's census counts reference.

@history_item n=49 marker=2026-10-31-sanitised-error-surfaces
**2026-10-31-sanitised-error-surfaces** (the enum census) — folded `Refusal` into `AgentError` (`resolve_program`'s refusals), the derive census by grep. The error type the seam's program resolution returns, and the census method that a moved enum must keep counting.

@history_item n=50 marker=2026-11-05-linux-only-code-and-ci
**2026-11-05-linux-only-code-and-ci** (child program resolution) — `resolve_program` is a given path as given, a bare name on `PATH`, one `ProgramNotFound`; `src/run/agents.rs`/list/revive resolve `claude` through it. Program resolution is a named member of the adapter contract and a remaining `run.rs` reference.

@history_item n=51 marker=2026-11-20-a-new-cli-version-stamped-automatically
**2026-11-20-a-new-cli-version-stamped-automatically** — `cli_verified` is the start's final verdict after the automatic verify. The bit that selects the full or partial gate and the unconfirmable answer, read through `src/cmd/run.rs`.
