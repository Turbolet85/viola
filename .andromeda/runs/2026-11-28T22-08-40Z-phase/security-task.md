@task_prose part=chunk
A verification chunk over the fleet console as built (viola console) and over the fleet starts (viola open, viola up, viola revive): it re-measures the built console against keyboard-only reach, no key trap, states by word with no colour, the visible selection mark, consistent labels and no spinner while an action child runs.
It builds only tests that witness what the console already does, driving it under its own pseudo-terminal with a test-owned home, the test-scoped PATH and fake agents only; no product change to the console is built (each mend is an operator fork).
It re-reads the TUI boundary of open, up and revive: what each writes to the operator's terminal and what it leaves to the spawned terminal.
It extends the R4b rehearsal check's after phase, rehearsal form only: reading each live instance's two newest session-start lines and requiring a live parent edge, and reading gone instances from the home's instances directory against the board's live names; the live arm stays unfired.
Master rows stating these rules are written only on the operator's word.
@task_file n=1 path=scripts/r4-up.sh mark=edits
what: the R4b live-round rehearsal script for viola up across a reboot, and its rehearsal stand-ins — edits: the after phase in its rehearsal form (the session-start reading, the parent-edge requirement, the gone count read from the instances directory)
@task_item n=1 part=needs
The console's key reader, bounded and closed: every key in every mode (the list, a confirm, an answer prompt, the editing line, a result shown, a refusal shown, the one-line frame below the 80x24 floor) is measured for where it lands, including q and Ctrl-C, by tests that only witness its closed key set.
@task_item n=2 part=needs
The console's editing line, bounded: the tests drive it to its bound and read how it is left, without changing what it accepts.
@task_item n=3 part=needs
The console's answer prompt reads the dialog kind and id only: tests driving a permission or plan answer from the list see only those, over a fake agent's dialog.
@task_item n=4 part=needs
The console runs its actions as children of its own exe, and an action child may outlive a quit: the no-spinner reading and the quit-while-an-action-runs reading are taken over that child, inside the 53.5 s bound the directive names.
@task_item n=5 part=needs
The console hands typed text to its verbs as data only: a test that sends text from the editing line passes it as data, never as a command.
@task_item n=6 part=needs
viola console checks its terminal and home first: the refusal-shown mode and the console's strict-modes refusal are reached under a test-owned home only.
@task_item n=7 part=needs
States by word, no colour: the console draws no colour; terminal colour facts are read for list only and only compared, choose SGR only, and no width or colour override environment variable exists, so the 80-column cut and the 80x24 floor are reached by the pty's own size alone.
@task_item n=8 part=needs
Human-mode output escapes control characters and error messages carry no upstream text: the words a test reads off the frame (wheel, instance state, refusal, result, confirm) are those escaped human words.
@task_item n=9 part=needs
Console diagnostics lines hold closed words and counts: any diagnostics a console test reads back is closed words only.
@task_item n=10 part=needs
The fleet starts' TUI boundary re-read: viola open spawns its terminal directly with its closed argument allowlist; viola up checks before its log and before a spawn; revive spawns in the recorded cwd with its trailing words as argv; the wrapper's window step and focus act only on its own terminal's window or the session's ancestry.
@task_item n=11 part=needs
R4b-1 reads each live instance's two newest session-start lines in its own event log, bounded and tolerant of a torn line, and prints words only — never an id's characters, a path or a pid.
@task_item n=12 part=needs
R4b-1's green needs at least one live parent edge: the recorded parent is read from the snapshot and the event log and authenticates nothing.
@task_item n=13 part=needs
R4b-2 reads the names under the home's instances directory against the board's live names and reads red on a name not live: names pass the viola name check before any path is built, the board holds the home to its read rule, and the reading writes nothing.
@task_item n=14 part=needs
The R4b rehearsal runs only its own processes and its own terminal, under its own home: no live arm fired, nothing read of the real Claude home or the real viola home, no key to a real terminal, no real claude, no compositor dispatch beyond a named read-only query.
@task_item n=15 part=needs
Fleet start tests strip the inherited CLAUDE credentials from the child and keep the child environment hermetic, as every test start under the test-scoped PATH owes.
@task_standing n=1
convention: each new test uses its own home, kept out of git, and removes only the directories it created
home: secret-management · security-anti-patterns-never-do-these
@task_standing n=2
convention: each new test seam lives only under the fake-agent feature and is compiled out of the release build
home: security-anti-patterns · input-validation
@task_standing n=3
convention: each new recorded screen fixture keeps only signature rows and passes the fixture hygiene walk
home: data-protection
@task_standing n=4
convention: each new seam or environment read a test adds needs its log entry
home: security-anti-patterns-never-do-these
@task_standing n=5
convention: each CI upload a new test produces is gated by the artifact canary scan
home: bootstrap-phases
@task_item n=1 part=not_needed
The MCP server, its tools, stdin cap and isError results: the chunk adds no tool and drives no MCP client.
@task_item n=2 part=not_needed
The hook contract (hook payloads, hook decisions, the hook's silent exit): no hook path is changed or measured.
@task_item n=3 part=not_needed
viola verify, its probes, stamps, refusal codes and the live-rig arms against the real claude CLI: no real CLI is run.
@task_item n=4 part=not_needed
The wrapper channel's wire format, its JSON-RPC error codes and per-method params: the console's actions are measured by keys, not by new frames.
@task_item n=5 part=not_needed
Pinned binary placement, plugin install and the marketplace tree, and the trust record: nothing is installed or pinned.
@task_item n=6 part=not_needed
The release workflow, dist attestations, signed self-update and the scheduled fuzz and advisory runs: no release stage is touched.
@task_item n=7 part=not_needed
config.json values and the revive --json codes and documents: no config key is read and no JSON document is changed.
@task_item n=8 part=not_needed
The absences (hosting, network listeners, accounts, secrets, regulated data, webhooks, databases): nothing here comes near them.
