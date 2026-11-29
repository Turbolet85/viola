@row_set n=1 row=contract/wrapper-event-appends/window cell=promise seen=2 detector=none
value: The wrapper appends one `window` line with `source: wrapper` after the `launch` line, only when started under --origin or when a start's read found its window, and again after a switch's `launch` line when the snapshot holds a window; it is log-only and never wakes `wait`.
basis: fct-x2lj3is2
because: A start with no window step now appends one window line after launch when its read found a window, so the row's «only when started under --origin» is false.
@row_set n=2 row=contract/instance-snapshot/window cell=promise seen=1 detector=none
value: `window` is `{address?, workspace?, placement, origin}`, the wrapper's window record, omitted when absent; a replay rebuilds it from the log, the last `window` line after the last `launch` line winning and a later `launch` line clearing it; a start reading no window keeps a real snapshot's record.
basis: fct-xov63nif
because: A start whose read finds nothing now keeps a real recovered snapshot's window record and a replayed or absent snapshot gives none, which the row does not say.
@row_set n=3 row=contract/viola-cli-arguments/revive-origin cell=promise seen=1 detector=none
value: viola revive --origin <cli|agent> is a hidden flag, conflicting with --list and with no --place: under it the revive places its window on the workspace a real snapshot recorded, else none; without it there is no window step and the revive records, unplaced, the window its start reads.
basis: fct-xov63nif
because: A revive without --origin now reaches the start's one window read and records the window it finds, so «no window step» alone no longer tells what a flag-less revive does.
@row_add n=1 row=decision/start-reads-own-window area=established-decisions fact=F1 detector=D-leaf-figures
name: Start reads its own window, read-only
rule: A start with no window step makes one read-only clients read after the trust record and before the first snapshot, takes the window of the nearest ancestor pid within the compiled ANCESTRY bound, records it unplaced and moves nothing; nothing re-reads it before the next start.
basis: fct-xbdwxd5j
because: Run, revive and adopt now record the window their start read finds without moving it, a standing decision no row of the area holds; the ancestry bound is named by its constant, not its figure.
@row_add n=2 row=decision/test-children-find-stand-in-compositor area=occupied-resources fact=F2 detector=none
name: Test children find a stand-in compositor first
rule: Every test child that inherits PATH finds a stand-in compositor first, so no test start reaches the host's hyprctl; every test PATH reader is a row of a closed census list naming its planting or its reason.
guard: inherited_path_builders_plant_a_stand_in_compositor
basis: fct-vf3apmpz
because: The chunk puts a stand-in compositor first on every inherited test PATH and holds every PATH reader in a closed census, a test rule no row of the area states.
