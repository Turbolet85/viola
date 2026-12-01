@task_prose part=chunk
Part 2 of the agent adapter seam: hook event parsing, dialog answers, send gating and confirmation, and the live-session listing are reached through the viola-agent contract instead of naming the Claude adapter crate directly.
The Agent trait grows hook, dialog, readiness, send and listing methods; the Claude adapter implements them and stays the only adapter, its parse, screen-signature and ledger code unchanged in behaviour.
The live-session listing reads a neutral row type in place of the claude agents --json row; the census test's single allow-list names the Claude host half that stays where it is.
No behaviour change for claude sessions: the whole existing suite stays green with no expectation edited; P3 re-measures the remaining session-path references to the Claude adapter crate and re-reads the hook stop-failure cause-order red to decide its fork.
@task_file n=1 path=crates/viola-agent/src/lib.rs mark=edits
what: the viola-agent contract crate, the one adapter seam every agent-specific decision goes through — edits: the Agent trait (hook, dialog, readiness, send and listing methods), the neutral listing row type
@task_file n=2 path=crates/viola-agent-claude/src/adapter.rs mark=edits
what: the Claude adapter behind the contract, the only parser of Claude's hook event names and payloads, its screen signatures and capability ledger — edits: the implementations of the new trait methods
@task_file n=3 path=src/cmd/hook.rs mark=edits
what: the viola hook verb: hook stdin parse, event dispatch, the hook decision on stdout — edits: its parse of Claude hook payloads and the event dispatch
@task_file n=4 path=src/run/dialog.rs mark=edits
what: the wrapper's dialog handling: the dialog hold, dialog mapping and the answer body — edits: the dialog hold, mapping and answer body
@task_file n=5 path=src/run/gate.rs mark=edits
what: the pre-send readiness gate: the readiness predicate and the local-command list — edits: the readiness predicate, the local-command list
@task_file n=6 path=src/run/send.rs mark=edits
what: the wrapper's confirmed send path: send issue, the confirmation window and its post-conditions — edits: the delivery confirmation and its post-conditions
@task_file n=7 path=src/run/send/slot.rs mark=edits
what: the send path's input slot handling within the confirmed send
@task_file n=8 path=src/run/send/classify.rs mark=edits
what: the send path's classification of the screen into the send-refused reasons
@task_file n=9 path=src/run/send/echo.rs mark=edits
what: the send path's transcript echo read that confirms delivery
@task_file n=10 path=src/run/send/test_support.rs mark=edits
what: test support for the send path
@task_file n=11 path=src/run/agents.rs mark=edits
what: the agents probe: the live-session listing read from the agent CLI — edits: the listing row, read through the contract with a neutral row type
@task_file n=12 path=src/cmd/list.rs mark=edits
what: the viola list verb and its liveness output — edits: its read of the live-session listing
@task_file n=13 path=src/cmd/run.rs mark=edits
what: the viola run verb, the wrapper's session path wiring to the adapter
@task_file n=14 path=tests/contract_agent_seam.rs mark=edits
what: the census test of the adapter seam — edits: its allow-list constant of the Claude host half
@task_file n=15 path=tests/hook_events.rs mark=re-reads
what: the hook stop-failure test that every CLI error word names its turn-end cause, read back for the event-order fork
@task_item n=1 part=needs
Restructure invariant: the hook stdin parse and event dispatch, the dialog hold, mapping and answer, the readiness predicate and local-command list, the send confirmation and its post-conditions, and the live-session listing move behind the contract with what each does unchanged for claude sessions, held by the whole existing suite green with no expectation edited.
@task_item n=2 part=needs
The viola-agent contract crate emits no telemetry: the new trait methods and the neutral row type return values and codes, and every log line stays at the call sites in the root binary.
@task_item n=3 part=needs
Wrapped Claude internals are not a contract: Claude's event names, payload shapes, screen signatures and the agents --json row live only in the Claude adapter, never in the contract's neutral types.
@task_item n=4 part=needs
Parse failures of hook stdin and of the agents listing still surface as an unknown value plus a parse-rejected line with its parser and detail words, now reached through the adapter's parse result.
@task_item n=5 part=needs
The neutral listing row type carries no Claude row verbatim and the agents probe output stays untrusted; listing rows are never logged verbatim.
@task_item n=6 part=needs
Moved code logs only through the obs_event macro with explicit corr and instance values; no raw tracing macros, no bare instrument attribute, spans skip all arguments, no err or ret options.
@task_item n=7 part=needs
No telemetry from screen content and no dialog text, sent text or typed keys in any log line or span field, as the dialog and send paths pass through the adapter.
@task_item n=8 part=needs
The hook keeps its fail-open, silent shape: exit 0, no stderr, stdout carries the decision body only, the instance check before logging, hook-invoked and hook-decision lines with their fail-open detail codes.
@task_item n=9 part=needs
The hook stop-failure cause-order fork: either the hook waits for the event append (a hook behaviour change bound by the hook latency budget and the hook perf gates) or the test reads a set; a contract promising ordered hook or event lines makes it the operator's fork.
@task_item n=10 part=needs
The send-refused detail words (input-not-ready, turn-running, paste-cut, no-prompt-submitted, human-typing) and the confirmation window closes stay the same values when the readiness and confirmation come from the adapter.
@task_item n=11 part=needs
The unreadable capability ledger still reads as an unverified CLI on the dialog answer and send paths, with the unverified-cli refusal, now that the ledger rows stay compiled in the adapter.
@task_item n=12 part=needs
The census test's single allow-list names the Claude host half kept outside the seam (verify, version gate and auto-verify, trust record, plugin marketplace, test-only fake agent, tracing target list) on the provisional reading of OF-1.
@task_item n=13 part=needs
The list verb's liveness and stale threshold and its unable and hint stderr pair stay as they are while the listing is read through the neutral row type.
@task_item n=14 part=needs
No live start: no real claude or other agent binary runs in tests; CI verify uses the fake agent only.
@task_standing n=1
convention: every new or moved test that runs a process keeps its home under the one scanned integration-test root, kept until the gates run
home: 9-ci-integration · ci-integration
@task_standing n=2
convention: every diagnostic line a new test makes the code emit is schema-checked against the line schema
home: ci-integration
@task_standing n=3
convention: every new hook payload or listing fixture recorded from Claude is scrub-required and is no telemetry source
home: 1-obs-scope-summary · obs-scope-summary
@task_standing n=4
convention: new obs-bearing code is mutation-tested like product code
home: ci-integration
@task_item n=1 part=not_needed
MCP stdio server tools, frames, MCP stdin limits and MCP refusal results; the MCP side was taken in Part 1.
@task_item n=2 part=not_needed
Link and unlink, wheel pause and release, release-from-driver, and the implicit link record; no part of this chunk reaches them.
@task_item n=3 part=not_needed
State recovery, snapshot replay, torn-line healing and the events log rotation rows.
@task_item n=4 part=not_needed
Future error reporter rows, Sentry, OTel exporters, network egress and telemetry receivers; nothing here adds an exporter or reporter.
@task_item n=5 part=not_needed
Secret scan, artifact upload, retention and pinned CI actions; the chunk adds no CI job or upload.
@task_item n=6 part=not_needed
Derived metric rows, gauges, histograms and quantiles; no metric is added or changed.
@task_item n=7 part=not_needed
The agent-run logs command, harness logs merge and filters, and the snapshot paste-to-AI records.
