@task_prose part=session
The session added a new normalised event kind, child-exited (data empty, source wrapper), that the wrapper appends once after its process-exit only when the child exited by itself with code 0 on its own process handle.
The one gone reader of the board now decides on child-exited alone: an instance reads exited only for a child-exited after the newest session-start; a session-end decides no gone reading any more.
An unnamed viola up now takes a gone instance whose beat is before this boot and that did not exit by itself, so after a graceful shutdown it reopens every instance live at the shutdown, parents first; the named arm stands.
The replay reader of the events log's end after its last start was retired with its bounded-readers census row; the kind set moved 18 to 19, the wait wake set stays 6, the hook kinds stay five.
The fake agent gained an argv-only option --session-end-on-term (on SIGTERM it fires its recorded SessionEnd, bounded at 12 s), and the R4 up rehearsal now ends its fleet as a shutdown does, with a new precondition word no-session-end.
Measured: unit, integration and e2e suites green, R4a and R4b rehearsals green, final CI green; the old rule over the new ending was not re-measured (refused), the earlier measured red stands.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: edited — viola-core's normalised event kinds list (the kind table, its wire words and data keys) and the wait wake set
@task_file n=2 path=crates/viola-state/src/board.rs
what: edited — the board read model and its one gone reader, the log pass over the events log that reads a gone instance
@task_file n=3 path=crates/viola-state/src/replay.rs
what: edited — the snapshot replay over the events log; a bounded reader of the events log's end after its last start deleted from it
@task_file n=4 path=crates/viola-state/tests/state_events.rs
what: edited — viola-state's events log tests over every event kind
@task_file n=5 path=src/cmd/run.rs
what: edited — the run wrapper's child pump and its end, where the wrapper appends events at the child's exit, for run, revive and adopt starts
@task_file n=6 path=src/cmd/run/test_cases.rs
what: edited — the run wrapper's unit cases, including the channel hook.event kind check
@task_file n=7 path=src/cmd/up.rs
what: edited — the up verb and its selection rule over gone instances, named and unnamed
@task_file n=8 path=src/bin/viola-fake-agent.rs
what: edited — the fake agent test binary that stands in for claude, its argv options and its SessionEnd hook firing
@task_file n=9 path=src/bin/viola-fake-agent/test_cases_opts.rs
what: edited — the fake agent's argv option parse cases
@task_file n=10 path=scripts/r4-up.sh
what: edited — the R4 up rehearsal script, its fleet ending order and its precondition words
@task_file n=11 path=tests/cli_up.rs
what: edited — the up verb's integration cases over gone instances
@task_file n=12 path=tests/run_cli.rs
what: edited — the run verb's integration cases, the child's exit records and the fake agent's SessionEnd on SIGTERM after its wrapper is killed
@task_file n=13 path=tests/contract_bounded_readers.rs
what: edited — the bounded readers census guard, one Boundary row per bounded reader
@task_file n=14 path=src/human/fleet.rs
what: edited — the human fleet text, a reader of the board's gone instances
@task_file n=15 path=src/console/mod.rs
what: edited — the terminal fleet console, a reader of the board's gone instances
@task_file n=16 path=tests/hook_events.rs
what: edited — the hook events integration cases reading the events log after a stopped wrapper
@task_item n=1 part=touches
decision/up-selection-rule: the unnamed arm changed; it takes a gone instance with a beat before this boot that did not exit by itself (no child-exited after its newest session-start), not one without a session-end; the named arm stands.
@task_item n=2 part=touches
contract/cli-verbs/up: its unnamed half reads the selection rule; kept as it reads, but a picker should check it names no session-end as the gone test.
@task_item n=3 part=touches
decision/one-gone-reader: the one gone reader now decides exited on a child-exited after the newest session-start, cleared by a session-start; session-end decides no gone reading; the replay's second end reader is retired so the log pass stays the one gone reader.
@task_item n=4 part=touches
decision/board-read-model-shape: the board's gone instance reading renamed from ended to exited, its meaning moved to the wrapper-recorded clean exit.
@task_item n=5 part=touches
contract/normalised-event-kinds: the kind set grows by child-exited, 18 to 19; any row holding the count or the full list is stale.
@task_item n=6 part=touches
contract/normalised-event-kinds/session-end, contract/event-data/session-end, contract/hook-tiers/session-end and contract/hook-to-kind-map/sessionend: a session-end no longer decides whether up reopens an instance; a row saying it does is stale.
@task_item n=7 part=touches
contract/event-data: a new kind with data empty; no row for child-exited yet.
@task_item n=8 part=touches
contract/wrapper-event-appends: the wrapper appends a new line, child-exited, after process-exit; no row for it yet.
@task_item n=9 part=touches
decision/wrapper-events-log-only: child-exited is one more wrapper-appended event that is log-only, in no wait wake set.
@task_item n=10 part=touches
contract/channel-wait/wake-kinds, contract/channel-methods/wait-wake-kinds and contract/channel-wait/driver-relevant-events: the wake set stays 6; child-exited does not wake a wait.
@task_item n=11 part=touches
contract/hook-event/kind and contract/channel-methods/hook-event: a hook.event of kind child-exited is refused, not appended; the hook kinds stay five.
@task_item n=12 part=touches
decision/event-kinds-agent-neutral: the new kind was added in viola-core, agent-neutral.
@task_item n=13 part=touches
decision/child-exit-on-process-handle and contract/child-exit-record/exit-source: the child-exited line is written only for an exit with code 0 whose exit source is the process handle wait; nonzero, signal, the wrapper's kill, a worker panic and a terminated wrapper write none.
@task_item n=14 part=touches
contract/event-line/source: the new line carries source wrapper.
@task_item n=15 part=touches
decision/bounded-readers: the bounded reader of the events log's end after its last start is retired and its census row removed (one Boundary row fewer).
@task_item n=16 part=touches
decision/lost-endpoint-loses-event and decision/spine-hook-loses-event-not-turn: a lost session-end (lock held, or a wrapper that took the frame then died) no longer changes an up reading, since the gone reader reads no session-end.
@task_item n=17 part=touches
contract/hook-diagnostics/server-verify-failed and decision/hooks-fail-open: measured that a SIGKILLed multi-threaded wrapper's leader reads gone while its threads still hold the listener, so the SessionEnd hook writes server-verify-failed in place of channel-unreachable and still appends the session-end directly.
@task_item n=18 part=touches
decision/codes-only-process-logs and decision/tracing-process-logs: the child-exited write opens no span and writes no process-log line.
@task_item n=19 part=touches
decision/revive-in-place and contract/cli-verbs/adopt: the child-exited write covers every start through the pump's end, revive's and adopt's starts included.
@task_item n=20 part=touches
decision/fake-agent-test-seams and decision/test-seams-not-configuration: the fake agent gains an argv-only option --session-end-on-term (SIGTERM blocked, SessionEnd fired on SIGTERM, an ended input bounded at 12 s), no new environment seam.
@task_item n=21 part=touches
decision/up-parents-first: the R4b rehearsal under the new rule reads green with order parents-first, live 3, resumed 3 of 3, its fleet ended as a shutdown does.
@task_item n=22 part=touches
decision/up-writes-no-state: up's selection changed; it still writes no state of its own.
@task_fact n=1 slug=conventions
fact: child-exited is a normalised event kind, wire word child-exited, data keys none, written only by the wrapper; the kind set holds 19 and child-exited is not in the wait wake set of 6.
@task_fact n=2 slug=standard-contracts
fact: event data for child-exited is the empty object.
@task_fact n=3 slug=standard-contracts
fact: the wrapper appends exactly one child-exited (source wrapper, data empty) after the child's process-exit, only when the child exited with code 0 on its own process handle; a nonzero exit, a signal, the wrapper's kill, a worker panic or a terminated wrapper append none; it covers run, revive and adopt starts.
@task_fact n=4 slug=standard-contracts
fact: a channel hook.event of kind child-exited is refused and not appended; the hook-appendable kinds stay the five hook kinds.
@task_fact n=5 slug=project-directory-structure
fact: the one gone reader reads an instance exited only for a child-exited after its newest session-start; a session-start clears it, a pass that fails part way reads false, and no session-end decides a gone reading.
@task_item n=1 part=untouched
The wheel, its claims, release and human take rows: no wheel behaviour moved.
@task_item n=2 part=untouched
Send, paste, confirmation window and send refusal rows: no send path changed.
@task_item n=3 part=untouched
Dialog hold, answer and dialog hook rows: no dialog handling changed.
@task_item n=4 part=untouched
MCP server, MCP tools and MCP result rows: no MCP surface moved.
@task_item n=5 part=untouched
viola verify, the capability ledger, stamps and readiness gate rows: no verify or ledger change; no capability claimed.
@task_item n=6 part=untouched
Channel frame envelope, protocol versioning and fault code rows: no v moved, no frame shape changed.
@task_item n=7 part=untouched
CLI exit codes and refusal code rows, including up's exit codes: none added or moved.
@task_item n=8 part=untouched
Pinned copy, plugin install and plugin content rows: untouched.
@task_item n=9 part=untouched
Build system, dependency policy, CI workflow and toolchain rows: no dependency added or bumped, no workflow changed.
@task_item n=10 part=untouched
Snapshot envelope, instance snapshot fields and config.json rows: no schema, field or config key moved.
@task_item n=11 part=untouched
Hyprland window placement and compositor seam rows: unchanged.
