@task_prose part=session
The session proved the claude default unchanged over the agent seam: every claude test, the 29 capability-ledger ids in order and the recorded claude fixtures byte-equal, CI green 7 of 7.
It changed only the test-only live rig (the viola-e2e crate); no product file, no IPC method, socket, env var, schema, config or dependency moved.
The rig's wrapped arms now hand viola run the launch pair (--model haiku) before the dashes through one shared run_pair, where before the live branch alone built it after the dashes, the form viola run refuses (pair_after_dashes, exit 2).
A new live label R3WB (a base start of the R3 arm seeding the kept wake stamp into its own scratch home) ran once by hand against real claude 2.1.333, outside CI, at the operator's cap of 3 base starts; it read the same as the pre-seam R3W, the spare unspent.
The rig's test-only summary gains the closed words handed-model (haiku or none) and handed-effort (none).
Measured: viola verify's typed runs hand their claude children --model haiku with no effort, disproving a plan premise that verify's children hand no model; and the fake agent's start receipt records the parsed --model and --effort words.
@task_file n=1 path=crates/viola-e2e/src/bin/viola-live-rig.rs
what: the live rig binary, the test-only harness run by hand outside CI that drives real claude sessions under named live labels and prints a closed-word summary and a process census
@task_file n=2 path=crates/viola-e2e/src/rig/mod.rs
what: the test-only rig library, its arms, their kept-stamp seeding shapes and the wrapped child argv each arm hands viola run
@task_file n=3 path=crates/viola-e2e/tests/rig_rehearsal.rs
what: the rig rehearsal integration tests, the rig driven against the fake agent in CI and its start receipt read
@task_item n=1 part=touches
A row holding that viola verify is the only writer of the stamps, with an exception for the rig's seeding of the kept wake stamp into its own CC or R3W scratch home: R3WB now seeds the same kept wake stamp into its own scratch home and is unnamed beside R3W.
@task_item n=2 part=touches
Rows on the verify child spawn subjects and verify's lines: verify's typed runs were measured handing their claude children --model haiku with no effort; a row stating or implying verify's children hand no model would be stale (no row is known to say so; subjects and log fields unchanged).
@task_item n=3 part=touches
Rows holding that real-CLI verify never runs in CI and CI verifies against the fake agent only: the one real-claude drive (R3WB) ran by hand outside CI, CI stayed on the fake agent, so the rule holds over the changed rig.
@task_item n=4 part=touches
Rows holding that recorded claude fixtures are scrub-required and are no telemetry source: the claude fixtures were read byte-equal, untouched.
@task_item n=5 part=touches
Rows holding that wrapped claude internals and transcripts are not a contract: the session proved claude 2.1.333's default unchanged by test and one live drive, not by reading claude internals; the model was not read back from the launch line, handed-model is what the rig built.
@task_item n=6 part=touches
Rows on the claude child's start and launch (run process log process-start of claude-child, child settings never logged, start refusals on the run terminal): the rig now respects viola run's refusal of a launch pair after the dashes; the product's start lines, fields and refusal are unchanged.
@task_item n=7 part=touches
Rows holding that CLAUDE values, credentials and secrets are never logged: the live rig copies credentials into its scratch home and its summary reads keys none and credentials removed; nothing new is logged by the product.
@task_item n=8 part=touches
Rows holding that test homes are kept until the gates run and that a re-run is no substitute: no kept test home was removed and nothing was re-run for green.
@task_item n=9 part=touches
Rows banning print macros in product code paths: the rig's new summary words are a test-only print in the viola-e2e crate, outside product code paths.
@task_item n=10 part=touches
Rows on the fake agent and what its receipt records: the fake agent's start receipt records the parsed --model and --effort words; a row holding that the receipt records no argv reads stale for those two keys.
@task_item n=1 part=untouched
The product diagnostics line schema, its fields, event and subject enums, detail codes and corr rules: no product line, field or enum moved.
@task_item n=2 part=untouched
Panic capture, error capture and reporting, and the detail-file line: no product error or panic path changed.
@task_item n=3 part=untouched
PII scrubbing, redaction, allow-lists, secret scan and upload rules: unchanged; no upload or artifact path moved.
@task_item n=4 part=untouched
Span and trace coverage, span attributes and span chains for run, send, wait, wheel, dialog, hook and mcp: no span changed.
@task_item n=5 part=untouched
Metrics, SLO and perf budgets, hook latency budgets and the CI gate thresholds: no threshold, floor or bound moved; CI ran its seven jobs green unchanged.
@task_item n=6 part=untouched
MCP, hook, channel and wheel contracts, exit codes and stderr pairs, log file location, rotation and logging stack: untouched.
