@task_prose part=chunk
A verification entry over the fleet console as built (viola console) and over the fleet starts (viola open, viola up, viola revive): it re-measures the built console against SC 2.1.1, 2.1.2, 1.4.1, 2.4.7 and 3.2.4 and the clauses keyboard-only reach, no trap, states by word, no spinner, fleet starts keep the TUI boundary.
It builds only tests that witness what the console already does, driven under its own pseudo-terminal with a test-owned home, the test-scoped PATH and fake agents only; no product change to the console (a new key, mode, label, line or a busy indicator is an operator fork, not built).
It extends R4b's after phase in its rehearsal form only: R4b-1 reads each live instance's two newest session-start lines in its own events log and needs at least one live parent edge, printing words only; R4b-2 reads the names under the home's instances/ against the board's live names and reads red on a name not live.
It re-reads the rehearsal's cited hand-control line and re-reads the start verbs' code for what they write to the operator's terminal; R4b's live arm stays un-fired.
@task_file n=1 path=scripts/r4-up.sh mark=edits
what: the R4 rehearsal script, the R4b after-phase check of live instances against the board — edits: the after phase in its rehearsal form (session-start pair read, parent-edge requirement, gone read from instances/) and its rehearsal's stand-ins
@task_file n=2 path=.andromeda/cache/chunks/2026-11-28-the-fleet-on-the-founder-s-host/evidence/must-pass.md mark=re-reads
what: the rehearsal's hand control line for R4b (r4 green phase=after live=2 placed=2/2 order=parents-first gone=0), re-verified present
@task_file n=3 path=src/cmd/console.rs mark=re-reads
what: the console verb's dispatch, read back to measure every key, mode and exit of the built console against the criteria
@task_file n=4 path=src/human/console.rs mark=re-reads
what: the console's frame, key line, prompts and board rendering, read back to measure labels, the selected-row mark, the 80x24 floor frame and what is drawn while a child action runs
@task_item n=1 part=needs
The console's diagnostics: the console role's diagnostics file and the additive console-action, console-key and console-frame fields its lines carry, as a PTY-driven test of key reach and mode exits reads them back.
@task_item n=2 part=needs
Typed keys never in telemetry: a test that drives every console key and reads the console's lines may assert key and action codes only, never the typed bytes, and its fixtures carry no typed text.
@task_item n=3 part=needs
Console output streams: the console's stdout is its frame; a test witnessing the frame, the words for every state and the selected-row mark reads that stream and no log line drawn on the terminal.
@task_item n=4 part=needs
Console actions have no span of their own and the console emits no telemetry from screen content; witnessing tests assert on product words and diagnostics codes, never on span output or screen-derived telemetry.
@task_item n=5 part=needs
Panic outcome by role for the console: a key sequence the trap measurement drives that ends the console must leave no panic line; the console's panic outcome is the bound the tests read.
@task_item n=6 part=needs
No spinner: what the console draws while a child action runs up to the 53.5 s bound, read against the rows on console agents-probe log volume and the ban on a log line per heartbeat tick, so a busy state is witnessed without a per-tick line.
@task_item n=7 part=needs
Fleet starts keep the TUI boundary: the rows that say what open, up and revive write to the operator's terminal — short-lived verbs use stderr for humans, the cli unable and hint refusal pair, stdout by role for cli, run silent on the terminal and run terminal output — read against those verbs' code.
@task_item n=8 part=needs
The fleet starts' process-log files: the CLI process-log file for viola open, viola up and the viola revive start arm, and the exit 1 detail from viola up, as the start measurement reads them under the test-owned home.
@task_item n=9 part=needs
R4b-1 reads each live instance's two newest session-start lines from its own events log (the same id, the newer after this boot) and prints words only: never an id's characters, a session id or a path in its output.
@task_item n=10 part=needs
R4b-1's green needs at least one live parent edge among the live instances; parent and role names stay confined to product surfaces and are not echoed into any log or report line R4b writes.
@task_item n=11 part=needs
R4b-2 reads gone from the names under the home's instances/ against the board's live names, reads red on a name not live, and states which names (released or gone before the reboot) count against green; it reads nothing of the real home.
@task_item n=12 part=needs
R4b's reads of the event stream and the board go through the product's own readers or the event line shape as written; a replayed snapshot is read as unreachable and a torn line is never healed by the reader.
@task_item n=13 part=needs
Every test start lives under a test-owned home under the integration-test root with the test-scoped PATH and the fake agent only; no real claude, no live arm, nothing read of the real ~/.claude or ~/.viola.
@task_item n=14 part=needs
The watch on the pre-push coverage merge refusing a truncated fake-agent profile: a new PTY test that kills a fake agent must not leave a truncated profile behind; its writer and killing case stay unnamed until found.
@task_item n=15 part=needs
New tests wait on a log or frame condition, never on a sleep, and their verdicts are machine-asserted by exit code.
@task_standing n=1
convention: each new integration or PTY test runs under a home inside the one integration-test root, kept until the gate steps run
home: 9-ci-integration · ci-integration
@task_standing n=2
convention: each line a new test's processes emit is schema-checked against the diagnostics line schema, and the zero-panics gate reads its home
home: 9-ci-integration · ci-integration
@task_standing n=3
convention: each new test drives the fake agent only; real-CLI verify never runs in CI
home: 4-span-trace-coverage · span-trace-coverage
@task_standing n=4
convention: each new test waits on a condition, never a sleep, and asserts its verdict by exit code
home: 10-slo-invariants-telemetry-budgets · slo-invariants-telemetry-budgets
@task_standing n=5
convention: each new fixture or test input is synthetic, carries no real home content, and no content-bearing value reaches a home-level file
home: 8-pii-scrubbing-compliance · pii-scrubbing-compliance
@task_item n=1 part=not_needed
The viola-mcp stdio server tools, its stdin frame limits and its isError results: the chunk drives no MCP server.
@task_item n=2 part=not_needed
The hook performance budgets and the perf job (spine and session-end hook budgets, hyperfine max sample, the benchmark home): the chunk changes no hook and adds no benchmark.
@task_item n=3 part=not_needed
The span attribute and span chain contracts of viola run start, confirmed send, wait and last, and the wheel: the chunk changes no instrumented path and asserts on no span.
@task_item n=4 part=not_needed
The future error reporter rows (opt-in, transport, egress entry, NEVER-log floor) and the OTel resource, SpanProcessor and exporter designs: nothing here adopts a reporter or an exporter.
@task_item n=5 part=not_needed
viola verify and plugin install exit codes, stdout step and summary lines and spawn subjects, and the capability ledger: the chunk runs no verify and no plugin install.
@task_item n=6 part=not_needed
The channel JSON-RPC error codes, request params and the from_trust and srv_conn channel line fields: the chunk adds no channel method and no channel line.
@task_item n=7 part=not_needed
Metric derivation rows (counters, gauges, histograms, quantiles, closed-enum grouping): the chunk derives no metric.
@task_item n=8 part=not_needed
config.json known keys, dialog_hold_s and diagnostics_level: the chunk reads or changes no configuration key.
