@task_prose part=session
The session proved the claude default unchanged over the seam: the unit, integration and e2e suites green, the 29 ledger ids and the recorded claude fixtures byte-equal, CI green 7 of 7, the seam census gone 0.
It mended the test-only live rig: every wrapped arm now hands viola run the launch pair --model haiku before the dashes, from one shared run_pair, never after them, which viola run refuses.
It added the live label R3WB, a base start of the R3 arm that seeds the kept wake stamp into its own scratch home, and drove it once live on claude 2.1.333 as the third base start, with the spare left unspent.
The rig summary gained two closed words, handed-model (haiku or none) and handed-effort (none); the r3w rehearsal now asserts the handed words on the fake agent's receipt start line, and its control holds.
It measured that the fake agent's receipt start line records the parsed --model and --effort words, and that viola verify's typed runs hand their children --model haiku with no effort.
No product file, schema, IPC surface, CI workflow or harness command changed; nothing was retired.
@task_file n=1 path=crates/viola-e2e/src/bin/viola-live-rig.rs
what: the standing committed live rig's binary: its usage and labels, the plan of each live label, and the live branch's child arguments
@task_file n=2 path=crates/viola-e2e/src/rig/mod.rs
what: the live rig's library in the test-only E2E crate: its arms, the kept-stamp labels and their stamp shapes, the wrapped child's argv handed to viola run, and the rig's closed summary words
@task_file n=3 path=crates/viola-e2e/tests/rig_rehearsal.rs
what: the live rig rehearsals over the fake agent, including the r3w rehearsal whose witness reads the handed model and effort words from the receipt
@task_item n=1 part=touches
decision/child-argv-read-from-proc: its why says the fake agent's start receipt records no argv. That is now stale for two keys, because the receipt's start line records the parsed --model and --effort words, and a rig witness reads them.
@task_item n=2 part=touches
contract/fake-agent-receipt/start: the start line's content now has a reader that relies on it. The r3w rehearsal asserts the model and effort pair on it (haiku with medium effort), so any row that lists the start line's keys should name model and effort.
@task_item n=3 part=touches
decision/stamps-written-only-by-verify, decision/stamps-only-from-verify and decision/verify-sole-stamp-writer: any exception that names the rig seeding its own CC or R3W scratch home now also covers R3WB, which seeds the same kept wake stamp into its own scratch home.
@task_item n=4 part=touches
decision/standing-live-rig: the one standing live rig took a new label, R3WB, and a new rule that every wrapped arm hands viola run the launch pair from one shared place, before the dashes.
@task_item n=5 part=touches
decision/live-rig-reads-compiled-shapes and decision/live-rig-hint-cell-reading: the rig's summary is a set of closed words, and it now has two more, handed-model and handed-effort.
@task_item n=6 part=touches
decision/window-raise-proven-live: the gated live reading R3 now has a base-start label, R3WB, on the same R3 arm. It read wake fired, wake-origin harness and wheel-after-fire kept.
@task_item n=7 part=touches
decision/live-failing-reading-not-verification: the earlier live R3W read red before any session began, because of the rig's own argv. That reading is recorded as read, never as verification.
@task_item n=8 part=touches
decision/real-claude-local-only, decision/real-claude-never-in-ci and decision/live-verify-never-in-ci: the one real claude drive (R3WB) ran locally under the operator's cap. CI ran only the fake agent.
@task_item n=9 part=touches
decision/fake-agent-not-proof-of-real-cli: the claude default was proved on the real CLI by a live stamp and one live wrapped drive. The fake-agent suites were not taken as that proof.
@task_item n=10 part=touches
decision/fired-wake-keeps-wheel and decision/injected-turn-keeps-wheel: R3WB's live reading confirmed a fired harness wake with the wheel kept after the fire.
@task_item n=11 part=touches
decision/bounded-remove-the-guard-witness and decision/control-edit-still-compiles: the r3w rehearsal was red with the pair after the dashes and green with it before them. Its pair-before-dashes control reads holds.
@task_item n=12 part=touches
decision/rig-rehearsal-stand-in-compositor and decision/kr-seams-rehearse-only: the live rig rehearsals changed. The r3w rehearsal now asserts the handed words on the receipt, and a unit case checks that only the wrapped arms hand the pair.
@task_item n=13 part=touches
decision/test-function-naming: a rig rehearsal named for 26 rows asserts 29 of 29. The name is carried to the route as stale and was not renamed in this session.
@task_item n=14 part=touches
decision/single-test-only-crate and decision/test-only-e2e-crate: the whole change stayed inside the test-only E2E crate and touched no product crate.
@task_item n=15 part=touches
contract/viola-run-start rows and the viola run usage: the rig now respects viola run's refusal of the launch pair after the dashes (exit 2). Rows that describe how a test or rig hands viola run its model words are affected indirectly.
@task_item n=16 part=touches
decision/harness-cli-version-matches-fake and decision/fixtures-per-cli-version: the live proof is of claude 2.1.333, by the operator's word, while PATH's claude reads 2.1.334. The recorded claude fixtures stayed byte-equal.
@task_item n=17 part=touches
decision/live-rig-clean-start and decision/live-rig-root-outside-repositories: R3WB ran in its own scratch home, which was absent afterwards. Credentials were removed, and the census read 0 with no changed-by-rig.
@task_fact n=1 slug=e2e-test-strategy
fact: The live rig's wrapped arms (R2, R3B, R3, CX, SF, AV) hand viola run the launch pair --model haiku before the dashes, from one shared place, with no effort; MB and every unwrapped arm hand no pair.
@task_fact n=2 slug=e2e-test-strategy
fact: The live rig's summary reports handed-model (haiku or none) and handed-effort (none) as closed words, giving what the rig built, not what the launch line read back.
@task_fact n=3 slug=test-data-fixtures
fact: The fake agent's receipt start line records the parsed --model and --effort words, and a test may assert them; it records no other argv.
@task_fact n=4 slug=7-test-data-fixtures
fact: R3WB, a base start of the R3 arm, seeds the kept wake stamp into its own scratch home; it sits beside CC and R3W as the rig's exception to stamps being written only by verify.
@task_fact n=5 slug=e2e-test-strategy
fact: viola verify's typed runs hand their children --model haiku with no effort, so a witness that tells a rig-wrapped child from a verify child keys on a non-null effort, not on the model.
@task_item n=1 part=untouched
The channel, JSON-RPC, MCP, CLI exit-code, send, wait, answer, release, list and revive contracts: no product surface changed.
@task_item n=2 part=untouched
Hook rows (deadlines, fail-open, decision bodies, impostor checks): no hook code or deadline moved.
@task_item n=3 part=untouched
Harness contract rows (agent-run status, boot, cleanup, gate, pre-push, secret-scan, schema-check, run document): no harness command or document changed.
@task_item n=4 part=untouched
CI integration rows (workflows, SHA pins, artifacts, cargo-deny, MSRV, toolchain): no workflow or CI configuration changed.
@task_item n=5 part=untouched
Quality-gate thresholds (coverage floors, perf budgets, mutation gate and thresholds): no threshold, floor or budget moved, and no mutation run happened.
@task_item n=6 part=untouched
Log format, corr and process log line rows, and diagnostics schema rows: no log line or schema changed.
@task_item n=7 part=untouched
Recorded claude fixture and verify ledger rows: the fixtures are byte-equal and the 29 ledger ids are unchanged.
@task_item n=8 part=untouched
Mocking and stubbing discipline, and the anti-pattern rows: no new mock, sleep, retry or shared state was introduced.
