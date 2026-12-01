# Tests validation — route draft

## Insert
- Between `Launch profile per adapter` and `Claude default proved unchanged`: **"Harness boot per adapter — `--agent` on harness boot, readiness and status per adapter kind, unstamped generic sessions, fake stand-in program on session PATH"** (epoch: `Epoch 1`)
  Reason: Per test-plan §Test Harness Contract, boot readiness requires a hook session-start line and a `claude-child` process-start, and boot defaults to claude instances (contract/boot-readiness/events, contract/harness-boot/default-instances), so a generic or agy instance cannot be booted, which breaks the rule that every feature chunk must be runnable through the harness before it is built.
- Between `Revive and up per adapter` and `Live Overseer to visible agy loop`: **"Mixed-fleet E2E over fakes — overseer driving generic and agy instances through outer PTY and rmcp client, every surface asserted, CI-run"** (epoch: `Epoch 6`)
  Reason: Per test-plan §6 E2E Test Strategy, every critical path needs a fake-agent E2E in CI (decision/e2e-over-fake-agent, decision/every-surface-asserted), and a live drive is never proof (decision/fake-agent-not-proof-of-real-cli).

## Reorder
- Move the fake `agy` stand-in and its suite from `` `agy` hook shim `` to before `` `agy` declarative profile ``
  Reason: Per test-plan §8 Mocking & Stubbing Discipline, real external programs are replaced by fake-agent stand-ins on a test-scoped PATH (decision/fakes-for-external-services, decision/tests-never-read-host-sessions), and v3-13's start, resume and session-start readiness cannot be tested without one.

## Rewrite
- `Generic worker start`: "no Claude flag or stamp (v3-07)" → "no Claude flag or stamp; fake agent standing as the generic program on a test-scoped PATH (v3-07)"
  Reason: Per test-plan §8 (decision/fakes-for-external-services, decision/external-processes-real-stubs), the generic bridge needs a real stub program to test against, and the draft names none.
- `` `viola emit` lifecycle kinds ``: "closed per-kind schema on bounded stdin" → "closed per-kind schema on bounded stdin; emit stdin parser under proptest and a fuzz target with corpus; emit timed in a perf row"
  Reason: Per test-plan §2 Test Strategy and §10 Quality Gates, each new parser joins proptest and gets a fuzz target as it lands (decision/fuzz-weekly-and-corpus-gate, decision/property-tests-on-parsers), and hook-path deadlines are perf-gated (decision/performance-budget-tests-for-hook-deadlines).
- `Generic output tail`: "bounded escape-stripped output since the last send, no screen model" → "bounded escape-stripped output since the last send, no screen model; escape stripper under proptest and fuzz"
  Reason: Per test-plan §2 (decision/property-and-fuzz-layer), escape stripping is a parser surface over untrusted child bytes and needs property and fuzz coverage under the Comprehensive tier.
- `` `agy` hook shim ``: "fake-agent and shim suite in CI" → "recorded, scrubbed agy hook fixtures per version under the hygiene walk; byte-for-byte fake-agent drift contract suite and shim suite in CI"
  Reason: Per test-plan §7 Test Data & Fixtures, fixtures are recorded locally, scrubbed, schema- and hygiene-checked, and the fake agent is held to them byte for byte (decision/fixtures-walked-for-hygiene, decision/fake-agent-matches-verify-fixtures).
- `Live Overseer to visible agy loop`: "the operator's live cap (v3-15)" → "through the standing live rig, its rehearsal over fakes in CI, live start under the operator's cap (v3-15)"
  Reason: Per test-plan §6 (decision/standing-live-rig, decision/real-claude-local-only), live rounds reuse the one committed rig, its rehearsals run in CI and its live arm refuses under CI.
- `Agent adapter seam`: "Claude its first adapter" → "Claude its first adapter; any new member on the sync-crates list and declaring fake-agent"
  Reason: Per test-plan §9 CI Integration, a crate joins the sync-crates check when it is created (decision/sync-crates-compile-without-features) and every mutated member must declare fake-agent (decision/members-declare-fake-agent-feature), or the CI lint and mutation runs fail.
