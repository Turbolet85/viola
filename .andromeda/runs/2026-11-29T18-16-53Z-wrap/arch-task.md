@task_prose part=session
A start with no window step (a plain viola run, a hand viola revive without --origin, viola adopt) now makes one read-only compositor read: one clients request, the window of the nearest of at most 8 ancestor pids, nothing moved, the ancestor chain held in memory only.
Such a start records the found window as placement unplaced with origin agent (under a parsed own VIOLA_NAME) or cli, and appends one existing-kind window line after launch; a start that read nothing writes no window line and keeps a real recovered snapshot's window record, a replayed or absent snapshot carrying none.
So viola up now returns every live instance, a hand-started root included, to the workspace its start recorded; the record is never re-read during the session's life and stands until the next start.
Measured: a run start's run role log gains the existing hyprctl-probe process-start and process-exit pair wherever a hyprctl resolves on its PATH; the R4b rehearsal's placed count now counts every live instance, red before and green after.
Every test child that inherits PATH now finds a stand-in compositor first, and a new census holds a closed list of the test PATH readers; the product read is fixed in code on the start's launch value, reached by no env var, flag or feature.
No new IPC method, endpoint, event kind, socket, port, env var, CLI flag, seam request, placement word, crate, dependency or schema field; nothing retired.
@task_file n=1 path=src/run/window.rs
what: edited — the window step and its compositor reads: now also the start's one read-only own-window read through the Hyprland seam and its ancestry bound of 8 pids
@task_file n=2 path=src/cmd/run.rs
what: edited — the start path shared by run, revive and adopt: its launch value, its start order, the first snapshot's window record and the window event line
@task_file n=3 path=src/cmd/run/test_cases.rs
what: edited — the root bin's in-process unit checks of the start path and its first snapshot
@task_file n=4 path=src/cmd/revive.rs
what: edited — the revive verb, which resumes a gone instance in place through the start path
@task_file n=5 path=src/cmd/adopt.rs
what: edited — the adopt verb, which wraps an existing session through the start path
@task_file n=6 path=scripts/r4-up.sh
what: edited — the R4b live proof and rehearsal of viola up's re-open and placement, its placed verdict rule and its stand-in compositor reply set
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: edited — the test harness session boot and its session bin of stand-in tools
@task_file n=8 path=crates/viola-e2e/src/rig/isolate.rs
what: edited — the live rig's isolation of a rehearsal child's environment and PATH
@task_file n=9 path=crates/viola-e2e/src/rig/mod.rs
what: edited — the live rig's rehearsal and live child environment
@task_file n=10 path=tests/cli_up.rs
what: edited — the integration checks of viola up's re-open and placement
@task_file n=11 path=tests/contract_hyprland_seam.rs
what: edited — the Hyprland seam contract checks, now holding the census of test PATH readers that plant a stand-in compositor
@task_file n=12 path=tests/cli_revive.rs
what: edited — the integration checks of the revive verb
@task_file n=13 path=tests/cli_focus.rs
what: edited — the integration checks of the focus verb's window lookup by ancestry
@task_file n=14 path=tests/run_cli.rs
what: edited — the integration checks of a run start's process log lines
@task_file n=15 path=tests/contract_diag_schema.rs
what: edited — the diagnostics line schema check over real runs' lines
@task_file n=16 path=tests/support/fake.rs
what: edited — root test support for the fake agent, now planting the shared stand-in compositor
@task_file n=17 path=tests/support/home.rs
what: edited — root test support for each test's isolated viola home and its PATH
@task_file n=18 path=tests/support/outer_pty.rs
what: edited — root test support spawning viola under an outer PTY
@task_file n=19 path=tests/support/tied.rs
what: edited — root test support spawning a test-tied viola child
@task_item n=1 part=touches
contract/wrapper-event-appends/window is stale: the wrapper now appends a window line under --origin or when a start's own read found its window, not only under --origin.
@task_item n=2 part=touches
contract/instance-snapshot/window gains a rule: a start that read nothing keeps a real recovered snapshot's window record; a replayed or absent snapshot gives none.
@task_item n=3 part=touches
contract/event-data/window and contract/normalised-event-kinds/window: a start with no window step now writes a window line, placement unplaced, origin cli or agent; no new placement or origin word.
@task_item n=4 part=touches
decision/run-start-order: the start now makes one compositor read after the trust step and before the first snapshot and the child's spawn.
@task_item n=5 part=touches
decision/revive-in-place and decision/revive-resumes-in-place: a hand revive without --origin now records the window its read found and moves nothing.
@task_item n=6 part=touches
decision/up-selection-rule and decision/up-parents-first, indirectly: up now returns a hand-started root to the workspace its start recorded, because every start records one.
@task_item n=7 part=touches
contract/cli-verbs/run, contract/cli-verbs/adopt, contract/cli-verbs/revive and contract/cli-verbs/up: what each start records and what up restores changed, no flag added.
@task_item n=8 part=touches
decision/window-features-target-hyprland and decision/hyprland-seam-crate: a new caller of the one compositor seam, the start's read-only clients read.
@task_item n=9 part=touches
decision/hyprctl-direct-spawn and decision/no-shell-out: every start where a hyprctl resolves now spawns it once, with the seam's closed argv.
@task_item n=10 part=touches
contract/diagnostics-role-files/run-name: the run role file gains one existing hyprctl-probe process-start and process-exit pair per start where a hyprctl resolves.
@task_item n=11 part=touches
decision/codes-only-process-logs and decision/process-logs-hold-codes-only: the new read puts no address, pid or workspace on a process-log line.
@task_item n=12 part=touches
contract/child-environment/viola-name and contract/viola-cli-arguments/run-origin, indirectly: the start's origin word is agent under a parsed own VIOLA_NAME, else cli, when no --origin is given.
@task_item n=13 part=touches
decision/no-environment-configuration and decision/test-seams-not-configuration: the start's read is a value set in code on the launch, reached by no env var, flag or feature; the in-process unit check sets one that finds nothing.
@task_item n=14 part=touches
decision/test-isolated-viola-home, decision/no-live-claude-in-ci and decision/real-cli-probe-local-only, indirectly: no test start may now reach the host's compositor; a stand-in hyprctl stands first on every inherited test PATH.
@task_item n=15 part=touches
decision/e2e-test-only and decision/fake-agent-test-seams: viola-e2e's harness session bin and rig rehearsal children now carry a stand-in compositor beside the fake agent.
@task_item n=16 part=touches
decision/process-liveness-signals, indirectly: the start's ancestor walk reads the state crate's liveness ancestry, held in memory and never recorded.
@task_item n=17 part=touches
decision/bounded-readers: the start read is bounded by the seam's one per-read deadline, with no poll and no window wait.
@task_fact n=1 slug=established-decisions
fact: A start with no window step makes one read-only clients read, takes the window of the nearest of at most 8 ancestor pids, records it unplaced and moves nothing; nothing re-reads it before the next start.
@task_fact n=2 slug=occupied-resources
fact: Every test child that inherits PATH finds a stand-in compositor first, so no test start reaches the host's hyprctl; a census holds every test PATH reader in a closed list naming its planting or its reason.
@task_item n=1 part=untouched
The wheel, its claim, release and human take rules: no wheel behaviour moved.
@task_item n=2 part=untouched
Send, paste, confirmation windows and send refusals: no send path changed.
@task_item n=3 part=untouched
Hooks, the hook-to-kind map, dialog hold and hook tiers: no hook or dialog behaviour moved.
@task_item n=4 part=untouched
The MCP server, its tools, results and stdin caps: no MCP surface changed.
@task_item n=5 part=untouched
Wrapper channel frames, methods, fault codes and protocol version: no channel method or frame changed.
@task_item n=6 part=untouched
viola verify, the capability ledger, ledger stamps and their writer: no verify or ledger behaviour moved.
@task_item n=7 part=untouched
Build system, dependency policy, toolchain, CI workflows and release: no dependency, crate, lint or workflow changed.
@task_item n=8 part=untouched
Names of binaries, commands, crates, env vars and servers: no name taken or freed.
@task_item n=9 part=untouched
config.json keys, the snapshot envelope, list payload and board fields: no schema or config field added.
@task_item n=10 part=untouched
The absences (daemon, database, network port, graphical frontend, other OSes): none is affected.
