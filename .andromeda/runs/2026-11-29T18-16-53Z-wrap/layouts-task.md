@task_prose part=session
Every start with no window step now reads its own terminal window once: a plain viola run, a hand viola revive (no --origin) and viola adopt make ONE compositor clients read, take the window of the nearest of at most 8 ancestor pids, move nothing, and record it with placement unplaced and origin cli or agent.
A start whose read found a window appends one window event line after launch; a start that read nothing writes no window line and keeps the window record of a real recovered snapshot, a replayed or absent snapshot carrying none.
viola up therefore returns a hand-started root to the workspace its start read, and a later nothing-read start keeps that workspace.
A run start's run log gains the compositor probe's process-start and process-exit pair wherever hyprctl resolves; the R4b rehearsal's placed count now counts every live instance, red before the change and green after.
Tests now put a stand-in compositor first on every inherited PATH, held by a new census of every PATH reader; no CLI flag, verb, output line, refusal, exit code, env var or placement word was added or retired.
@task_file n=1 path=src/run/window.rs
what: the wrapper's window step and the new start read of its own terminal window — the compositor clients read through the Hyprland seam, the ancestor walk bound, the unplaced placement record
@task_file n=2 path=src/cmd/run.rs
what: the viola run start — the launch, the trust step, the first instance snapshot and its window record, the start's event lines
@task_file n=3 path=src/cmd/run/test_cases.rs
what: the unit cases of the viola run start — the first snapshot's window record and window line
@task_file n=4 path=src/cmd/revive.rs
what: the viola revive start — it builds the launch the shared start runs, now with the start window read
@task_file n=5 path=src/cmd/adopt.rs
what: the viola adopt start — it builds the launch the shared start runs, now with the start window read
@task_file n=6 path=scripts/r4-up.sh
what: the R4b viola up rehearsal and live proof — its placed verdict count and the stand-in compositor's move fixtures
@task_file n=7 path=crates/viola-e2e/src/harness/boot.rs
what: the agent-run harness session boot — the session bin now holding the stand-in compositor beside the fake claude
@task_file n=8 path=crates/viola-e2e/src/rig/isolate.rs
what: the e2e rig's child isolation — the rehearsal children's environment with a stand-in compositor first on PATH
@task_file n=9 path=crates/viola-e2e/src/rig/mod.rs
what: the e2e rig — the rehearsed environment of its children, a live start keeping the host's PATH
@task_file n=10 path=tests/cli_up.rs
what: the integration cases of viola up — returning instances to their recorded workspaces, a hand-started root included
@task_file n=11 path=tests/contract_hyprland_seam.rs
what: the Hyprland seam contract checks — now with the census that every inherited test PATH plants a stand-in compositor
@task_file n=12 path=tests/cli_revive.rs
what: the integration cases of viola revive — a hand revive now reads its window and moves nothing
@task_file n=13 path=tests/cli_focus.rs
what: the integration cases of viola focus — a hand-started session's window found by ancestry
@task_file n=14 path=tests/run_cli.rs
what: the integration cases of the viola run start — the run log's line shape and counts
@task_file n=15 path=tests/contract_diag_schema.rs
what: the diagnostic log schema contract check over real runs' log lines
@task_file n=16 path=tests/support/fake.rs
what: the test support's fake agent and the shared stand-in compositor it plants
@task_file n=17 path=tests/support/home.rs
what: the test support's viola home and PATH builder, now with the stand-in compositor first
@task_file n=18 path=tests/support/outer_pty.rs
what: the test support's outer pseudo-terminal spawn, its default PATH with the stand-in compositor
@task_file n=19 path=tests/support/tied.rs
what: the test support's tied viola command builder, its default PATH with the stand-in compositor
@task_item n=1 part=touches
contract/viola-revive/no-window: a hand viola revive with no --origin no longer leaves the window unrecorded; it reads its own terminal window once and records it unplaced, moving nothing — the row is stale.
@task_item n=2 part=touches
contract/cli-verbs/revive: the verb's start without --origin now records the window its one read found, through the shared start.
@task_item n=3 part=touches
contract/cli-verbs/run: a plain viola run now records its own terminal window unplaced from one read at start, with no window step and no move.
@task_item n=4 part=touches
contract/cli-verbs/adopt: viola adopt reaches the same start read and records the window it found.
@task_item n=5 part=touches
contract/cli-verbs/up: viola up now returns a hand-started root to the workspace its start read, and keeps that workspace across a later start that read nothing.
@task_item n=6 part=touches
contract/cli-verbs/focus: indirect — focus of a hand-started session finds its window by ancestry; the start's own walk is a third ancestor walk of at most 8 pids, in memory only.
@task_item n=7 part=touches
contract/viola-run/start-output and contract/viola-revive/start-output: indirect, check only — the start's human output gains no line; the new window line is an event-log line, not stdout or stderr.
@task_item n=8 part=touches
contract/viola-revive/preflight-order: indirect — the start read runs after the trust step and before the first snapshot and the child's spawn; no preflight or refusal moved.
@task_item n=9 part=touches
decision/cli-holds-every-action: indirect, check only — the start read is no new verb or flag; no action left or entered the CLI.
@task_fact n=1 slug=surface-cli
fact: A viola run, a hand viola revive without --origin and viola adopt read their own terminal window once at start (one compositor clients read, no poll, nothing moved) and record it with placement unplaced; a start that reads nothing keeps a real recovered snapshot's window record, so viola up returns a hand-started root to its start workspace.
@task_item n=1 part=untouched
The console surface: its frame floor, key line, redraw and off-loop reads are not reached.
@task_item n=2 part=untouched
The web surface absence and the CLI deep-link absence: no page, link or URL coupling was added.
@task_item n=3 part=untouched
The CLI token rendering, colour, SGR styling, TTY detection and output-mode decisions: no styling or mode changed.
@task_item n=4 part=untouched
The viola list board, the BAY line and viola list --json: no column, word, tree or document changed.
@task_item n=5 part=untouched
viola send, viola wait, viola last, viola answer and the readback mirror and vocabulary: no output, refusal or hint changed.
@task_item n=6 part=untouched
The CLI exit codes, the exit-21 hints and --json details, the internal-error forms and the refusal line form: no code, cause or hint moved.
@task_item n=7 part=untouched
The viola mcp tools and results, viola link and unlink output, viola switch output, the wheel verbs, viola verify and viola plugin install: none reached.
@task_item n=8 part=untouched
viola --help and per-verb usage: no verb, flag or group row was added or removed.
