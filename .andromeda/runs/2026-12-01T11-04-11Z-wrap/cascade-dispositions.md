# Cascade dispositions — 2026-12-01-hook-delivery-waits-for-the-append (wrap run 2026-12-01T11-04-11Z-wrap)

## Step 2 — the sweep
The four `rows-land` dry runs (architecture · security-plan · test-plan · obs-plan) each wrote NO pattern file:
`patterns: none: {n} set(s) and retire(s) changed prose alone — no file` (7 · 2 · 3 · 3). The sweep therefore ran on
main's own patterns alone, `cascade-patterns.toml` — the retired claim «every hook.event is an id-less notification,
no reply» (`hookev-notif`), its corr consequence (`hookev-corr-null`), the connect deadline now bounding the reply
(`connect-deadline`) and the SessionEnd direct append only for an unsent frame (`sessend-direct`) — each spanning the
seven masters, the key files, the curation homes, the bases and the leaves. A first firing refused one id over 16
chars (exit 2, `session-end-direct`); renamed `sessend-direct` and re-fired.

Listing `sweep-pass-1.1.txt` (baseline a4c8e4e6): `total (4 patterns) · 25 rows over 8 files` · `per class · new 13/4 ·
standing 7/4 · leaf 5/4 · curation 0/0 · base 0/0`.

- new 13 — amended: this pass's own rows (architecture `decision/timestamp-field-names`, `contract/channel-methods/hook-event`, `contract/hook-tiers/session-end`; security-plan `decision/hook-event-request-behind-ipc-controls`, `contract/wrapper-channel-methods/hook-event`, `contract/hook-decision-detail/deadline` ×2 patterns; test-plan `contract/log-event-corr/channel-request`; obs-plan `contract/hook-decision-detail/deadline` ×2, `contract/corr-by-event/channel`, `contract/diagnostics-line/corr-on-channel-lines` ×2).
- standing 7:
  - architecture `contract/hook-event/notification` (edited) — amended this pass (tx 6312).
  - architecture `decision/hook-connect-deadline` (edited ×3), test-plan `decision/hook-connect-deadline` (edited ×3) — amended this pass.
  - test-plan `decision/session-end-direct-append` (edited), obs-plan `contract/hook-decision-detail/channel-unreachable` (edited) — amended this pass; their first clause (a refused frame takes the direct append) stays true.
  - architecture `contract/wrapper-channel-frames/id-less-frames` — no change: «Only `hook.event` may be id-less» stays true (the async tier still sends it id-less; the server still accepts it).
  - security-plan `decision/client-verifies-server-before-frame` — no change: its rule («before the first frame of any method, notifications included») is unchanged by a request form; its `why` («hook.event notifications carry prompt text…») stays true of the async tier and, the request carrying the same params, of the spine tier's frames too.
- leaf 5 (4 files) — step 3: `.claude/rules/api.md:20`, `.claude/docs/gotchas.md:124`, `.claude/docs/services/viola-channel.md:21` and `:24`, `.claude/docs/tests-summary.md:44`.
- curation 0 · base 0.

## Leaves
`cascade.py leaves` (pass mode, baseline a4c8e4e6; epoch «Epoch 1 — Foundation» open): `total · pass · 14 group(s) · 24 leaves · 512002 B · unmapped 2`. One comparer a group, batch `leaf` (14 of 14 pass). `leaves --apply`: `total · blocks 7 · applied 7`.
- architecture-1 · pass · 4 findings, 4 applied (`viola-channel.md` :21 stale, :24 stale, :26 omission; `conventions.md` :20 stale), 0 by hand, 0 declined.
- architecture-3 · pass · 1 finding applied (`services/viola.md` :33 omission — the SessionEnd direct append only for an unsent frame, the spine wait).
- architecture+security-plan · pass · 1 finding applied (`rules/api.md` :20 stale — hook.event a request for spine/SessionEnd, id-less for the async tier).
- architecture+security-plan+test-plan+obs-plan · pass · 0 findings; one `@leaf_stands` read and agreed: `gotchas.md:124` sits in an entry kept as history (a measurement on the retired Windows build), its consequence still true.
- test-plan-1 · pass · 1 finding applied (`tests-summary.md` :44 omission — the 750 ms now bounds the reply for a spine or SessionEnd hook).
- architecture-2, architecture-4, architecture+test-plan+obs-plan, obs-plan, security-plan-1, security-plan-2, security-plan+obs-plan, test-plan-2, test-plan+obs-plan · pass · 0 findings.
- unmapped `.claude/rules/host-linux.md` (the host leaf — its statements are the host's, no master's: no comparer) · `.claude/rules/testing-src.md` (no provenance header naming a master; it scopes test sources, none of whose statements this pass's rows touch — read by its name, not compared).
