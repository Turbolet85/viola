@row_set n=1 row=contract/run-start-events/order cell=promise seen=5 detector=none
value: The events log reads wheel with cause start, then lineage with source wrapper, then launch with source wrapper, then, for a start under --origin or one that read its window, one window line with source wrapper, then the agent's session-start with source hook.
basis: fct-x2lj3is2
because: A start with no window step now appends one window line after launch when its read found a window, so the order holds a window line for a start that read its window too.
@row_set n=2 row=decision/harness-scoped-path cell=rule seen=1 fact=F3 detector=D-tests-obs-harness
value: The fake agent is copied as the session's claude and as its stand-in hyprctl, mode absent, with the recorded Hyprland set copied best-effort, and its dir put first on a PATH passed per child, never set on the harness process.
basis: fct-vf3apmpz
because: The harness session bin now holds a stand-in compositor beside claude, so a harness start reads nothing from the host's compositor, with readiness lines 1 to 4 unchanged.
@row_set n=3 row=decision/test-viola-drops-session-vars cell=except seen=1 fact=F8 detector=none
value: A test of a start's origin word reads the runner's inherited VIOLA_NAME where its spawn keeps the environment: agent under a wrapped session, cli in CI.
basis: fct-nb4rmo43
because: A start now takes its origin word from a parsed own VIOLA_NAME, and a test spawn that keeps the environment reads the runner's, so the drop rule has this named exception.
@row_set n=4 row=decision/fresh-home-per-test cell=except seen=2 detector=none
value: The chaos feed panic test alone boots outside the scans; the stand-in compositor is one directory shared by every root test under the Cargo target tmp dir.
basis: fct-vf3apmpz
because: The root test support now puts one shared stand-in compositor directory under CARGO_TARGET_TMPDIR first on every child PATH, so not everything a test uses is its own.
@row_add n=1 row=decision/no-test-start-reaches-host-compositor area=mocking-stubbing-discipline fact=F1 detector=D-tests-coverage
name: Test starts never reach the host's compositor
rule: No test start reaches the host's compositor: every test PATH builder and every test spawn that sets no PATH puts a stand-in hyprctl first on PATH.
why: A spawn that sets no PATH inherits the runner's, which reaches the host's hyprctl, and every start now reads its window.
guard: inherited_path_builders_plant_a_stand_in_compositor
except: A live rig start keeps the host's compositor.
basis: fct-vf3apmpz
because: Every start now makes one compositor read, so the chunk put a stand-in hyprctl first on every test PATH and the rule that tests never reach the host's compositor must stand as a row.
@row_add n=2 row=decision/inherited-path-reads-census area=integration-test-strategy fact=F2 detector=D-tests-coverage
name: Census of inherited-PATH reads
rule: Every inherited-PATH read under the root tests, the member crates' tests and the e2e crate's sources is a row of one closed census list naming its planting line or its reason; a new unlisted read fails the census.
why: A sweep keyed on one spelling misses spawns that inherit the runner's PATH, so each read is held by name.
guard: inherited_path_builders_plant_a_stand_in_compositor
basis: fct-vf3apmpz
because: The chunk added a closed census of every PATH read so no new builder can reach the host's compositor unseen, a gate future test code must respect.
@row_add n=3 row=decision/rig-rehearsal-stand-in-compositor area=6-e2e-test-strategy fact=F4 detector=none
name: Live rig rehearsals take a stand-in compositor
rule: The live rig's rehearsal children take a stand-in compositor first on PATH; a live start keeps the host's.
basis: fct-vf3apmpz
because: The rig's rehearsed environment now plants a stand-in compositor first on PATH while its live arm keeps the host's, a rule every later rig arm must keep.
@row_add n=4 row=decision/unit-start-read-seam-in-code area=mocking-stubbing-discipline fact=F5 detector=none
name: Unit-tier start kept off host tools by a seam in code
rule: An in-process product start in a unit test is kept off the host's tools by a start-read seam set in code on the launch, never by an env var, flag or feature.
why: An in-process start inherits the runner's PATH, so a subprocess the start spawns reaches the host's tools from the unit tier too.
basis: fct-syr2dkqc
because: The chunk keeps the in-process span unit case off the host's hyprctl through a function set on the launch, a choice later unit starts must follow.
@row_add n=5 row=decision/stand-in-move-fixture-per-workspace area=test-data-fixtures fact=F6 detector=none
name: One move fixture per workspace a case can ask
rule: A stand-in compositor reply set carries one move fixture per workspace a case can be asked to move to.
why: The fake's terminal mode lists every window on workspace 2, so a start-read record asks a move to 2 that reads unreachable with no fixture for it.
basis: fct-ni5ppifi
because: The R4b rehearsal read placed=2/3 until a workspace-2 move fixture was planted, so a reply set must hold a fixture for each workspace a case moves to.
@row_none n=1 fact=F7 type=4
what: The R4b rehearsal's placed denominator is the verdict rule of one script; the script holds it and no master row names the rule.
