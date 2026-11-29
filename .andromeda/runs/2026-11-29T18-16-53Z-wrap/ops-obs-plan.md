@row_set n=1 row=contract/run-start-events/window-line cell=promise seen=1 detector=D-obs-instrumentation
value: A start made under --origin, or a start with no window step whose read found its window, writes one window line {address, workspace, placement, origin} with source wrapper after its launch line; a start whose read found nothing writes none.
basis: fct-x2lj3is2 (Schema / config: a start with no window step appends one window line after launch when its read found a window, none when it read nothing)
because: A start with no window step now writes the window line when its own read finds its window, so the row's «under --origin» alone is incomplete.
@row_set n=2 row=decision/window-line-untraced cell=rule seen=3 detector=D-obs-instrumentation
value: The window line a start under --origin, or a start that read its window, writes after its launch line, and a switch writes again after its own launch line, is log-only product audit data: it wakes no wait, opens no span and is never copied into a process-log line.
basis: fct-x2lj3is2 (Schema / config: the existing-kind window line after launch on a start whose read found a window)
because: The window line is now written by a start that read its own window as well as under --origin, and the untraced rule must cover that writer.
@row_add n=1 row=decision/start-window-read-confined area=pii-scrubbing-compliance fact=F1 detector=D-obs-pii
name: Start window read confined to product records
rule: A start's own-window read records its window address and workspace only in the snapshot and the events log; no process-log line or span carries an address, pid or workspace, and the ancestry chain of at most 8 pids it matches against is held in memory and never written.
basis: fct-tsy7vbw6 (Coverage: PII, no address, pid or workspace on a process-log line) · fct-xov63nif (the chain held in memory only, ANCESTRY 8) · fct-ibne5t2p (puts nothing on a process-log line)
because: The chunk adds a start read of compositor data tied to the host's pids, and its confinement to the product records is a PII control no standing row states.
@row_add n=2 row=decision/test-spawns-stand-in-compositor area=ci-integration fact=F3 detector=none
name: Test spawns put a stand-in compositor first
rule: No test or harness start reaches the host's compositor: every test spawn that inherits PATH puts a stand-in compositor first on it, and a closed census of the PATH readers fails on any reader it does not list.
guard: inherited_path_builders_plant_a_stand_in_compositor
basis: fct-vf3apmpz (Harness / gate surface: stand-in first on PATH, the closed PATH_READERS census) · fct-g4jctgxc (no test start reaches the host's compositor)
because: A start now reads the compositor on every run, so test isolation from the host's compositor became a held rule with its own census, which no row of the area states.
@row_add n=3 row=contract/run-start-spans/start-read-window area=span-trace-coverage fact=F2 detector=D-obs-instrumentation
boundary: viola run start spans
item: run.window on a start with no window step
promise: A start with no window step whose hyprctl resolves opens run.window after the trust step, before state.snapshot_write, around its one compositor clients read, bounded by the seam's one read deadline and never polled; a start with no resolved hyprctl opens none.
basis: fct-xov63nif (Symbols / APIs: read_own_window, ONE Request::Clients read inside a run.window span; start_window, no hyprctl spawns nothing) · fct-xbdwxd5j (the seam's per-read deadline, no poll)
because: The start's own compositor read now opens run.window outside --origin, and the standing span chain cannot take that writer within its bound, so it stands as a row of its own.
