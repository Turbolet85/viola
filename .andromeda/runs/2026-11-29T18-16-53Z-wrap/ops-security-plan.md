@row_add n=1 row=decision/start-ancestor-walk-in-memory area=data-protection fact=F1 detector=none
name: Start's ancestor walk held in memory
rule: A wrapper start's own-window lookup walks at most 8 ancestor pids up from its own process, held in memory only and never recorded.
why: A boundary widening of what a wrapper start reads, held to reading only.
basis: fct-xov63nif
because: The chunk adds a third ancestor walk, the start's, beside open's and focus's, and the plan names it as a new row of its own beside them (fct-tz5uhpbr).
@row_add n=2 row=decision/start-reads-own-window-only area=authentication-authorization fact=F2 detector=none
name: A start with no window step only reads its own window
rule: A start with no window step reads its own terminal's window by one clients request alone, the window of the nearest pid of the wrapper's ancestry, takes no window outside that ancestry and moves no window.
why: A boundary widening of what a start reads, held to reading only.
guard: window_read_asks_clients_alone; window_read_takes_no_window_outside_its_ancestry
basis: fct-ibne5t2p
because: A plain run, a hand revive and adopt now read their own window at start, and the window-step row is already near its rule bound, so the read-only start read stands as its own row beside it.
@row_add n=3 row=decision/tests-never-reach-host-compositor area=secret-management fact=F3 detector=none
name: No test start reaches the host's compositor
rule: No test start reaches the host's compositor: every test builder that inherits PATH puts a stand-in compositor first on it, held by a census over a closed list of PATH readers, each naming its planting line or its reason.
guard: inherited_path_builders_plant_a_stand_in_compositor
basis: fct-vf3apmpz
because: Starts now spawn a compositor read, so the chunk binds every inheriting test builder to a stand-in and holds it with a new census, a rule future tests must keep.
