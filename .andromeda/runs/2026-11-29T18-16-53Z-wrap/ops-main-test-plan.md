@row_add n=1 row=decision/no-test-start-reaches-host-compositor area=mocking-stubbing-discipline fact=F1 detector=D-tests-coverage
name: Test starts never reach the host's compositor
rule: No test start reaches the host's compositor: every test PATH builder and every test spawn that sets no PATH puts a stand-in hyprctl first on PATH.
why: A spawn that sets no PATH inherits the runner's, which reaches the host's hyprctl, and every start now reads its window.
guard: inherited_path_builders_plant_a_stand_in_compositor
except: A live rig start keeps the host's compositor.
state: provisional
basis: fct-vf3apmpz
because: Every start now makes one compositor read, so the chunk put a stand-in hyprctl first on every test PATH; the rule rests on the overseer's directive (inputs#I1 item 5), a delegate's word, so it stands provisional.
@row_add n=2 row=decision/inherited-path-reads-census area=integration-test-strategy fact=F2 detector=D-tests-coverage
name: Census of inherited-PATH reads
rule: Every inherited-PATH read under the root tests, the member crates' tests and the e2e crate's sources is a row of one closed census list naming its planting line or its reason; a new unlisted read fails the census.
why: A sweep keyed on one spelling misses spawns that inherit the runner's PATH, so each read is held by name.
guard: inherited_path_builders_plant_a_stand_in_compositor
state: provisional
basis: fct-vf3apmpz
because: The chunk added a closed census of every PATH read so no new builder can reach the host's compositor unseen; it rests on the overseer's directive (inputs#I1 item 5), a delegate's word, so it stands provisional.
@row_add n=3 row=decision/rig-rehearsal-stand-in-compositor area=6-e2e-test-strategy fact=F4 detector=none
name: Live rig rehearsals take a stand-in compositor
rule: The live rig's rehearsal children take a stand-in compositor first on PATH; a live start keeps the host's.
state: provisional
basis: fct-vf3apmpz
because: The rig's rehearsed environment now plants a stand-in compositor first on PATH while its live arm keeps the host's; it rests on the overseer's directive (inputs#I1 item 5), a delegate's word, so it stands provisional.
