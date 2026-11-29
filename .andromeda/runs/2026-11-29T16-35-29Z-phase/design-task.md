@task_prose part=chunk
Every instance records the workspace its window lives on in its record however it was started: open, a plain run in a terminal another launcher opened, revive, adopt, up, and the fleet console's o and v actions. Today a plain run writes no window line.
viola up after a reboot brings each instance back to that recorded workspace, a hand-started root included, rather than re-opening it where up was typed and recording placement unplaced.
The R4b rehearsal's read-only after phase over the fakes gains the hand-started root's placement as a field it can FAIL on, so placed reads n/n only when that root came back to its workspace.
The phase claims no capability: v2-12 and v2-28 stay gated by the fleet-on-the-founder's-host record, whose frozen block keeps its words.
@task_file n=1 path=src/run/mod.rs mark=edits
what: the viola run start, the wrapper that launches the child in the terminal it was started in — edits: its window step, which today writes lineage and launch and no window line
@task_file n=2 path=src/run/window.rs mark=edits
what: the wrapper's window step, which writes the window line (address, workspace, placement word, origin) from a compositor read — edits: the read a run start makes to find its own window
@task_file n=3 path=src/run/snapshot.rs mark=edits
what: the instance snapshot, holding the window record (address, workspace, placement, origin) — edits: the window record a plain run start fills
@task_file n=4 path=src/cmd/open.rs mark=edits
what: the viola open verb, which starts an instance in a new terminal window and records its window and placement — edits: its window step
@task_file n=5 path=src/cmd/up.rs mark=edits
what: the viola up verb, which brings the fleet back after a reboot and reads each instance's window record (none, unplaced, placed) — edits: what it does with each window record, and where it re-opens a hand-started root
@task_file n=6 path=src/cmd/revive.rs mark=edits
what: the viola revive verb, which restarts a logged session — edits: its window step
@task_file n=7 path=src/cmd/adopt.rs mark=edits
what: the viola adopt verb, which wraps an already-started session — edits: its window step
@task_file n=8 path=src/cmd/console.rs mark=edits
what: the fleet console, whose o and v actions start instances by running the CLI verbs — edits: the o and v start paths' window step
@task_file n=9 path=crates/viola-hyprland/src/lib.rs mark=edits
what: the Hyprland seam, its closed request set to the compositor — edits: the request set, only if a run start finding its own window adds a request rather than reusing one open or up already makes
@task_file n=10 path=fixtures/hyprland/0.56.2/Clients.recorded-1.json mark=re-reads
what: the Hyprland seam's recorded fixture of the client-list reply that the window read is checked against
@task_file n=11 path=scripts/r4-up.sh mark=edits
what: the R4b rehearsal over the fakes, its read-only after phase and its placed=p/w count — edits: the after phase's placed field, which gains the hand-started root's placement as a FAIL cause
@task_item n=1 part=needs
The placement word a start path writes on the window line (placed, unplaced, window-unseen, unreachable, refused, unsupported, malformed, oversize): which word a plain run start, revive, adopt and the console's o and v record, and from what read.
@task_item n=2 part=needs
The origin word on the window record (cli or agent) for each start path, a plain run in a host launcher's terminal among them.
@task_item n=3 part=needs
viola up's handling of each window record state (none, unplaced, placed): a recorded workspace is where the instance is brought back to, a hand-started root included; what up does when that workspace no longer exists or the compositor read fails is the operator's fork.
@task_item n=4 part=needs
viola up's output and outcome words (live, would-open, not-live and the rest, the --dry-run form, the line order) for an instance brought back to its recorded workspace.
@task_item n=5 part=needs
A plain viola run prints nothing while wrapped: a new window read at a run start adds no line to the run's own output, its refusals or its automatic-verify line.
@task_item n=6 part=needs
The window record is a never-log floor item: workspace, address and placement stay only in the snapshot and the events log's window line, and leave only through list --json and the MCP list item; no new log line, stderr line or hint carries them.
@task_item n=7 part=needs
The Hyprland seam's closed request set and its recorded fixtures: a run start reading the compositor for its own window either reuses a request open or up already makes or adds one to the closed set with a recorded fixture; whether run may read the compositor at start is the operator's fork.
@task_item n=8 part=needs
Which workspace is the session's own when the human moved its window after start (the start-time read or a later one) — the operator's fork, written at P3 end; the record follows whichever answer he gives.
@task_item n=9 part=needs
The R4b rehearsal's placed=p/w count reads n/n only for a fleet whose hand-started root came back to its workspace, and its FAIL side on a hand-started root is measured at P3 in the tree's own rehearsal form over the fakes before it enters the plan.
@task_item n=10 part=needs
Every test start runs under a test-owned home, the stand-in compositor and a test-scoped PATH, against fake agents only; no test reads the operator's real home, opens, moves or closes a real window, or dispatches to the real compositor.
@task_item n=11 part=needs
The fleet console's o and v act by running the CLI verbs, so their window record comes from the verb's own window step, not a console-side write.
@task_item n=12 part=needs
viola list's board and its --json document carry the window record as they do today; a new window line from a plain run start reaches list --json and the MCP list item through the same record.
@task_item n=13 part=needs
Start refusals show no path or pid, and errors and hints carry no internals: a failed compositor read at a run start or at up yields a fixed placement word, never a raw reply or socket path.
@task_item n=14 part=needs
viola focus reads the window record a start path writes, so its exit-1 codes (window-not-found and the compositor faults) read the same placement words a plain run start now writes.
@task_standing n=1
convention: each new or extended test of a CLI verb's output keeps stdout for data and stderr for messages, ASCII-only, no colour off a terminal, no spinner
home: surface-cli
@task_standing n=2
convention: each new self-check is designed from the product's domain and passes the squint and swap tests the plan names
home: self-validation-protocol
@task_item n=1 part=not_needed
Brand identity rows on strips, the readback box, cocked arrival holders and send readback: the chunk changes no strip, readback or send.
@task_item n=2 part=not_needed
Colour palette, typography, spacing, iconography and depth rows: the chunk adds no styled or rendered output.
@task_item n=3 part=not_needed
The web surface and rendered-page absences: viola has no web surface.
@task_item n=4 part=not_needed
viola send, wait, last, answer, pause, release, link, unlink and verify output and refusal contracts: none of these verbs is reached.
@task_item n=5 part=not_needed
Peer reply screening, wrapper fault --json detail and wrapper socket rows: the chunk changes no peer protocol or socket.
@task_item n=6 part=not_needed
Exit 21 causes, strict-modes refusals and fixed refusal pairs: the chunk adds no refusal and no exit code.
@task_item n=7 part=not_needed
Fleet console keys and view rows (selection, gone row, captions, editing line): the console's view and keys stay as they are.
@task_item n=8 part=not_needed
The help output's verb groups and the command names register: no verb is added or renamed.
