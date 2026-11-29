@task_prose part=chunk
Every start path (open, a plain run in a terminal another launcher opened, revive, adopt, up, the console's o and v) records the workspace its window lives on as a window line in the instance's record.
viola up after a reboot brings each instance, a hand-started root included, back to that recorded workspace instead of where up was typed.
The R4b rehearsal's read-only after phase over the fakes gains the hand-started root's placement as a field it can fail on, so its placed count reads n/n only when that root came back.
It claims no capability and makes no live start; its fail side is measured at P3 in the rehearsal form before it is written.
@task_file n=1 path=src/run/window.rs mark=edits
what: the wrapper's window step at start, which reads the compositor and writes the window line with its placement word — edits: the run start's window step
@task_file n=2 path=src/cmd/run.rs mark=edits
what: the viola run start, including a plain run in a terminal it did not open — edits: the run start's window step
@task_file n=3 path=src/cmd/open.rs mark=edits
what: viola open, which spawns its terminal and places its window — edits: the start path's window step
@task_file n=4 path=src/cmd/revive.rs mark=edits
what: viola revive, a start path of a recorded session — edits: the start path's window step
@task_file n=5 path=src/cmd/adopt.rs mark=edits
what: viola adopt, a start path that takes up an instance — edits: the start path's window step
@task_file n=6 path=src/cmd/up.rs mark=edits
what: viola up, which re-opens the fleet and reads each instance's window record (none, unplaced, placed) — edits: its reading of the window record and what it does with each
@task_file n=7 path=src/cmd/console.rs mark=edits
what: viola console, whose o and v keys start instances as children of its own exe — edits: the o and v start paths' window step
@task_file n=8 path=crates/viola-hyprland/src/lib.rs
what: the Hyprland seam, its closed request set of compositor reads and the hyprctl child it runs
@task_file n=9 path=scripts/r4-up.sh mark=edits
what: the R4 up rehearsal script, its read-only after phase over the fakes and its placed count — edits: the after phase's placed field
@task_item n=1 part=needs
The window record (address, workspace, placement, origin) is a never-log floor item: the new window line written by run, revive, adopt and the console's starts stays only in the snapshot and the events log's window line, leaving only through list --json and the MCP list item, never in the process log, diagnostics, stderr or a refusal.
@task_item n=2 part=needs
The wrapper's window step moves or acts on only its own terminal's window; a plain run finding its window on a terminal another launcher opened must still touch no other window and dispatch nothing to a window it does not own.
@task_item n=3 part=needs
Whether run reading the compositor for its own window at start is a new read path is the operator's fork; any compositor read it makes goes through the Hyprland seam's closed request set, under the hyprctl child's deadline, its reply text dropped at the parse.
@task_item n=4 part=needs
A new seam or environment read added to find the run's own window needs its entry in the security log before it lands.
@task_item n=5 part=needs
Recorded window origin authenticates nothing: up reading a recorded workspace or address re-checks it, and the recorded value is data, never a command or a target beyond the session's own window.
@task_item n=6 part=needs
up's restore reads the snapshot and events log only after the strict-modes check of the home tree and before its log opens or it spawns; a replayed or torn window record runs nothing, falls back to the unplaced path, and readers tolerate a torn last line.
@task_item n=7 part=needs
The window and origin fields shown on the board re-parse before they are shown; a workspace value the new code writes must stay inside the closed shape the board and list --json re-parse.
@task_item n=8 part=needs
The run start's hidden window flags, if a new one is passed to place the session, are checked before anything is read, and run's lineage and launch flags keep their check order.
@task_item n=9 part=needs
Only the instance's wrapper writes its snapshot; the window record added by up or the console's starts is written by the started wrapper, not by up or the console.
@task_item n=10 part=needs
What up does when the recorded workspace is gone or the compositor read fails is the operator's fork; whatever is chosen, a failed or unreadable compositor read fails open to the human, never blocks the start, and its error carries no upstream text, path or id.
@task_item n=11 part=needs
The R4 rehearsal script ends only its own processes, runs under a test-owned home, the stand-in compositor and the test-scoped PATH against fake agents only, and reads no real Claude home or viola home; its new placed field is measured red on an unplaced hand-started root before it is written.
@task_item n=12 part=needs
Recorded Hyprland fixtures for any new or reused request keep strings by the recorder's closed allowlist and are scrubbed or refused whole; the recorder moves only its own terminal's window.
@task_item n=13 part=needs
Focus and open's ancestor walk stays in memory; a new lookup of the run's own window by its process ancestry keeps the same rule and raises or moves only a window of the session's ancestry.
@task_standing n=1
convention: every new test start uses its own test home, kept out of git, and removes only the directories it created
home: secret-management
@task_standing n=2
convention: every new or re-recorded fixture is scrubbed, reviewed before commit and under the hygiene walk
home: data-protection
@task_standing n=3
convention: every new test seam lives only under the fake-agent feature and is compiled out of release
home: input-validation
@task_standing n=4
convention: every new log line holds closed words and counts, never a window record value outside the snapshot and events log
home: bootstrap-phases-derive-for-route-setup-project
@task_item n=1 part=not_needed
The MCP tool set, its frame cap and its input schemas: no MCP tool is added or changed; the list item only carries the existing window record.
@task_item n=2 part=not_needed
Channel methods, frames and JSON-RPC error codes (send, answer, wait, last, switch, link, release, pause): the chunk adds no channel method and changes no frame.
@task_item n=3 part=not_needed
Paste text, dialog free text and the control-character sets, and the send and answer refusal words: no typed text path is touched.
@task_item n=4 part=not_needed
Hook payload parsing, hook strict-modes order and hook-decision details: the hook path is not reached.
@task_item n=5 part=not_needed
verify, its stamps, probes, real-CLI residuals and unclean-fixture refusal codes: verify is not run or changed.
@task_item n=6 part=not_needed
Pinned binary placement, re-hash and plugin file rewriting, and the marketplace tree: no pin or plugin change.
@task_item n=7 part=not_needed
Credential stripping from the claude child, hermetic pre-push environment and the live rig's arms: no child environment or live rig is touched.
@task_item n=8 part=not_needed
The trust record and start's trusted-folder skip: workspace placement reaches no folder trust.
@task_item n=9 part=not_needed
Release, signing and attestation rows, the advisory ignore list and the licence allow list: no release stage and no new dependency source is in scope.
