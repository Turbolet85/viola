@task_prose part=chunk
Closes viola-0.2.0 with its done test read over the tree at HEAD: every gate green on Linux, zero unlogged panics across the fleet verbs (open, up, adopt, focus, switch, list) and viola console, relied rows stamped, each of the 37 capabilities verified or deferred.
Builds the code audit's two ranked items, the only code it writes: names (then mends, or states why it cannot be named) the test whose killed viola process leaves a truncated coverage profile, and adds tests over the fake agent for console and up paths no test reads.
Disposes its 20 carries by name (met with evidence, built here as a cheap mend, or a residual for 0.3.0 with its reason), proves v2-28 by one operator-leg entry reading the founder's recorded confirmation, and rules nothing on v2-30 and v2-31.
Makes no live start: no real claude, no live arm of a rig script, no window on the operator's desktop, no mutation run; it stops at P3's end with one block to the operator.
@task_file n=1 path=src/console/mod.rs mark=edits
what: the console component the operator drives by keyboard (viola console), its action paths over the fleet — edits: tests for a permission answered n, a plan answered y, and the busy refusal while an action runs
@task_file n=2 path=src/cmd/up.rs mark=edits
what: the viola up fleet verb, its launch outcomes and refusals — edits: tests for up's not-live outcome and its boot-time-unread refusal
@task_file n=3 path=src/run/wait.rs mark=edits
what: the wait wake condition of the wrapper and its inline unit tests under a test clock — edits: the two older wait tests whose parked waiters on a never-advancing test clock hang once they fail, each waiter given a reachable end (a cheap mend this chunk may carry)
@task_item n=1 part=needs
New console tests over the fake agent: a permission dialog answered n, a plan answered y, and the busy refusal while a console action runs, each verdict read from records (events, receipts), never from the rendered child screen.
@task_item n=2 part=needs
New viola up tests over the fake agent: the not-live outcome and the boot-time-unread refusal, the verb run as a real subprocess under a test-owned home, its output pinned by literals.
@task_item n=3 part=needs
The truncated coverage profile (header corrupt, cut mid-write by the viola product binary): read which test's process it was from the profile's pid against the run's records before changing anything; the likely cause a test ending a viola process by a signal mid-exit, so the rules on killed test children being uninstrumented, child viola processes counted in coverage, per-process report files and cleared environments keeping LLVM_PROFILE_FILE bind the mend.
@task_item n=4 part=needs
The coverage mend may never lower the coverage threshold nor widen the coverage ignore pattern to make the pre-push coverage merge pass.
@task_item n=5 part=needs
Wait tests under an injected test clock: a parked waiter must have a reachable end; tests synchronise on logged events and the clock seam, never on sleeps, retries or real time.
@task_item n=6 part=needs
The intermittent rig rehearsal red (box read empty after x and del) stays open with its cause unread: no retry rule, no loosened settle or entry bound; it is mended only once a red is read and its cause named, else a residual with its reason.
@task_item n=7 part=needs
Test wrappers leave their socket directory's lock sibling behind in the runtime dir; who removes it (the wrapper drop guard, test cleanup) is either a cheap mend or a residual naming the owner.
@task_item n=8 part=needs
viola run --help must name --model and --effort (the one thing a carry done outside the tree still asks of it); the help text is checked as a literal and carries no bold or underline.
@task_item n=9 part=needs
Done test, gates: every gate green on Linux, read from the CI verdict and the local pre-push gate over HEAD, re-read, not re-built; the quality gate's breach kinds (suite failed, missing, skipped, coverage) are what green means.
@task_item n=10 part=needs
Done test, panics: zero unlogged panics across the fleet verbs and the console, the plan saying which entry reads it over which records (panic lines in role logs, caught-panic exit codes).
@task_item n=11 part=needs
Done test, relied rows: the tree's relied rows read against the stamped fixture set as a no-start read with its count stated; stamps come only from verify against the fake agent, and the version gate needs every relied row.
@task_item n=12 part=needs
No live start and no real claude: real claude runs local-only and never in CI, live verify never in CI, and every reading this chunk makes or cites from the fake agent is no proof of real-CLI behaviour.
@task_item n=13 part=needs
v2-28 is proved by reading the founder's recorded confirmation and the recorded R4b reading, never by a new live run: the real fleet re-open is proven only by the gated live reading R4, adopt by R5, the console view and actions by v2-14 and v2-15.
@task_item n=14 part=needs
v2-30 (model and effort at launch) and v2-31 (switch a session's model and effort): each clause mapped to a recorded live reading, a fakes-only reading or none; a live reading that fails or stands unrecorded is a reading, never a verification.
@task_item n=15 part=needs
The carries unmeasured on a real CLI (relied rows on later claude versions, verify's bounded agents read under a stalled host, projects entries in a real config, scheduled-wake and mouse-submitted prompts) default to residuals naming the measurement; no retry or loosened bound, and no test reads the host's claude sessions or the operator's real config.
@task_item n=16 part=needs
The frame verbs number nine (send, wait, last, answer, pause, release, link, unlink, switch); a row or test that counts them must say nine.
@task_standing n=1
convention: every new test is named by the plan's test function naming and kept inline beside its unit where it is a unit test
home: 2-test-strategy
@task_standing n=2
convention: every new test creates its own fresh private home and never touches the host's
home: integration-test-strategy · 5-integration-test-strategy
@task_standing n=3
convention: every new test asserts with literal oracles on the contract, with no sleep synchronisation, no retry and no shared mutable state
home: 11-test-anti-patterns-never-do-these
@task_standing n=4
convention: every new test that starts a wrapper holds it in a drop guard and ties each spawned viola to the test
home: integration-test-strategy
@task_standing n=5
convention: every new test that needs time drives it through the injected clock seam
home: test-data-fixtures · 7-test-data-fixtures
@task_standing n=6
convention: every new end-to-end test runs over the fake agent configured by argv alone, its verdicts from records
home: test-strategy · e2e-test-strategy
@task_item n=1 part=not_needed
MCP server surfaces (tools list, tool results, invalid-params fields, stdin line cap): the chunk adds no MCP tool and no test over MCP.
@task_item n=2 part=not_needed
Wrapper channel JSON-RPC error codes, link and unlink methods and their event records: no channel method changes.
@task_item n=3 part=not_needed
Hook exec entry points, dialog hook decision bodies and the hook performance budgets: no hook path changes.
@task_item n=4 part=not_needed
viola send confirmation, paste framing and send refusal contracts: send is untouched.
@task_item n=5 part=not_needed
revive refusal codes and revive output documents: revive is untouched.
@task_item n=6 part=not_needed
Property, fuzz and fuzz-corpus rows: no parser changes and no fuzz target is added.
@task_item n=7 part=not_needed
Harness boot, status, supervise and session-record contracts: the harness's own commands and documents are not changed.
@task_item n=8 part=not_needed
Secret-scan hit classes and CI artifact names: no artifact or scan rule is added.
@task_item n=9 part=not_needed
Windows and macOS support, a browser suite, a database and outbound HTTP: absences the chunk does not touch.
