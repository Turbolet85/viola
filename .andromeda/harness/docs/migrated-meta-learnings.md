# Migrated Pipeline Meta-Learnings

Extracted from v3 root guide `USER:session-learnings` during v3 -> v4 migration.
These items describe pipeline/harness behavior rather than product invariants.

- A tool call refused with no verdict by the permission classifier is a transient outage, not a gate to route around: fill the wait with read-only work and retry the same call. Extended 2026-11-29: a refusal WITH a verdict is not routed around either — no scratch clone, no hand run of the refused act; the step is reported not done with the refusal as its reason, and its fail side stands on what was measured before.
- A master, a key file or a leaf names a working-route entry by its title, never by a bare route line number: the number goes stale at every insertion ahead of the entry, and the citation sweep reads no bare number.
