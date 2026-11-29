@task_prose part=session
The wrapper now appends one new log-only event line, kind child-exited (source wrapper, data empty), to the instance's events log when its child exits by itself with code 0 on its own handle; a non-zero exit, a signal, the wrapper's kill, a worker panic and a terminated wrapper append none, and it opens no span and writes no process-log line.
The normalised event kind set grows from 18 to 19; the wait wake set stays 6 (child-exited wakes no waiter); the hook's kind set stays the five hook kinds, so a hook.event frame of kind child-exited is refused and not appended.
The board's one gone reader now decides that an instance ended on purpose only from a child-exited line after the newest session-start; a session-end line (hook-written) decides no gone reading any more, and an unnamed viola up reopens every instance live at a shutdown that has no such line, parents first; the named up is unchanged.
A replay reader of the events log's end after its last start was retired with its row in the bounded-readers census; the board's log pass stays the one gone reader through the bounded events reader.
The fake agent gained a test-only argv option, session-end-on-term (SIGTERM fires its recorded SessionEnd hook, bounded by a 12 s wait), and the R4 rehearsal script now ends its fleet as a shutdown does, TERMing the wrapper and then the stand-in agent it recorded, with a new red precondition word no-session-end.
Measured after implement: a SIGKILLed multi-threaded wrapper whose leader reads gone can still accept on its listener, so a SessionEnd hook then records server-verify-failed in place of channel-unreachable and still appends its session-end directly; no product line changed after implement.
@task_file n=1 path=crates/viola-core/src/lib.rs
what: edited — the core crate's shared types and validators: the closed normalised event kind list, its wire words and data keys, and the wait wake set
@task_file n=2 path=crates/viola-state/src/board.rs
what: edited — the board: the events log pass that reads each gone instance and the gone-instance record viola up and the console read
@task_file n=3 path=crates/viola-state/src/replay.rs
what: edited — the replayed snapshot and events log readers; a reader of the log's end after its last start removed
@task_file n=4 path=crates/viola-state/tests/state_events.rs
what: edited — the state crate's events log tests, the table of every event kind
@task_file n=5 path=src/cmd/run.rs
what: edited — the wrapper behind viola run, revive and adopt starts: its child pump, the end of its child and its own appends to the events log
@task_file n=6 path=src/cmd/run/test_cases.rs
what: edited — the wrapper's unit cases, including the hook.event kind refusal and the clean-exit check
@task_file n=7 path=src/cmd/up.rs
what: edited — viola up: its selection rule of which gone instances an unnamed or named up reopens
@task_file n=8 path=src/bin/viola-fake-agent.rs
what: edited — the fake agent, the test-only stand-in for the claude CLI under the fake-agent feature, and its test seams
@task_file n=9 path=src/bin/viola-fake-agent/test_cases_opts.rs
what: edited — the fake agent's argv option parsing cases
@task_file n=10 path=scripts/r4-up.sh
what: edited — the R4 up rehearsal script over a scratch home: the processes it starts and ends, and its green and red lines
@task_file n=11 path=tests/cli_up.rs
what: edited — viola up's integration cases
@task_file n=12 path=tests/run_cli.rs
what: edited — the wrapper's integration cases, including its child-exit records and the fake agent's session end on SIGTERM; edited again after implement in two CI fixes to that one case
@task_file n=13 path=tests/contract_bounded_readers.rs
what: edited — the bounded-readers census, every product reader bounded or named; one row retired
@task_file n=14 path=src/human/fleet.rs
what: edited — the human-mode fleet output that reads the board's gone instances
@task_file n=15 path=src/console/mod.rs
what: edited — the console, viola console's screen over the board
@task_file n=16 path=tests/hook_events.rs
what: edited — the hook events integration cases, the events log lines a stopped wrapper leaves
@task_item n=1 part=touches
The wrapper-channel hook.event method and the hook.event frame re-validation: the hook kind set stays closed at the five hook kinds and now explicitly refuses a child-exited kind, so only the wrapper can write that line.
@task_item n=2 part=touches
The rule that the wrapper re-validates every input and checks authoritatively: it now holds over a new wrapper-written event kind a hook frame cannot carry.
@task_item n=3 part=touches
The closed types for protocol fields and the channel closed types: the normalised event kind enum grew by one wire word, child-exited, with no data keys.
@task_item n=4 part=touches
The bounded-readers census (every product reader bounded or named): one reader and its census row retired; the board's log pass stays the one gone reader through the bounded events reader.
@task_item n=5 part=touches
The event log reader's bounded lines and the readers tolerating torn lines: the board's log pass reads a new kind and reads no exit on a pass that fails part way.
@task_item n=6 part=touches
The accepted event log growth risk: a child's own clean exit adds one more line to the instance's events log.
@task_item n=7 part=touches
The data classes and the data-protection minimal tier: the new event line carries an empty data object, no content, no path, no id beyond the line's own fields.
@task_item n=8 part=touches
The test seams of the fake agent (the hook panic and pump delay seams) and the rule that test seams live only under the fake-agent feature and are compiled out of release: a new argv-only seam, session-end-on-term, joins them.
@task_item n=9 part=touches
The rule that a new seam or environment read needs a log entry: the fake agent's new session-end-on-term option is a new test seam.
@task_item n=10 part=touches
The hook fails open and hooks fail open decisions: on a not-sent SessionEnd the product hook appends session-end directly; the measured shape where a killed wrapper's listener still accepts makes that path run through server-verify-failed.
@task_item n=11 part=touches
The hook-decision detail items server-verify-failed and channel-unreachable, and the server-verification refusal of viola hook: a SessionEnd hook against a SIGKILLed wrapper whose threads still hold the listener records server-verify-failed.
@task_item n=12 part=touches
The client verifies the server before any frame, and only a Matches verdict lets a frame out: measured to hold against a wrapper whose leader reads gone while its listener still accepts.
@task_item n=13 part=touches
The scripts that act only on their own processes (the R5 adopt script ends only its own processes, the R7 placing script closes only its own terminal): the R4 rehearsal script now TERMs the stand-in agent it recorded, read from the snapshot's child pid only while that process is the stand-in.
@task_item n=14 part=touches
Adopt acts on no process it did not start, and switch ends only the wrapper's own child: the wrapper's end-of-child path, shared by run, revive and adopt starts, now writes the child-exited line.
@task_item n=15 part=touches
viola up checks before its log and before a spawn: its selection rule changed (an unnamed up takes a gone instance with a beat before this boot and no child-exited line), its checks unchanged.
@task_item n=16 part=touches
The self-reported fields that authenticate nothing: a hook-written session-end no longer decides whether an instance ended on purpose; only the wrapper's own child-exited line does.
@task_item n=17 part=touches
The live-rig credentials rows and no credential literals: the rehearsal script's gate reads zero credential-file and OAuth key names after the change.
@task_fact n=1 slug=input-validation
fact: The hook's event kind set is closed at the five hook kinds; a hook.event frame of kind child-exited is refused and not appended, so child-exited is written only by the wrapper.
@task_fact n=2 slug=authentication-authorization
fact: Whether a gone instance ended on purpose is read only from the wrapper's own child-exited line after the newest session-start; a hook-written session-end decides no gone reading, so a lost or forged session-end cannot keep an instance out of an unnamed viola up.
@task_fact n=3 slug=data-protection
fact: The child-exited event line carries an empty data object and is untraced: it opens no span and writes no process-log line.
@task_fact n=4 slug=input-validation
fact: The fake agent's session-end-on-term is a test-only argv seam: SIGTERM fires its recorded SessionEnd hook, closes its hooks and exits 0, an ended input bounded by a 12 s wait.
@task_fact n=5 slug=error-handling
fact: A SIGKILLed multi-threaded wrapper whose leader reads gone can still accept on its listener; a SessionEnd hook then records server-verify-failed and still appends its session-end directly, so the hook stays fail-open.
@task_fact n=6 slug=authentication-authorization
fact: The R4 rehearsal script ends only processes it started: the wrapper first, then the stand-in agent it recorded, taken from the snapshot's child pid only while that process's executable is the stand-in.
@task_item n=1 part=untouched
Dependency security: no crate, action or tool pin was added or bumped; the fake agent's signal calls use the existing libc dependency.
@task_item n=2 part=untouched
Secret management and the child environment: no credential, environment variable or strip list moved.
@task_item n=3 part=untouched
API security and the MCP tools, inputs and error documents: no MCP tool, rmcp feature or structuredContent code changed.
@task_item n=4 part=untouched
Socket, peer and strict-modes controls: the socket directory check, peer euid checks, chmod after bind and every strict-modes refusal stand unchanged.
@task_item n=5 part=untouched
viola verify, the verify stamps and fixture hygiene, the pinned binary and plugin files: none reached.
@task_item n=6 part=untouched
The CI workflows, the pre-push gate, the release build and the canary scan: unchanged; the gate sets and their thresholds hold no moved value.
@task_item n=7 part=untouched
viola revive's --json codes, the CLI exit codes, config.json keys and the channel error codes: no code, key or exit moved.
