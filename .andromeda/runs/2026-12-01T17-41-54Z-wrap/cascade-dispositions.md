# Cascade dispositions — 2026-12-01-diagnostics-schema-for-adapters (wrap 2026-12-01T17-41-54Z-wrap)

## Step 2 — the sweep
Pattern files: the `rows-land` dry runs of this pass wrote none — each said `patterns: none: {n} set(s) and retire(s)
changed prose alone — no file` (architecture 8, security-plan 1, test-plan 1, obs-plan 5, obs-plan main 1); main's own
`cascade-patterns.toml` holds four patterns over all seven masters (the retired wording and mechanism of the amended
rows): `m-unwritten` (the struck «no hook arm writes …» clause), `m-own-thread` (the dialog request's own thread),
`m-write-deadline` (the deadline bounding the write or the whole exchange), `m-paste-parser` (the paste-text parser
listed in the schema).

`cascade.py sweep --patterns-file cascade-patterns.toml`, baseline `e5f2f668`, part `sweep-pass-1.1.txt`:
`total (4 patterns) · 5 rows over 5 files` · `per class · new 1/1 · standing 2/2 · leaf 2/2 · curation 0/0 · base 0/0`.
- `m-unwritten` — 0 rows (control fired at obs-plan.md:682): the struck clause stands nowhere else.
- `layout-templates.md:246` · `m-own-thread` · dec-i7gvt7gx — no change: the console reads the board on a thread of its
  own, a true claim of another subject sharing the phrase.
- `security-plan.md:630` · `m-write-deadline` · ctr-srq5epmu (edited) — re-derived: the amended row itself; «request,
  gets no reply» still true (a request that went out with no reply), its new clause states the always-written frame.
- `obs-plan.md:685` · `m-paste-parser` · ctr-3x2zihss (new) — amended: the row's new wording («no paste-text parser
  standing in the diagnostics schema»).
- `.claude/docs/services/viola.md:33` · `m-write-deadline` · leaf — step 3 (the hook «sends `hook.event` as a request»).
- `.claude/docs/tests-summary.md:44` · `m-write-deadline` · leaf — step 3 (the deadline «bounds both the connect and the
  wait»).
No curation or base row: nothing routed to P3 or the playbook channel.

## Leaves
`cascade.py leaves` (pass mode, baseline `e5f2f668`): `total · pass · 14 group(s) · 24 leaves · 513373 B · unmapped 2`;
epoch `«Epoch 1 — Foundation» · markerless 2 · gated 0 · open`.
- architecture-1 · pass · 1 finding · applied 1 (`.claude/docs/services/viola-channel.md:26`, omission: the 500 ms send bound, the frame always written once connected) · by hand 0 · declined 0
- architecture-2 · pass · 0 findings
- architecture-3 · pass · 1 finding · applied 1 (`.claude/docs/services/viola.md:33`, omission: the swept line — the hook writes `hook.event` once connected, the deadline bounding the reply alone) · by hand 0 · declined 0
- architecture-4 · pass · 0 findings
- architecture+security-plan · pass · 0 findings
- architecture+security-plan+test-plan+obs-plan · pass · 0 findings
- architecture+test-plan+obs-plan · pass · 0 findings
- obs-plan · pass · 0 findings
- security-plan-1 · pass · 0 findings
- security-plan-2 · pass · 0 findings
- security-plan+obs-plan · pass · 0 findings
- test-plan-1 · pass · 1 finding · applied 1 (`.claude/docs/tests-summary.md:44`, omission: the swept line — the deadline bounds the connect and the reply wait, not the frame's write) · by hand 0 · declined 0
- test-plan-2 · pass · 0 findings
- test-plan+obs-plan · pass · 1 finding · applied 1 (`.claude/rules/observability.md:25`, omission: the schema's four enums held to the literals, a word entering only with its emitter) · by hand 0 · declined 0
- unmapped `.claude/rules/host-linux.md` (host) — no source states its lines: no comparer's, no step-3 edit.
- unmapped `.claude/rules/testing-src.md` — its provenance names none of this pass's amended rows; no change.
`cascade.py leaves --apply … --only …`: `total · blocks 4 · applied 4` — each leaf written and read back.
