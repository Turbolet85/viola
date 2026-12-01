@task_prose part=session
The hook frame write's bound moved from 500 ms per blocked send to a total bound: every hook frame write ends by 500 ms from its start or the spine deadline from the hook's start, whichever comes first, and past that cap it makes one attempt that never waits.
The async-tier hook's one-way notify, unbounded before, is now under the same total bound and writes the hook-decision detail send-deadline on a cut; any other notify error stays channel-unreachable. The dialog hook's request takes the 500 ms bound with no spine cap.
Measured: Linux re-arms a socket send timeout for each buffer allocation inside one send, so one large waiting write is no total bound; each waiting attempt now hands the socket at most 16 KiB, which bounds the write to a slow steady reader (about 0.51 s where it ran past 3 s).
The channel client's request-with-deadline now writes its channel-response diagnostics line before it hands the reply back, so a hook's channel-response line always precedes its hook-decision line.
The test harness boots per agent adapter kind: viola-harness boot takes --agent (closed set, default claude; generic and agy are a usage error, exit 2, before any build), readiness, status and stamps are chosen per kind, the kind's program names are planted as stand-ins ahead of the inherited PATH, the wrapper is handed --agent before --, and the harness session and supervise records carry an agent member (absent reads claude).
Retired: the client's private one-shot send-timeout error mapping. No product CLI, schema, config key or environment variable changed; viola-e2e gained a workspace dependency on viola-agent.
@task_file n=1 path=crates/viola-channel/src/frame.rs
what: the wrapper channel's ndjson frame writing, now with the bounded frame write the hook uses (a total cut, one non-waiting attempt past it, attempts capped at 16 KiB)
@task_file n=2 path=crates/viola-channel/src/client.rs
what: the channel client the frame-writing callers use (request, request with a deadline, one-way notify), its write cap and its channel-response diagnostics line
@task_file n=3 path=src/cmd/hook.rs
what: viola hook, the hook's delivery per tier (spine, dialog, async) to the wrapper and its fail-open hook-decision line with its detail
@task_file n=4 path=crates/viola-e2e/Cargo.toml
what: the viola-e2e test-only crate's manifest, now depending on viola-agent
@task_file n=5 path=Cargo.lock
what: the workspace lockfile, one new internal dependency edge
@task_file n=6 path=crates/viola-e2e/src/bin/viola-harness.rs
what: the viola-harness test binary's command line (boot, status, cleanup), now with boot --agent
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the test harness boot: the closed agent kind set, stamps per kind, stand-in programs on the session PATH, readiness per kind
@task_file n=8 path=crates/viola-e2e/src/harness/supervise.rs
what: the test harness supervisor that spawns each wrapper over the fake agent named after --
@task_file n=9 path=crates/viola-e2e/src/harness/status.rs
what: the test harness status derivation, now per agent kind
@task_file n=10 path=crates/viola-e2e/src/harness/mod.rs
what: the test harness session record (session.json) and its members
@task_file n=11 path=crates/viola-e2e/src/harness/session.rs
what: the test harness session options test binaries boot through
@task_file n=12 path=crates/viola-e2e/tests/cli.rs
what: the viola-harness command-line integration tests
@task_file n=13 path=crates/viola-e2e/tests/harness_lifecycle.rs
what: the test harness boot, status and cleanup lifecycle tests
@task_file n=14 path=crates/viola-e2e/src/harness/cleanup.rs
what: the test harness cleanup of processes, endpoints and the session home (its unit cases only)
@task_file n=15 path=crates/viola-e2e/tests/harness_tied.rs
what: tests of harness sessions tied to the test process's life
@task_file n=16 path=crates/viola-e2e/src/harness/run/perf.rs
what: the perf run's harness session that times the hook rows against the spine deadline
@task_file n=17 path=tests/security_negatives_socket_dir.rs
what: the security negative tests of the socket-directory check, among them a hook failing open on a refused socket directory
@task_item n=1 part=touches
decision/hook-frame-send-bound: its bound changes from 500 ms per blocked send to a total bound per hook frame write, the earlier of write start plus 500 ms and hook start plus the spine deadline, past the cap one attempt that does not wait, each waiting attempt at most 16 KiB.
@task_item n=2 part=touches
decision/spine-deadline: its exception for the per-send frame bound is withdrawn; the row returns to its wording before the exception, the spine cap now holding on every tier.
@task_item n=3 part=touches
contract/hook-tiers/sync-spine: returns to its wording before the exception; the spine hook's frame write now ends inside the spine deadline from the hook's start.
@task_item n=4 part=touches
contract/hook-tiers/async and contract/hook-contract/async-tier: the async-tier hook's notify is now bounded by the same total write bound and writes hook-decision detail send-deadline on a cut, other notify errors channel-unreachable; before, it was unbounded.
@task_item n=5 part=touches
contract/hook-tiers/ordering-spine and contract/hook-tiers/sync-with-decision: the frame write under them is now bounded in total with the spine cap; check any bound or timing their cells state.
@task_item n=6 part=touches
decision/dialog-hold-bound and contract/hook-dialog/dialog-hooks: the dialog hook's request write takes the total 500 ms bound with no spine cap; check any per-send wording.
@task_item n=7 part=touches
decision/hooks-fail-open, decision/hook-fails-open, decision/spine-hook-loses-event-not-turn, decision/lost-endpoint-loses-event: indirectly, through the hook's delivery: a cut write now fails open with send-deadline on every tier, the async tier included.
@task_item n=8 part=touches
contract/diagnostics-role-files/hook-name: the hook role file's channel-response line is now always written before the hook's hook-decision line; the row names both lines and no order.
@task_item n=9 part=touches
contract/hook-decision-detail/socket-dir-refused: a sibling detail of the same closed hook-decision enum; send-deadline now has the async tier among its writers.
@task_item n=10 part=touches
decision/send-time-bound and decision/channel-blocks-never-polls: any row stating how a channel write is bounded by a socket send timeout; the hook's frame write now uses its own deadline and non-waiting attempts past it, not one armed send timeout.
@task_item n=11 part=touches
contract/wrapper-channel-frames/max-frame and contract/channel/framing: the frame bytes are unchanged, but the hook client now hands one frame to the socket in attempts of at most 16 KiB.
@task_item n=12 part=touches
name/binary/viola-harness: the harness binary gains boot --agent with the closed agent word set, default claude, any other word a usage error with exit 2 and detail arguments.
@task_item n=13 part=touches
decision/fake-agent-after-double-dash: the harness wrapper's argv now carries --agent with the kind's word before --, the child named as the session bin's stand-in for the kind's first program name.
@task_item n=14 part=touches
decision/claude-first-behind-adapter-contract and decision/second-agent-sibling-crate: the harness boot, readiness and status now dispatch per agent adapter kind, claude the only built kind; generic and agy boot arms are owed under their own entries.
@task_item n=15 part=touches
decision/e2e-test-only, decision/agent-contract-crate-direction and the crate-dependency-direction area: viola-e2e now depends on viola-agent (a workspace path dependency); no external crate added.
@task_item n=16 part=touches
contract/child-environment/path, decision/child-program-resolution and decision/hooks-and-mcp-never-search-path: in harness sessions every program name of the agent kind resolves to its stand-in on the session bin ahead of the inherited PATH.
@task_item n=17 part=touches
decision/versioned-tolerant-own-formats and decision/missing-equals-null-on-read: the harness session and supervise records gain an agent member, absent reading claude, a word outside the set failing the record's parse.
@task_item n=18 part=touches
decision/partial-gate-on-unverified-cli and contract/instance-snapshot/cli-verified: an unstamped harness claude session reads ready with cli_verified false; the stamp step is now chosen by the booted kind.
@task_fact n=1 slug=established-decisions
fact: On Linux a Unix stream socket re-arms its send timeout for each buffer allocation inside one send, so neither a send timeout nor one large waiting write bounds a write to a steady reader; a total write bound needs its own deadline and waiting attempts no larger than one allocation (16 KiB).
@task_fact n=2 slug=occupied-resources
fact: A hook's channel-response diagnostics line is written by the client before it hands the reply back, so in the hook role file it always precedes that hook's hook-decision line.
@task_fact n=3 slug=occupied-resources
fact: hook-decision detail send-deadline is written by a spine, dialog or async-tier hook whose frame write is cut at its total bound; any other async-tier notify error reads channel-unreachable.
@task_item n=1 part=untouched
MCP server, MCP tools, MCP stdin and MCP result rows: no MCP behaviour changed.
@task_item n=2 part=untouched
Send, paste, wheel, confirmation and dialog-answer rows of the wrapper: the send path, typing and the wheel did not change.
@task_item n=3 part=untouched
Product CLI verbs, their exit codes, --json documents and run, revive, adopt and verify refusals: no product CLI surface changed.
@task_item n=4 part=untouched
Event log, instance snapshot envelope, ledger stamps envelope and config.json rows: no product schema, config key or environment variable changed.
@task_item n=5 part=untouched
Hyprland seam, window, focus, open and console rows: not reached.
@task_item n=6 part=untouched
CI workflows, toolchain, licence, cargo-deny and lint policy rows: no external dependency added or bumped and no workflow changed.
@task_item n=7 part=untouched
Design philosophy and project intent rows: no principle changed.
