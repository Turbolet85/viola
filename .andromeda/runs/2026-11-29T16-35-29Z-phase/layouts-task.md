@task_prose part=chunk
Every instance's record carries the workspace its window lives on, however it was started: viola open, a plain viola run in a terminal someone else opened, viola revive, viola adopt, viola up, and the console's o and v; today a plain viola run writes no window line.
viola up after a reboot brings each instance back to its recorded workspace, a root hand-started by a plain viola run included, instead of re-opening it where up was typed with placement unplaced.
The R4b rehearsal over the fakes gains the hand-started root's placement as a field it can FAIL on, so placed reads n/n only when that root came back to its workspace.
It claims no capability: v2-12 and v2-28 stay claimed and gated by the fleet-on-the-founder's-host entry, whose frozen block keeps its old words.
@task_file n=1 path=src/run/window.rs mark=edits
what: the run start's window step, which writes the instance's window line (address, workspace, placement, origin) — edits: the window step of a plain viola run start
@task_file n=2 path=src/run/launch.rs mark=edits
what: the viola run start, the wrapper's launch of claude and the lineage and launch lines it writes — edits: the run start's window step
@task_file n=3 path=src/cmd/open.rs mark=edits
what: viola open, the start that opens a terminal window on a workspace and records its window line — edits: the window step
@task_file n=4 path=src/cmd/up.rs mark=edits
what: viola up, which re-opens the fleet after a reboot and reads each instance's window record (none, unplaced, placed) — edits: its reading of the window record and the re-open onto the recorded workspace
@task_file n=5 path=src/cmd/revive.rs mark=edits
what: viola revive, the start that brings a logged session back and its window placement — edits: the window step
@task_file n=6 path=src/cmd/adopt.rs mark=edits
what: viola adopt, the start that adopts a session under a name — edits: the window step
@task_file n=7 path=src/cmd/console.rs mark=edits
what: the terminal fleet console, its o and v keys that open an instance's window — edits: the o and v window step
@task_file n=8 path=src/run/snapshot.rs
what: the instance snapshot that holds the window record (address, workspace, placement, origin)
@task_file n=9 path=scripts/r4-up.sh mark=edits
what: the R4b rehearsal of up over the fakes and its placed=<p>/<w> count — edits: the after phase's placed field, gaining the hand-started root's placement as a FAIL field
@task_item n=1 part=needs
The window record every start writes: which start writes a window line, from what read, with what placement word (placed or unplaced); a plain viola run start must now write one.
@task_item n=2 part=needs
viola up's handling of each window record state (none, unplaced, placed): it re-opens an instance on its recorded workspace, a hand-started root included.
@task_item n=3 part=needs
The viola run start (viola run name -- claude) and its passed start output, now that it records its window's workspace.
@task_item n=4 part=needs
The viola up verb ([NAME...], --dry-run, --json) and what its output and --json document say of each instance's placement.
@task_item n=5 part=needs
viola revive's window placement row and viola open's start: both keep recording their window line as the new run path joins them.
@task_item n=6 part=needs
viola adopt's start and the console's o and v keys: each records the workspace of the window it opens or adopts.
@task_item n=7 part=needs
The window record leaves the product only through viola list --json and the MCP list item: whatever field the record gains is carried there and nowhere else, never in a human line or a hint.
@task_item n=8 part=needs
The viola list --json document and the MCP list tool as the only outward carriers of the window record's workspace and placement.
@task_item n=9 part=needs
Hints never quote text or name paths: any hint up or run prints about a placement names the next verb, never a workspace address or a file.
@task_item n=10 part=needs
Words carry every state: a placement shown to a human is a word (placed, unplaced), never colour alone, in plain and uncoloured modes too.
@task_item n=11 part=needs
Results on stdout and the rest on stderr: any new placement line from up or run follows the split and the --json one-document mode.
@task_item n=12 part=needs
The R4b rehearsal's placed=<p>/<w> count over the fakes, which must be able to read red on a hand-started root that came back elsewhere.
@task_item n=13 part=needs
Every test start runs under a test-owned home, the stand-in compositor and a test-scoped PATH, against fake agents only; nothing reads the operator's real home or touches a real window.
@task_item n=14 part=needs
The Hyprland seam's closed request set and recorded fixtures: a run start finding its own window either reuses a request open and up already make or adds one to that closed set with its fixture.
@task_item n=15 part=needs
Targets are wrapped names and a ViolaName is never case-transformed: up's NAME arguments and the recorded instance names it restores keep their exact form.
@task_standing n=1
convention: every new or changed human output line of a verb is a contract in its own right, its words fixed and carrying every state, results on stdout and the rest on stderr
home: surface-cli
@task_standing n=2
convention: every --json field a verb gains stays inside its one typed document, with the same field under every verb that reports it
home: surface-cli
@task_item n=1 part=not_needed
The web surface: viola renders no page, and this chunk adds none.
@task_item n=2 part=not_needed
viola send, its refusals, readback mirror and send output rows: no prompt text is sent by this chunk.
@task_item n=3 part=not_needed
viola wait, viola last and viola answer output rows: turn and dialog reporting is not touched.
@task_item n=4 part=not_needed
viola link and unlink output rows: the link graph is not changed by placement.
@task_item n=5 part=not_needed
viola verify output and refusals: the CLI version check is not touched.
@task_item n=6 part=not_needed
viola plugin install rows: the plugin install path is not touched.
@task_item n=7 part=not_needed
Wheel and handoff verb output (pause, release) and viola switch output: model and wheel changes are not touched.
@task_item n=8 part=not_needed
CLI token rendering rows (colours, spacing, radius, motion): no new styled element is drawn.
@task_item n=9 part=not_needed
The viola list human board rows (columns, tree, truncation, LINKS block, stale rows): the board shows no workspace.
@task_item n=10 part=not_needed
Console frame-floor, key-line and redraw rows: the console's drawing is not changed, only what its o and v keys record.
