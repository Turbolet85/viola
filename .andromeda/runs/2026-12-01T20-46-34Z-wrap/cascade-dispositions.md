# Cascade dispositions — 2026-12-01-harness-boot-per-adapter (wrap 2026-12-01T20-46-34Z-wrap)

## Step 2 — the sweep
- Pattern files: none. Every `rows-land` dry run of this pass printed `patterns: none: {n} set(s) and retire(s) changed
  prose alone — no file; step 3's leaves read each changed row's delta` (architecture ×4 calls, security-plan ×2,
  obs-plan ×2, test-plan ×2), and the a11y-plan call `patterns: none — the call sets and retires no row`. No pass
  sweep fired: no file holds a pattern; step 3's leaves read each changed row's delta.
- The amended claim's own phrasing, swept by hand across the four masters that state hook delivery (architecture,
  security-plan, test-plan, obs-plan), `rec.py find --regex 'always writes|always written|frame is written|bounds
  only|only the reply|per blocked send|blocked send|whatever the deadline'`: 17 hits in 14 rows (architecture 6/5 · security-plan 5/5 · test-plan 2/2 · obs-plan 4/2, the four calls' own lines).
  - stale, amended this pass (Q2, inputs#I7): architecture decision/hook-connect-deadline (dec-xegmuwzp, ×2) ·
    obs-plan contract/hook-decision-detail/deadline (ctr-nlg2f72t, ×3).
  - no change, the new text of this pass: architecture decision/hook-frame-send-bound (its new `why`, «one blocked send»).
  - no change, another fact sharing the words («no frame is written» of a refusal, «bounds only the writer side» of
    rmcp): architecture decision/mcp-stdin-bound-in-own-reader, decision/snapshots-read-through-replay,
    contract/cli-exit-codes/21 · security-plan contract/server-verify-refusal/cli-exit,
    contract/socket-dir-refusal/cli-human, contract/socket-dir-refusal/cli-json, decision/replayed-snapshot-inert,
    decision/verify-server-before-frame · test-plan decision/socket-dir-checked-before-any-frame,
    contract/mcp-tools/invalid-params · obs-plan contract/channel-response/internal-error — 11.
- Curation homes on the claim: `.claude/rules/api.md` `## Session Additions` 2026-12-01 («Name such a bound per blocked
  send; a total bound on a write needs a deadline of its own») — routed to P3 as an in-place extension (the cascade
  never edits it).
- Judgment bases: none hit (the P1 pre-pass sweep's `base 0/0`).

## Leaves
`cascade.py leaves --run-dir … --marker … --add .claude/rules/verification-harness.md --add
.claude/docs/services/viola-channel.md --add .claude/docs/services/viola.md`: `epoch · «Epoch 1 — Foundation» ·
markerless 1 · gated 0 · open` · `total · pass · 14 group(s) · 24 leaves · 514183 B · unmapped 2`.
- Mode: pass, every group (architecture-1…4, architecture+security-plan, architecture+security-plan+test-plan+obs-plan,
  architecture+test-plan+obs-plan, security-plan-1, security-plan-2, security-plan+obs-plan, test-plan-1, test-plan-2,
  test-plan+obs-plan, obs-plan); one comparer each, batch `leaf`, 14 of 14 pass.
- Findings 13 · applied 13 · by hand 0 · declined 0 (`cascade.py leaves --apply …`: `total · blocks 13 · applied 13`):
  architecture-1 2 (conventions.md:54 · services/viola-channel.md:26) · architecture-3 1 (services/viola.md:33) ·
  architecture+test-plan+obs-plan 2 (commands.md:28, :34) · test-plan-1 4 (tests-summary.md:16, :18, :21, :44) ·
  test-plan-2 4 (rules/verification-harness.md:28 ×4, the expected amendment's `--agent` boot step among them);
  every other group 0.
- Unmapped: `.claude/rules/host-linux.md` (host — the host's own recipes, no source states them; no comparer) ·
  `.claude/rules/testing-src.md` (pointers into testing.md alone, no statement of a master; no comparer).
- Binds (step 2): test-plan §3's new harness rows (`contract/harness-boot/agent`, `contract/session-json/agent`)
  change no log field; obs-plan's new `contract/hook-line-order/channel-response` adds no field and renames none —
  test-plan §3 ↔ obs-plan §6 stand consistent.
