# Measured reading — the operator's real viola home's ledger stamps (counts only)

Read 2026-12-01 (UTC) by the phase orchestrator of `2026-12-01-claude-default-proved-unchanged`, read-only, from
`~/.viola/ledger/stamps.json`, its `data.versions` member. Only each version's row count, its verdict-word counts and
its `verified_at` were read; no other value was kept.

| CLI version | rows | verdicts | verified_at |
|---|---|---|---|
| 2.1.328 | 24 | 23 pass · 1 absent | 2026-11-19T06:55:02.100Z |
| 2.1.330 | 29 | 28 pass · 1 absent | 2026-11-22T21:24:28.199Z |
| 2.1.331 | 29 | 28 pass · 1 absent | 2026-11-24T18:38:56.426Z |
| 2.1.332 | 29 | 28 pass · 1 absent | 2026-11-27T18:17:36.324Z |
| 2.1.333 | 29 | 28 pass · 1 absent | 2026-12-01T13:02:23.452Z |

The stamp records no viola build. The 2.1.330–2.1.332 entries predate the seam's first commit (the
`2026-11-30-agent-adapter-seam` chunk, after `9cebcc926`, 2026-11-30T21:12Z), so they were written by a pre-seam
build. The 2.1.333 entry (2026-12-01T13:02Z) postdates the seam: by its date it was written by a post-seam product
build, not this tree's.
