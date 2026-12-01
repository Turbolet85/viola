@task_prose part=session
The hook's frame write to its wrapper is now bounded in total, not per blocked send: every write by the channel client's bounded request and its notify ends by the earlier of 500 ms from the write's start and the spine deadline counted from the hook's start; past that cap the client makes one attempt that does not wait.
The async-tier hook (notify) was unbounded before; it is now under the same total bound and writes the hook-decision detail send-deadline on a cut, every other notify error staying channel-unreachable. The spine-deadline exception is withdrawn.
Measured: Linux re-arms the socket send timeout for each buffer allocation inside one send, so a send timeout bounds no large write against a slow steady reader; each waiting attempt now hands the socket at most 16 KiB, and a steady-reader write ends within about 0.52 s instead of past 3 s.
The channel client's reply thread now writes its channel-response log line before it hands the reply back, so a hook's own hook-decision line never precedes it (folded in after a pre-push red).
The test harness boots per adapter kind: viola-harness boot takes --agent (closed set, only claude accepted, any other word a usage error before any build), the harness records carry the agent word, readiness, status and the stamp step dispatch on the kind, and each kind's program names resolve to fake stand-in programs placed first on the test PATH.
Retired: the client's private one-shot send-timeout error mapping. No product schema, config key, env var, MCP tool or external crate changed; CI green 7 of 7.
@task_file n=1 path=crates/viola-channel/src/frame.rs
what: the channel frame writer: the newline-delimited JSON frame written to the wrapper socket, now with a total-bounded write that cuts at a deadline and caps each waiting attempt at 16 KiB, mapping a timed-out or would-block write to the send-deadline error
@task_file n=2 path=crates/viola-channel/src/client.rs
what: the IPC channel client: the client seam that writes frames to the wrapper and reads its reply, its send bound (SEND_DEADLINE 500 ms) now a total bound with a caller cap, and its channel-response log line written before the reply returns
@task_file n=3 path=src/cmd/hook.rs
what: viola hook, the Claude Code hook command: the sync spine, dialog and async hook tiers, their fail-open delivery to the wrapper and the hook-decision detail each writes (send-deadline, channel-unreachable)
@task_file n=4 path=crates/viola-e2e/Cargo.toml
what: the test harness crate's manifest: gains a workspace path dependency on the Claude adapter crate, no external crate
@task_file n=5 path=Cargo.lock
what: the workspace lockfile under the cargo-deny gate: one dependency edge line for the harness crate's new path dependency
@task_file n=6 path=crates/viola-e2e/src/bin/viola-harness.rs
what: the viola-harness test tool's command line: boot gains the --agent flag, checked against the closed agent set before any build
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the harness boot of a test session: the per-kind stand-in programs planted in the session bin first on the test PATH, readiness and the stamp step per adapter kind, the agent word's closed parse in the supervise record
@task_file n=8 path=crates/viola-e2e/src/harness/supervise.rs
what: the harness supervisor that spawns each test wrapper: passes --agent before the dashes and names the child as the kind's stand-in program
@task_file n=9 path=crates/viola-e2e/src/harness/status.rs
what: the harness status derivation of a test session, now dispatched per adapter kind
@task_file n=10 path=crates/viola-e2e/src/harness/mod.rs
what: the harness session record (session.json), which gains the agent member
@task_file n=11 path=crates/viola-e2e/src/harness/session.rs
what: the harness session options for tests, which gain the agent kind with claude as default
@task_file n=12 path=crates/viola-e2e/src/harness/cleanup.rs
what: the harness cleanup of a test session's processes, endpoints and test home; only its unit cases' session records take the agent member
@task_file n=13 path=crates/viola-e2e/src/harness/run/perf.rs
what: the harness perf session that measures the hook rows against the spine deadline; its boot options take the agent kind
@task_file n=14 path=crates/viola-e2e/tests/cli.rs
what: the harness command-line tests: a boot with an agent word outside the set is a usage error with no session directory
@task_file n=15 path=crates/viola-e2e/tests/harness_lifecycle.rs
what: the harness lifecycle tests: a booted session passes the agent word to each wrapper
@task_file n=16 path=crates/viola-e2e/tests/harness_tied.rs
what: the harness tied-session tests; their session options take the agent kind
@task_file n=17 path=tests/security_negatives_socket_dir.rs
what: the security negative tests of the socket-directory refusal: a hook fails open on a bad socket directory; the case now waits on the boot hook's hook-decision line before it counts the hook's lines
@task_item n=1 part=touches
contract/hook-decision-detail/send-deadline changes text: the cut is at the total bound (500 ms from the write's start or the spine deadline from the hook's start, whichever first), not at each blocked send that moves no byte, and the async-tier hook is now among its writers.
@task_item n=2 part=touches
contract/hook-decision-detail/channel-unreachable: an async-tier notify cut at the send bound now writes send-deadline instead; every other notify error stays channel-unreachable. Check its writer list.
@task_item n=3 part=touches
The send bound's value, 500 ms (SEND_DEADLINE), now bounds a whole frame write in total, and a caller cap at the spine deadline can make it shorter. Any row whose cell holds the 500 ms send bound, or says it applies per blocked send, is stale.
@task_item n=4 part=touches
decision/hook-fails-open, decision/hooks-fail-open and decision/refusals-never-block-human: indirect, through the hook's delivery. A slow but steady wrapper reader can no longer hold a hook past its bound, and the async tier is now bounded too. The rule holds and is strengthened.
@task_item n=5 part=touches
decision/hook-silent-exit-zero and decision/hook-silent-and-exit-zero: indirect. The async tier gains a send-deadline outcome, still written only to the hook-decision line, with no stderr and exit 0.
@task_item n=6 part=touches
decision/hook-event-request-behind-ipc-controls: the hook.event notify the async tier sends now goes through the bounded frame write. Its IPC controls are unchanged.
@task_item n=7 part=touches
decision/checks-at-seams-not-channel-client, decision/client-checks-before-frame and decision/verify-server-before-frame: the channel client changed (bounded write, write cap, response-line order), but no check moved into or out of it. The connect-time socket-directory, peer euid and server-verify order before any frame is unchanged.
@task_item n=8 part=touches
contract/channel-response-log/detail and the channel-response line rows: the client's reply thread now writes its channel-response line before the reply goes back to its caller. The line's fields and details are unchanged; no row states the order of a hook's channel-response and hook-decision lines.
@task_item n=9 part=touches
decision/max-frame-cap, decision/request-size-limits and decision/reads-capped-at-max-frame: indirect, through the frame writer. A new 16 KiB cap applies to each waiting write attempt only; it is no frame-size cap, and MAX_FRAME and the read caps are unchanged.
@task_item n=10 part=touches
decision/sync-crates-tokio-free and decision/no-tokio-in-sync-crates: the sync channel crate's frame writer and client changed, using std socket timeouts and non-blocking writes only. No tokio was added.
@task_item n=11 part=touches
decision/test-seams-fake-agent-only, decision/test-seams-compiled-out and decision/release-build-no-test-binaries: the harness now plants fake stand-in programs for each kind's program names on the test PATH, and the harness tool is test-only. Check that nothing test-only reaches the release build.
@task_item n=12 part=touches
decision/child-path-trust and decision/run-pins-own-folder-first-on-path: indirect. In the harness only, the session bin with its stand-ins is placed before the inherited PATH dirs. Product PATH handling is unchanged.
@task_item n=13 part=touches
decision/stamps-written-only-by-verify and decision/unverified-cli-gate: the harness stamp step is now per adapter kind (claude stamps), and an unstamped test session reads ready with cli_verified false. Check that no product writer of stamps was added.
@task_item n=14 part=touches
decision/agent-kind-authenticates-nothing: the agent kind is now also recorded in the harness supervise and session records, parsed against the closed set, with a word outside the set refused. It is a harness record, not an identity.
@task_item n=15 part=touches
decision/cargo-deny-gate, decision/ci-cargo-deny-gate and decision/crates-io-only: the lockfile gains one workspace path-dependency edge (test harness crate to the Claude adapter crate). No external crate was added or bumped, and cargo deny is green.
@task_item n=16 part=touches
contract/socket-dir-refusal/hook and decision/refusals-never-block-human: the socket-directory security negative for a hook now waits on the boot hook's hook-decision line before it counts the hook's lines. The refusal itself is unchanged.
@task_item n=17 part=touches
decision/hermetic-child-environment and the pre-push rows: the pre-push gate read red once over the response-line order, then green after the fold. Its environment and refusals are unchanged.
@task_fact n=1 slug=error-handling
fact: A hook frame write is held to its total bound by two parts: its own deadline, and waiting write attempts of at most 16 KiB each. A socket send timeout alone bounds no large write to a slow steady reader, because Linux re-arms it for each buffer allocation inside one send.
@task_item n=1 part=untouched
The MCP server, its tools, stdin line cap and isError structuredContent contracts: no MCP surface changed.
@task_item n=2 part=untouched
The wrapper server side: the server-side peer euid check, socket bind, chmod and exclusive bind, and the frame-verb check order on the server are unchanged.
@task_item n=3 part=untouched
CLI frame verbs, their exit codes, --json documents and strict-modes refusal contracts, and revive, list, console and up: no CLI product verb changed.
@task_item n=4 part=untouched
Secret management and credentials: the CLAUDE environment strip, canary scans, stored-secret absences and the live rig's credential rows are untouched.
@task_item n=5 part=untouched
Data protection of the home: pinned binary and plugin placement and re-hash, the trust record, event-log rotation and owner-only modes are unchanged.
@task_item n=6 part=untouched
Verify and its probes, fixtures, refusal codes and dialog rules: no verify code changed.
@task_item n=7 part=untouched
The CI workflows, action pins, toolchain and MSRV pins, the fuzz workspace and the rmcp feature set: none changed.
@task_item n=8 part=untouched
The absences (network, hosting, accounts, database, secrets, release stage): no capability was added or removed.
