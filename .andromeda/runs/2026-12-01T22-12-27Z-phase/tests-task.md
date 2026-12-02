@task_prose part=chunk
A proof, not a feature: with the default adapter claude behind the agent adapter seam Epoch 1 built, every existing claude behaviour reads as it did before the seam (capability v3-03); no product behaviour changes.
It re-runs the whole pre-existing claude test suite and compares it to a recorded reading of before the seam (anchor commit 9cebcc926, the viola-0.2.0 close c3b6223b9).
It re-reads every relied capability-ledger row of the claude adapter and re-replays the recorded verify fixture sets per CLI version the fake agent serves.
It re-asserts the viola verify stamp the unverified-CLI version gate reads for the CLI version a drive runs on.
It adds only the tests or gates a comparison needs (a census or parity check of pre-seam against current), rehearses the live rig's claude arms under the fake agent, and leaves one live wrapped claude drive at the operator's cap as a named operator step.
@task_file n=1 path=fixtures/claude mark=re-reads
what: the recorded verify fixture sets per CLI version that the fake agent replays byte for byte, every set replayed against the relied ledger rows
@task_item n=1 part=needs
The restructure invariant: with claude as the default adapter behind the seam, its surfaces run, hook, revive, up, adopt, verify and MCP, the ledger with its relied rows, the stamps and the version gate keep what they did before the seam, held by the pre-existing claude test suite, which the chunk re-runs green.
@task_item n=2 part=needs
Each of the four clauses (tests, relied ledger rows, stamps, one live drive) is compared against a recorded reading of before the seam; a clause with no recorded before is said so and never claimed green.
@task_item n=3 part=needs
Every relied capability-ledger row of the claude adapter has its verify probe and reads green as before; the version gate needs every relied row to pass before a CLI version is treated as verified.
@task_item n=4 part=needs
Every committed CLI-version fixture set is replayed by the fake agent and held byte for byte to its recording; the fixture sets end at 2.1.328 while the host's claude is 2.1.333.
@task_item n=5 part=needs
Stamps are written only by viola verify, in tests only by a verify against the fake agent; a CLI version with no stamp degrades to the unverified-CLI behaviour (send only, no decision bodies), which a live drive on 2.1.333 meets unless a live verify stamps it first.
@task_item n=6 part=needs
New fixtures, if a live verify records any, are recorded only when no ledger row fails, scrubbed of home paths, usernames and real prompt text, and checked against the tolerant fixture schema.
@task_item n=7 part=needs
The real claude CLI is tested locally only, never in CI; a fake-agent run is no proof of real-CLI behaviour, and a live reading is recorded as read, never as verification.
@task_item n=8 part=needs
The one live drive drives a wrapped claude through the tree's own build, never the pinned release product; its count of live starts, binary, read events, keys typed by which rig, stop rule, homes and red-start meaning are the operator's to fix, and nothing live starts in this phase.
@task_item n=9 part=needs
The live rig's claude arms are rehearsed under the fake agent up to their capped step before any live step: rehearse-only seams, one standing committed live rig, a rig root outside every repository and a start clean of the firing session's environment.
@task_item n=10 part=needs
A comparison test or gate the chunk adds (census or parity of the pre-seam and the current reading) asserts on the contract with literal oracles, never on fixture internals or the child's rendered screen, and never counts a skip as a pass.
@task_item n=11 part=needs
Tests that boot the default agent through the harness take the claude adapter and the one default CLI version shared by the harness and the fake agent, with stamps made by fake-agent replay.
@task_item n=12 part=needs
Live verify and the local-live suite run only on the dev host and refuse in CI; a live verify needed to stamp 2.1.333 costs live starts counted against the operator's cap.
@task_item n=13 part=needs
As the last entry of Epoch 1 the chunk stands at the epoch boundary where the mutation gate is read; no mutation run starts in this phase.
@task_item n=14 part=needs
Every non-live gate (tests, lint, coverage, harness gate) is green before the first live step, and the CI verdict on the chunk is read through gh.
@task_standing n=1
convention: every new test follows the test function naming rule and lives in the layer its binary prefix selects
home: 2-test-strategy · test-strategy
@task_standing n=2
convention: every new test creates and owns its own private home under the e2e home root, never reads the host's claude sessions, and runs viola with inherited session variables dropped
home: test-data-bootstrap
@task_standing n=3
convention: every new test is free of sleeps, retries, shared mutable state and process-wide env mutation, and asserts with literal oracles
home: 11-test-anti-patterns-never-do-these
@task_standing n=4
convention: every new test runs over the fake agent in CI, the real claude CLI only behind the local-live runner seam
home: 2-test-strategy · test-strategy
@task_standing n=5
convention: every new CI test job ends in the harness gate, its artifacts uploaded only after the secret scan
home: 9-ci-integration · ci-integration
@task_standing n=6
convention: every new fixture is synthetic or scrubbed, passes the fixture hygiene walk and carries no real prompt or user data
home: 7-test-data-fixtures · test-data-fixtures
@task_item n=1 part=not_needed
Fuzz targets, fuzz corpora and nightly fuzzing: the chunk adds no parser and no fuzz target.
@task_item n=2 part=not_needed
Chaos tests and fault-injection sources: the chunk injects no fault into self-healing state.
@task_item n=3 part=not_needed
Windows and macOS support, a browser suite, a database, outbound HTTP and a deploy stage: none exists or is added.
@task_item n=4 part=not_needed
The console view and actions and the window raise, placement and re-open live readings: the chunk's one live drive is a wrapped claude, not the console or window fleet.
@task_item n=5 part=not_needed
The MCP fixture tap and its scrub refusal codes: the chunk records no MCP exchange.
