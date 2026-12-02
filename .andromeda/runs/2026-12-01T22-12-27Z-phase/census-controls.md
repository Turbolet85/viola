# P5 controls — 2026-12-01-claude-default-proved-unchanged

Clone: a `git clone --shared` of the project at HEAD `06421039b84b35d4bbec0aaffe63930afbccffb8` in the session
scratchpad (`$TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/e305128d-3f1c-4005-bdfc-16a3ef7cf066/scratchpad/clone-census`).
Fired as the entry: `gate.py run --chunk 2026-12-01-claude-default-proved-unchanged --docs-root . --entry 6
--project-root {clone}` (entry 29: `--operator 29`).

## Entry 6 — the seam census (plan rev 6: a multiset, `sort` with duplicates kept)
| id | input | entry 6 | census line |
|---|---|---|---|
| (baseline) | the real tree | green | `anchor 2411 · tree 2473 · gone 0` · deleted 20 |
| `census-plain` | clone, unmodified | green | `anchor 2411 · tree 2473 · gone 0` · deleted 20 |
| `census-rename` | `ledger_rows_are_the_twenty_nine_measured_behaviours_in_order` renamed `ledger_rows_renamed_by_the_control`, uncommitted, in `crates/viola-agent-claude/src/ledger/test_cases_stamps.rs` | red · `contains '· gone 0' ✗` | `gone 1`, the name printed · deleted 21 |
| `census-dup-loss` | one of the two `no_hint_names_release` (`src/human/hints.rs:305`, `tests/cross_exit_causes.rs:187`) renamed `no_hint_names_release_renamed` in `tests/cross_exit_causes.rs`, uncommitted | red · `contains '· gone 0' ✗` | `gone 1`, `no_hint_names_release` printed · deleted 21 |

Rev 5's form (`sort -u`) read `anchor 2399 · tree 2461` (unique names); under it `census-dup-loss` would read
`gone 0`, since the name still stands once. The 12 names the anchor holds more than once (`uniq -d` over the anchor's
lines; the first three `fault_names_each_closed_code_and_a_clean_document_none`, `no_hint_names_release`,
`request_refuses_an_unverified_server_inside_its_dispatch_span`) are the difference 2411 − 2399.

## Entry 29 — the preservation guard
| id | input | reading |
|---|---|---|
| (the real tree, the tool fired bare) | as it stands | `guard: clean` (changed 0; its own `control: plan · serves · allow` each fired on a synthetic positive) |
| `guard-rename` | the same rename as `census-rename` | red · `last line 'guard: clean' ✗`, `guard: outside 1 files` |

## Entries 16 and 28 — `target/live-rig/` outside `claude-default/` byte-equal
Typed (they are `round` and `operator` entries, never fired before the go; the control differs from the entries by the
output path alone, under `/usr/bin/bash -o pipefail -c`):
| id | input | reading |
|---|---|---|
| `rig-hash-before` | the before form into the scratchpad | exit 0 · 382 lines (every file under `target/live-rig/` but `claude-default/`) |
| `rig-equal-pass` | the after form against that file | exit 0, no output |
| `rig-equal-fail` | the after form against a copy whose first hash was altered | exit 1, the one line named (`target/live-rig/104770-1794900238/frames.ndjson`) |
