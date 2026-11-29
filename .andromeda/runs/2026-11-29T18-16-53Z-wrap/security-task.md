@task_prose part=session
Every wrapper start now records its session's window, however the session started: a plain viola run, a hand viola revive and viola adopt with no window step each make ONE read-only compositor clients read at start.
The read takes the window of the nearest pid of the wrapper's own ancestry (at most 8 ancestor pids, held in memory only) that a listed window carries, records it with placement unplaced and origin cli or agent (agent under a parsed own VIOLA_NAME), moves nothing, and appends one window event line after launch.
A start whose read finds nothing writes no window line and keeps a real recovered snapshot's window record; a replayed or absent snapshot carries none. viola up so returns a hand-started root to its start workspace.
The read runs under the seam's per-read hyprctl deadline with no wait poll, its child gets the R8 names stripped, its reply text dropped at the address parse, and the run log gains the seam's existing hyprctl-probe process-start and process-exit pair per start; no IPC method, endpoint, env var, CLI flag, seam request or placement word was added.
Test starts no longer reach the host's compositor: every test builder that inherits PATH puts a stand-in compositor first on it, held by a new census over a closed list of PATH readers; the R4b rehearsal now counts every live instance in its placed rule.
@task_file n=1 path=src/run/window.rs
what: edited — the wrapper's window step and the start's compositor read: the clients read of its own terminal's window by the ancestry walk, the ancestor bound, the run.window span
@task_file n=2 path=src/cmd/run.rs
what: edited — viola run's start: the launch, the window record and window line chosen for the first snapshot, the start state written
@task_file n=3 path=src/cmd/run/test_cases.rs
what: edited — the start's unit cases: the first snapshot's window record, the nothing-read keep, the replayed snapshot carrying no window
@task_file n=4 path=src/cmd/revive.rs
what: edited — viola revive's start, now reaching the start's window read without a window step
@task_file n=5 path=src/cmd/adopt.rs
what: edited — viola adopt's start, now reaching the start's window read
@task_file n=6 path=scripts/r4-up.sh
what: edited — the R4 up script and its R4b rehearsal: the placed rule over every live instance, the stand-in workspace-2 move fixture
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: edited — the harness session boot: the session bin now holds a stand-in compositor beside claude
@task_file n=8 path=crates/viola-e2e/src/rig/isolate.rs
what: edited — the rig's child isolation: a stand-in compositor planted and put first on a rehearsal child's PATH
@task_file n=9 path=crates/viola-e2e/src/rig/mod.rs
what: edited — the rig's rehearsal environment: rehearsed children take the stand-in first, a live start keeps the host's
@task_file n=10 path=tests/cli_up.rs
what: edited — viola up integration cases: a hand-started root returned to its start workspace, a nothing-read start keeping it
@task_file n=11 path=tests/contract_hyprland_seam.rs
what: edited — the Hyprland seam contract tests, now holding the census that every inherited-PATH test builder plants a stand-in compositor
@task_file n=12 path=tests/cli_revive.rs
what: edited — viola revive integration cases: a revive without origin reads its window and moves nothing
@task_file n=13 path=tests/cli_focus.rs
what: edited — viola focus integration cases: focus of a hand-started session finding its window by ancestry
@task_file n=14 path=tests/run_cli.rs
what: edited — viola run integration cases pinning the run log's line shapes and counts
@task_file n=15 path=tests/contract_diag_schema.rs
what: edited — the diagnostics schema contract test over real runs' log lines
@task_file n=16 path=tests/support/fake.rs
what: edited — test support for the fake agent: the shared stand-in compositor directory
@task_file n=17 path=tests/support/home.rs
what: edited — test support for test homes: the PATH builder with the stand-in first
@task_file n=18 path=tests/support/outer_pty.rs
what: edited — test support for the outer pty spawn: the stand-in compositor on a child that sets no PATH
@task_file n=19 path=tests/support/tied.rs
what: edited — test support for tied viola spawns: the stand-in compositor on a child that sets no PATH
@task_item n=1 part=touches
The rule that the wrapper's window step moves only its own terminal's window: a start with no window step now makes one read-only clients read, takes the window of the nearest of at most 8 ancestor pids, and moves nothing; the row is to carry that read.
@task_item n=2 part=touches
The window record kept to the snapshot and the event log: more starts now write it (plain run, hand revive, adopt), still only there; a nothing-read start keeps a real recovered snapshot's record.
@task_item n=3 part=touches
Recorded window origin authenticates nothing: a plain start now records origin cli, or agent under a parsed own VIOLA_NAME, a self-reported word.
@task_item n=4 part=touches
Focus raises only a window of the session's ancestry, and the open and focus ancestor walks held in memory: a third such walk now exists at every start, bounded to 8 pids, matching by pid in the wrapper's ancestry only.
@task_item n=5 part=touches
The hyprctl child bounded by a deadline: the start's read runs under the seam's one per-read deadline (5 s) with no wait poll; no new bound was taken.
@task_item n=6 part=touches
Hyprland reply text dropped at the parse: the start's read takes the window address through the seam's address parse and drops the reply text.
@task_item n=7 part=touches
viola run's hidden window flags checked: under --origin the window step stands as before; without it the start now reads its window; no flag was added.
@task_item n=8 part=touches
A new seam or environment read needs a log entry: every start where hyprctl resolves now spawns the seam's hyprctl-probe child, logged by the existing process-start and process-exit pair, and reads its own VIOLA_NAME for the origin word.
@task_item n=9 part=touches
Child processes trust PATH: the start resolves hyprctl from PATH as open's window step does; none resolved means nothing spawned.
@task_item n=10 part=touches
Parent identity variables stripped from the child and the R8 CLAUDE environment strip: the start's hyprctl child gets the R8 names stripped.
@task_item n=11 part=touches
Replayed snapshot runs nothing, is inert and its fallbacks: a replayed snapshot carries no window into a start's record.
@task_item n=12 part=touches
Refusals and log lines hold no paths, pids or ids: the start's read puts no address, pid or workspace on a process-log line; its span field outcome reads unplaced or nothing-read only.
@task_item n=13 part=touches
Adopt acts on no process it did not start: adopt now reaches the start's window read, a read of the compositor that signals and moves nothing.
@task_item n=14 part=touches
The R4 up script ends only its own processes: its rehearsal changed its placed rule to count every live instance and gained a workspace-2 move fixture in its stand-in set.
@task_item n=15 part=touches
Test seams only under the fake-agent feature, compiled out of release, and no switch turning off a control: the in-process unit case is kept off the host's compositor by a function pointer set in code, no env var, flag or feature.
@task_item n=16 part=touches
Tests use their own home and the hermetic child environment: test starts that inherit the runner's PATH now take a stand-in compositor first, so no test start reaches the host's compositor.
@task_item n=17 part=touches
Every product reader bounded or named: the start's clients reply is read through the seam's existing bounded reader, no new reader.
@task_item n=18 part=touches
sysinfo for process identity: the start's ancestor chain comes from the state crate's liveness ancestors walk of the wrapper's own pid.
@task_fact n=1 slug=data-protection
fact: A wrapper start's ancestor walk, at most 8 pids up from its own process, is held in memory only and never recorded, beside open's and focus's walks.
@task_fact n=2 slug=authentication-authorization
fact: A start with no window step reads its own terminal's window by one clients request alone, takes no window outside the wrapper's ancestry, and moves no window.
@task_fact n=3 slug=secret-management
fact: No test start reaches the host's compositor: every test builder that inherits PATH puts a stand-in compositor first on it, held by a census over a closed list of PATH readers, each naming its planting line or its reason.
@task_item n=1 part=untouched
The IPC channel, its methods, frames, error codes, peer euid checks and socket directory rules: no method, endpoint or socket was added or changed.
@task_item n=2 part=untouched
The MCP server, its tools, stdin cap and structuredContent: untouched.
@task_item n=3 part=untouched
viola hook, its payload parsing, fail-open and decision details: untouched.
@task_item n=4 part=untouched
Dependency security, pins, advisory floors, licence list, cargo-deny and the workflows: no dependency or tool changed.
@task_item n=5 part=untouched
viola verify, its stamps, probes, fixtures and refusal codes: untouched.
@task_item n=6 part=untouched
Paste and send text validation, answer behaviour, the wheel and human typing: untouched.
@task_item n=7 part=untouched
The pinned binary, plugin files, marketplace and the Claude home: nothing written or re-hashed differently.
@task_item n=8 part=untouched
config.json keys, the console and viola list's board: no config key, console action or board column changed.
@task_item n=9 part=untouched
Credential stripping by name for the claude child, the artifact canary scan and the absences: no secret, listener, network call or release stage added.
