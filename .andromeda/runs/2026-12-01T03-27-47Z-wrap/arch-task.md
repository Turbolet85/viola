@task_prose part=session
The session moved the root's session paths behind the agent adapter contract, part 2 of the adapter seam, as a pure move with no behaviour change and no assertion changed.
The agent contract trait grew 14 methods: hook word lookup with its tier, normalisation, dialog classification and its decision body, dialog tool with its kind, transcript path check, the readiness screen model, paste bound, local-command post-condition, confirm window, submitted-form prompt match, echo count, and the live-session listing's arguments and parse.
The contract crate gained hook, screen, send and live modules; Normalised, Readiness, GateStep and PostCondition moved into it from the Claude adapter, which re-exports them; the adapter answers every method by its own literals; no crate or dependency added, AgentError stays the contract's one error enum.
The local-command echo count now reads the capped transcript stretch whole, up to MAX_FRAME, instead of a 64 KiB sliding window: same bytes, same count, no byte kept, only peak memory differs.
The hook capture arm moved into its own module and runs before the contract's word lookup; the census of files that may name the Claude adapter shrank from 21 to 11 entries, the root's Claude host half, which still names the adapter while OF-1 is open.
No IPC method, event kind, log event, socket, port, env var, schema or config changed; no capability flipped.
@task_file n=1 path=crates/viola-agent/src/lib.rs
what: the agent adapter contract crate's root: the one agent trait every adapter answers, its error enum and the re-exported contract types
@task_file n=2 path=crates/viola-agent/src/hook.rs
what: the contract's hook vocabulary: a hook word with its tier (spine, activity, session end, tool gate, permission ask), the normalised event, the dialog and the dialog tool with its kind
@task_file n=3 path=crates/viola-agent/src/screen.rs
what: the contract's readiness screen model: the screen-model trait, the readiness verdict and the gate step
@task_file n=4 path=crates/viola-agent/src/send.rs
what: the contract's send post-condition for a listed local command
@task_file n=5 path=crates/viola-agent/src/live.rs
what: the contract's live-session listing: the list, a session row with pid, session id and status (idle, busy, unknown), and its failure with closed words oversize and malformed
@task_file n=6 path=crates/viola-agent-claude/src/adapter.rs
what: the Claude adapter's answer to the agent contract: its hook tiers, live-status mapping and every contract method by Claude literals
@task_file n=7 path=crates/viola-agent-claude/src/dialog.rs
what: the Claude adapter's dialog classification and dialog tools, now mapped into the contract's dialog types
@task_file n=8 path=crates/viola-agent-claude/src/hook.rs
what: the Claude adapter's hook payload normalisation into normalised events
@task_file n=9 path=crates/viola-agent-claude/src/ledger.rs
what: the Claude adapter's capability ledger lists: local commands with their delivery post-conditions and harness prompt prefixes
@task_file n=10 path=crates/viola-agent-claude/src/lib.rs
what: the Claude adapter crate's root, re-exporting the contract types moved out of it
@task_file n=11 path=crates/viola-agent-claude/src/screen.rs
what: the Claude adapter's vt100 readiness screen with its compiled screen signatures, and the bound screen implementing the contract's screen model
@task_file n=12 path=src/cmd/hook.rs
what: the viola hook command: hook payload intake, tiered delivery to the wrapper channel and the hook exit and body
@task_file n=13 path=src/cmd/hook/capture.rs
what: the viola hook --capture probe arm: payload files, names-only mode, env-names file, answers, exit 0
@task_file n=14 path=src/cmd/list.rs
what: the viola list command: the board read joining wrapped instances with the agents listing
@task_file n=15 path=src/cmd/run.rs
what: the viola run command: the wrapper start order and the boot path
@task_file n=16 path=src/run/agents.rs
what: the wrapper-side agents listing read under a bounded reader, its read failure and its callers
@task_file n=17 path=src/run/dialog.rs
what: the wrapper's dialog hold and pending dialog, the dialog answer and its tool-kind check
@task_file n=18 path=src/run/gate.rs
what: the pre-send readiness gate over the screen model, its compiled timings and the partial gate on an unverified CLI
@task_file n=19 path=src/run/send.rs
what: the wrapper's send path: atomic bracketed paste under the flight lock and the paste bound
@task_file n=20 path=src/run/send/classify.rs
what: the send classifier: prompt versus local command by the ledger, unconfirmable for a listed command without post-condition
@task_file n=21 path=src/run/send/echo.rs
what: the local-command echo confirmation: the transcript read bounded by MAX_FRAME, counting echo tags with no byte kept
@task_file n=22 path=src/run/send/slot.rs
what: the send confirmation slot and its confirm window
@task_file n=23 path=src/run/send/test_support.rs
what: the send path's test support
@task_file n=24 path=tests/contract_agent_seam.rs
what: the agent seam census: the list of files allowed to name the Claude adapter and the contract crate's dependency checks
@task_file n=25 path=tests/contract_bounded_readers.rs
what: the bounded-readers census: each boundary read and its cap
@task_item n=1 part=touches
The Claude-first-behind-one-adapter-contract decision is stale: the contract now carries hook parsing and tiers, dialog classification and its answer body, the readiness screen model, the send's post-conditions, windows and delivery match, and the live listing; the root's Claude host half still names the adapter, OF-1 unanswered.
@task_item n=2 part=touches
The occupied crate name viola-agent: its surface now holds the hook, screen, send and live modules, re-exported at the crate root; still provisional on OF-3.
@task_item n=3 part=touches
The viola-agent-claude crate name and the Claude-shapes-isolated rules: the adapter now re-exports the contract types moved out of it and answers the contract by literals; it still does no file I/O and stays the one crate holding Claude payload shapes.
@task_item n=4 part=touches
The contract crate direction (viola-agent on viola-core alone, sync, tokio-free): the new modules add no dependency; a row stating its manifest or dependency set is reached and must still hold.
@task_item n=5 part=touches
The local command echo confirmation decision and the bounded-readers rule over the transcript read: the read now takes the whole capped stretch up to MAX_FRAME instead of a sliding 64 KiB window; the cap, the count-only result and no byte kept hold.
@task_item n=6 part=touches
The hook tiers contracts and the hook-to-kind map: the tier of each hook word now comes from the contract's hook tier (spine, activity, session end, tool gate, permission ask); words, tiers and kinds unchanged.
@task_item n=7 part=touches
The hook capture arm contracts and the probe-capture-arms-inert decision: the arm moved into its own module and runs ahead of the contract's word lookup; an unknown word still files nothing and exits 0.
@task_item n=8 part=touches
The readiness gate rules (vt100 gate only, compiled screen signatures, poisoned screen model, partial gate on an unverified CLI, screen rows read only by verify): the gate is now built through the contract's screen model with signatures bound when the CLI is verified, in place of a signature reference.
@task_item n=9 part=touches
The send rules on paste bound, compiled confirm windows and the compact window, local commands by the ledger with post-conditions, and the submitted-form prompt match: each value is now reached through a contract method; a listed command without post-condition still reads unconfirmable.
@task_item n=10 part=touches
The agents listing rules (listing never errors, listing status, board agents read failure, list item status, MCP list reads agents, liveness enriched by claude agents): the root now reads the listing as the contract's live list with failures oversize and malformed; rows, pid, session id and status unchanged.
@task_item n=11 part=touches
The dialog rules (dialog hooks, ExitPlanMode through PreToolUse, permission answers, hook.dialog data, the -32602 tool-kind check): dialog classification, the dialog tool with its kind and the decision body now come through the contract; the kind check is kept.
@task_item n=12 part=touches
The one-error-enum-per-crate and thiserror conventions: the contract keeps AgentError as its one enum; the live failure is a plain closed enum with closed detail words, no thiserror.
@task_item n=13 part=touches
The bounded-readers census guard: two of its rows now name the capture arm's module; row count unchanged.
@task_item n=14 part=touches
The root-bin-consumes-normalised-events rule: the hook command now consumes hooks and normalised events through the contract rather than the adapter's own paths.
@task_item n=15 part=touches
The hook-output-one-crate and hook exit rules: the decision body is now asked of the contract; deliver still notifies hook.event; exits and bodies unchanged.
@task_fact n=1 slug=established-decisions
fact: The root's session paths (hook intake, dialog, readiness gate, send classify, echo and confirm window, live listing) reach the Claude adapter only through the agent contract; only the root's Claude host half (agent selection, verify, version gate, auto-verify, trust record, marketplace, fake agent, tracing targets, hook capture arm) names the adapter.
@task_fact n=2 slug=conventions
fact: The agent contract's live-listing failure is a plain closed enum outside its one error enum, its detail the closed words oversize and malformed.
@task_item n=1 part=untouched
No IPC or channel method, frame, event kind, event data, log event or protocol version changed.
@task_item n=2 part=untouched
No socket, endpoint, port, env var, config key, state file or snapshot shape changed.
@task_item n=3 part=untouched
No dependency added or bumped and no crate added or removed; dependency bans, licence and toolchain rows are not reached.
@task_item n=4 part=untouched
CI, the pre-push gate, coverage floors, fuzzing, mutation and release rows are not reached.
@task_item n=5 part=untouched
The wheel, link, pause, release, switch, revive and up decisions are not reached.
@task_item n=6 part=untouched
MCP tools, CLI verbs, exit codes, refusal details and JSON documents are not reached.
@task_item n=7 part=untouched
Hyprland, window, console and deployment rows are not reached.
@task_item n=8 part=untouched
The second-agent sibling-crate decision is left as written: its fork OF-3 is open and no capability flipped.
