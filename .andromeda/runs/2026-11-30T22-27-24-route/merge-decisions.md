# Merge decisions — viola-0.3.0 route (Phase 3)

security Rewrite seam (deny, tokio ban) · adjusted · merged with tests' sync-crates / fake-agent rewrite, both cited
security Rewrite launch strip (identity floor always) · adjusted · merged with obs's names-only rewrite, shortened
security Rewrite model word (closed grammar, argv element) · adjusted · «closed model grammar»; the argv crossing is named widening 3
security Rewrite generic send (validated both sides) · adjusted · «validated text pasted»
security Rewrite generic tail (off logs and errors) · adjusted · merged with obs's never-logged rewrite as «never logged»
security Rewrite emit (MAX_FRAME, re-validated, fuzz) · adjusted · merged with tests' proptest / fuzz / perf rewrite
security Rewrite emitted session (closed shape) · applied
security Rewrite emitted dialogs (unverified-CLI gate per adapter) · deferred · a non-Claude adapter has no verify stamp: gating its answers on one makes emitted dialogs unanswerable, not gating is a widening of security-plan's stamp rule — P4
security Rewrite agy profile (closed-shape id, one argv element) · adjusted · «as one argument»; «never a shell» is the standing direct-spawn rule
security Rewrite agy shim (absolute viola path) · applied
security Rewrite board (kind re-parses) · applied · merged with design / a11y board rewrites
design Rewrite board (kind in --json and MCP, captions unchanged unless ratified) · deferred · v3-16 (intent F-05) asks the kind on the human table and console, which changes the ratified caption set — P4, the operator's word on the caption change
design Rewrite generic send (unconfirmable readback) · applied · shortened to «`unconfirmable` readback»
design Rewrite emit (hidden verb, no --help row) · applied · emit is a plugin- and shim-run verb like `hook`
design Rewrite generic start (open's allowlist and usage) · adjusted · «open's allowlist updated»; named widening 2
design Rewrite revive and up (new closed word and pair) · applied
design Rewrite agent selection (run silent, no human launch line) · adjusted · the draft's «launch line» meant the events log's launch line, not human output: re-worded «snapshot and events log»; no new human line
tests Insert harness boot per adapter · adjusted · placed after the diagnostics schema in Foundation; extends the delivered harness (0.1.0 2026-09-29-verify-stamped-test-homes-and-harness), not a re-bootstrap
tests Insert mixed-fleet E2E over fakes · applied · Epoch 6 head
tests Reorder fake agy stand-in before profile · adjusted · the stand-in named in the `agy` profile chunk itself; the shim chunk keeps the shim suite
tests Rewrite generic start (fake on test PATH) · adjusted · the fake stand-in program is named once, in the harness-boot chunk
tests Rewrite emit (proptest, fuzz, perf) · adjusted · merged with security's emit rewrite
tests Rewrite generic tail (stripper proptest and fuzz) · applied
tests Rewrite agy shim (recorded scrubbed fixtures, drift suite) · adjusted · «scrubbed fixtures, drift and shim suites»
tests Rewrite live loop (standing rig, rehearsal in CI) · applied
tests Rewrite seam (sync list, fake-agent) · adjusted · merged with security's seam rewrite
obs Insert diagnostics schema for adapters · applied · Foundation, ahead of the first adapter line; extends the delivered diagnostics plane (0.1.0 2026-09-24-diagnostics-plane)
obs Rewrite launch strip (names only) · adjusted · merged with security's
obs Rewrite generic start (handle-read pair, no cli_version claim) · adjusted · «no Claude version claim»
obs Rewrite generic tail (never logged) · adjusted · merged with security's
obs Rewrite emit (hook obs contract, perf gate) · adjusted · «hook's fail-open and perf contract»
obs Rewrite emitted dialogs (codes-only lines) · applied
obs Rewrite agy shim (homes under the scanned root) · rejected · the standing rule already binds every test home (obs-plan §9); restating it per chunk adds no route content
obs Rewrite done-check (zero budgets across adapters) · applied
a11y Insert fleet a11y verification · adjusted · titled «Mixed-fleet a11y verification»: 0.2.0's 2026-11-28-fleet-a11y-verification is complete; this one covers the generic and agy surfaces
a11y Rewrite generic start (zero viola bytes, terminal events keep the wheel) · adjusted · «zero viola bytes» kept; the wheel rule stands for every wrapped child and is asserted in the a11y verification chunk
a11y Rewrite generic send (settle on the driver) · applied · «driver-side settle»
a11y Rewrite generic tail (C0/C1 escaped) · adjusted · «controls escaped»
a11y Rewrite emit (--help group row) · rejected · conflicts with design's hidden-verb rewrite; a hidden verb is not a served verb, so a11y-plan cli-help/served-verbs-only holds
a11y Rewrite board (printed word, captions re-pinned, 80x24) · adjusted · merged into the board line; the caption change deferred with design's — P4

a11y Insert + tests Insert (E2E, a11y verification) · adjusted · the two Epoch 6 inserts merged into one «Mixed-fleet E2E and a11y over fakes» line: the a11y validator's own reason places the cases inside the existing coverage suite, and 20 chunks stood 25 % over the Phase 0 estimate

Counts: 40 suggestions · applied 13 · adjusted 23 · rejected 2 · deferred 2. Chunk count 16 → 19 (three net Inserts), within ±20 % of the Phase 0 estimate.
