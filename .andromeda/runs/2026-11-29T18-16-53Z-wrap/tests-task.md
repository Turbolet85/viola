@task_prose part=session
Every start of a session (plain viola run, a hand viola revive without --origin, viola adopt) now makes ONE read-only compositor clients read and records the window of its nearest ancestor (at most 8 pids, held in memory only) as placement unplaced, origin cli or agent, writing one window event line after launch; a start that reads nothing writes no window line and keeps a real recovered snapshot's window record, a replayed snapshot carrying none.
viola up therefore returns a hand-started root to the workspace its start read, including after a later nothing-read start; under --origin the window step is unchanged.
A run start's run role file gains one hyprctl-probe process-start and process-exit pair wherever a hyprctl resolves on PATH; the run-log line counts the tests pin moved by +2, and the diagnostics schema test's real-run total moved from 20 to 26 lines.
No test start reaches the host's compositor any more: root test spawns (the tied viola spawn helper and the outer PTY) put a shared stand-in compositor first on PATH, the harness session bin holds a stand-in hyprctl in absent mode beside claude, the rig's rehearsal children take a stand-in first on PATH while a live start keeps the host's, and an in-process unit start uses a start-read seam set in code.
A new census test walks every inherited-PATH read under the test sources against a closed list of 5 rows, each naming its planting line or its reason.
The R4b rehearsal's placed count now divides by every live instance (it read red placed=2/3 before the change and green placed=3/3 after), and its stand-in reply set gains a workspace-2 move fixture.
@task_file n=1 path=src/run/window.rs
what: the window placement component: the start's own-window read over the Hyprland seam (one clients read, the nearest ancestor pid's window, at most 8 ancestors) beside the unchanged window step, with its unit cases
@task_file n=2 path=src/cmd/run.rs
what: the viola run start: the start sequence that writes the first snapshot and the run start events, now choosing the window record and whether a window line is written
@task_file n=3 path=src/cmd/run/test_cases.rs
what: the in-process unit cases of the viola run start, including the first-snapshot window cases
@task_file n=4 path=src/cmd/revive.rs
what: the viola revive start, which builds its launch through the shared run start
@task_file n=5 path=src/cmd/adopt.rs
what: the viola adopt start, which builds its launch through the shared run start
@task_file n=6 path=scripts/r4-up.sh
what: the R4 live reading script for viola up, its R4b rehearsal and its placed verdict rule, with the stand-in compositor reply set it plants
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the harness boot command: it builds the session home and the harness-scoped PATH session bin, now planting a stand-in compositor beside claude
@task_file n=8 path=crates/viola-e2e/src/rig/isolate.rs
what: the live rig's child isolation: the rehearsal children's environment, now planting a stand-in compositor first on PATH
@task_file n=9 path=crates/viola-e2e/src/rig/mod.rs
what: the standing live rig: its rehearse and live arms, the rehearsed environment of its children
@task_file n=10 path=tests/cli_up.rs
what: the viola up integration suite, now with the hand-started root returned to its start workspace
@task_file n=11 path=tests/contract_hyprland_seam.rs
what: the Hyprland seam contract suite, now holding the census of inherited-PATH builders that plant a stand-in compositor
@task_file n=12 path=tests/cli_revive.rs
what: the viola revive integration suite: a revive without --origin reads its window and moves nothing
@task_file n=13 path=tests/cli_focus.rs
what: the viola focus integration suite: focus of a hand-started session finds its window by ancestry
@task_file n=14 path=tests/run_cli.rs
what: the viola run start integration suite pinning the run role file's line shape and line counts
@task_file n=15 path=tests/contract_diag_schema.rs
what: the diagnostics schema conformance check over lines from real runs, with its pinned line total
@task_file n=16 path=tests/support/fake.rs
what: the root test support's fake agent helpers, now the shared stand-in compositor directory and its planting
@task_file n=17 path=tests/support/home.rs
what: the root test support's per-test home and its test-scoped PATH builder, now with the stand-in compositor first
@task_file n=18 path=tests/support/outer_pty.rs
what: the outer PTY test driver that spawns viola for human TTY cases, now giving its child the stand-in compositor PATH
@task_file n=19 path=tests/support/tied.rs
what: the tied viola spawn helper every root test uses to start viola, now giving its child the stand-in compositor PATH
@task_item n=1 part=touches
contract/run-start-events/order is stale: a start under --origin, or one whose start read found its window, writes one window line after launch; a nothing-read start writes none.
@task_item n=2 part=touches
contract/event-log/start-wheel-record and decision/start-lines-read-from-start-offset rule over the start's event lines, which now gain a window line for a plain run, a hand revive and adopt when the read finds a window.
@task_item n=3 part=touches
decision/window-reopen-proven-live: the R4 reading's R4b rehearsal placed rule now counts every live instance as its denominator, and its stand-in set gains a workspace-2 move fixture; the verdict line's grammar is unchanged.
@task_item n=4 part=touches
decision/window-placement-proven-live: real placement stays proven only live, while the start read now records a hand-started session's window that viola up returns it to, proven in the rehearsal and integration tiers over a stand-in.
@task_item n=5 part=touches
decision/snapshot-replay-fields, decision/replayed-snapshot-has-no-endpoint and decision/snapshot-replayed-from-log: a replayed snapshot carries no window into a start's record, while a real recovered snapshot's window is kept by a nothing-read start.
@task_item n=6 part=touches
contract/snapshot/run-fields and the instance snapshot contract rows: the first snapshot of every start now records the window its read found, placement unplaced.
@task_item n=7 part=touches
decision/run-checks-before-child-spawn, decision/run-start-verify-and-trust-after-bind and contract/viola-run-start/child-after-events: the start read runs after the trust step and before the first snapshot and the child's spawn.
@task_item n=8 part=touches
contract/log-event-corr/process-start, contract/log-event-corr/process-exit and decision/codes-only-role-logs: the run role file gains one existing hyprctl-probe process-start and process-exit pair per start where a hyprctl resolves.
@task_item n=9 part=touches
decision/diagnostics-schema-conformance and decision/diagnostics-schema-validation: the real-run diagnostics check's pinned line total moved from 7 + 5 + 8 to 9 + 7 + 10.
@task_item n=10 part=touches
decision/harness-scoped-path and decision/boot-paths-declared-once: the harness session bin now holds a stand-in hyprctl (the fake agent), hyprctl-mode absent and the recorded Hyprland set beside claude.
@task_item n=11 part=touches
contract/boot-readiness/events and the boot-readiness rows: readiness lines 1 to 4 stay wheel, lineage, launch, session-start with the stand-in compositor absent.
@task_item n=12 part=touches
contract/harness-boot-reason/build-failed: the boot's copy of the recorded Hyprland set is best-effort, since a required copy turned an unknown-CLI-version boot into build-failed.
@task_item n=13 part=touches
decision/fake-agent-on-test-path, decision/agents-stub-from-files-no-env and decision/external-processes-real-stubs: a stand-in compositor executable is now planted first on every test-scoped PATH.
@task_item n=14 part=touches
decision/no-untied-viola-spawn, decision/test-started-viola-drops-env and decision/test-viola-drops-session-vars: the tied viola spawn and the outer PTY now give a child that sets no PATH the shared stand-in compositor PATH.
@task_item n=15 part=touches
decision/tests-never-read-host-sessions and decision/no-real-network-in-tests: test starts now never reach the host's compositor either, held by a census and a stand-in control.
@task_item n=16 part=touches
decision/kr-seams-rehearse-only, decision/live-rig-clean-start and decision/standing-live-rig: the rig's rehearsal children take a stand-in compositor first on PATH, while a live start keeps the host's.
@task_item n=17 part=touches
decision/mocks-only-at-product-seams and decision/forced-window-hook-is-test-parameter: the launch gains a start-read seam set in code (no env var, flag or feature), and the in-process span unit case sets it to a read that finds nothing.
@task_item n=18 part=touches
decision/one-shared-test-helper and decision/shared-e2e-helpers: the stand-in compositor is one shared helper directory under the cargo target tmpdir, planted by the claude dir helper and the PATH builders.
@task_item n=19 part=touches
decision/bounded-readers: the start read is one clients read under the seam's per-read deadline, with no poll and no wait beyond it.
@task_item n=20 part=touches
contract/revive-* rows and decision/revive-preflight-order: a hand revive without --origin now reads its window, records it and moves nothing, through the shared run start.
@task_fact n=1 slug=mocking-stubbing-discipline
fact: No test start reaches the host's compositor: every test PATH builder and every test spawn that sets no PATH puts a stand-in hyprctl first on PATH, and a live rig start alone keeps the host's.
@task_fact n=2 slug=integration-test-strategy
fact: Every inherited-PATH read under the root tests, the member crates' tests and the e2e crate's sources is a row of one closed census list naming its planting line or its reason; a new unlisted read fails the census.
@task_fact n=3 slug=5-command-implementation
fact: The harness session bin holds a stand-in compositor beside claude (the fake agent as hyprctl, mode absent, the recorded Hyprland set copied best-effort), so a harness start reads nothing from the host's compositor and readiness lines 1 to 4 are unchanged.
@task_fact n=4 slug=6-e2e-test-strategy
fact: The live rig's rehearsal children take a stand-in compositor first on PATH; a live start keeps the host's.
@task_fact n=5 slug=mocking-stubbing-discipline
fact: An in-process product start in a unit test is kept off the host's tools by a start-read seam set in code on the launch, never by an env var, flag or feature.
@task_fact n=6 slug=test-data-fixtures
fact: A stand-in compositor reply set carries one move fixture per workspace a case can be asked to move to.
@task_fact n=7 slug=e2e-test-strategy
fact: The R4b rehearsal's placed count divides by every live instance, not only those with a window line before their newest one.
@task_fact n=8 slug=integration-test-strategy
fact: A test of a start's origin word reads the runner's inherited VIOLA_NAME where its spawn keeps the environment: agent under a wrapped session, cli in CI.
@task_item n=1 part=untouched
CI workflows, their jobs, artifacts, action pins, permissions and caches: no workflow or gate changed.
@task_item n=2 part=untouched
Coverage floors, mutation thresholds and verdicts, perf budgets and hyperfine gates: no threshold, floor or budget moved.
@task_item n=3 part=untouched
MCP tools, tools/list, MCP replies and invalid-params fields: no MCP surface changed.
@task_item n=4 part=untouched
viola send, answer, release, wait and last, dialogs and hook decision bodies: none of their behaviour or outputs changed.
@task_item n=5 part=untouched
The wrapper channel, JSON-RPC errors, link and unlink methods and instance-unreachable causes: no IPC method, endpoint or socket added.
@task_item n=6 part=untouched
Peer-credential, server-identity and impostor-server checks: no security control on the channel changed.
@task_item n=7 part=untouched
Fuzz, property tests, fixture recording, scrub and hygiene walks, secret scan: untouched.
@task_item n=8 part=untouched
The viola list board, list --json and agent-run status shapes: no field added.
@task_item n=9 part=untouched
Supply chain, cargo-deny bans, crate set and dependencies: no crate or dependency added or removed.
@task_item n=10 part=untouched
The pre-push gate, the harness run and gate commands, their exit codes and breach reasons: unchanged.
