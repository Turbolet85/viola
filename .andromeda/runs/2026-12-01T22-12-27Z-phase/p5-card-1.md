# P5 review card 1 — «Claude default proved unchanged» (`2026-12-01-claude-default-proved-unchanged`)

Plan: `doc:2026-12-01-claude-default-proved-unchanged/plan` rev 5, its render at
`.andromeda/cache/docs/2026-12-01-claude-default-proved-unchanged/plan.md` (open it in an editor). No plan stands in the
chunk's folder; writing in that file changes no record until a `put`; `python -X utf8
~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-claude-default-proved-unchanged` is a diff of
the chunk's records.

**landed tx:** `landed 2026-12-01-claude-default-proved-unchanged/plan rev 5 · 1 new · 1 revised · 0 retired · 71 kept · tx 6554`

## Goal
Prove with no product change that the default adapter reads as before the seam (anchor `9cebcc926`), clause by
clause: tests, relied rows, a live stamp of the tree's build on `claude` 2.1.333, one live wrapped drive under it. The
four ruled differences are admitted by name (inputs#I3 Q2). The chunk writes no tracked file: the 29-id guard it
needs already stands unchanged since the anchor (`ledger_rows_are_the_twenty_nine_measured_behaviours_in_order`).

## Validation
- Mechanical: fence parses (32 entries) · planlint 0 hits · round pre-flight `DRY-RUN`, legs 3, exit 0 · inputs 3,
  unchanged 2, n/a 1 · scope lists parsed · output paths ignored (`git check-ignore`, both 0) · the whole set re-run
  after every plan edit (rev 3 → 4 → 5).
- Baselines (check 4 (9)): entries 3 · 4 · 5 · 6 · 7 · 8 green (769 · diff empty, 0 untracked · 64 · census gone 0 ·
  48 · 137 tests), `new = true` on each. Entries 1–2 and 9–11 seen green at the last wrap.
- Rows read by search (rows files about 680 KB, past 250 000 B): the 11 rows the plan cites each found in its rows file.
- Validation-1: aligned with the scope (rev 4, premises closed) and the working entry.
- Host reach 11(b): the WS / R3W round of `2026-11-19-a-fired-scheduled-wake-keeps-the-wheel` reused; its report and
  evidence record no harm (every census 0).

## Controls (ids ≤ 16 chars; each edit still compiles — a renamed test fn)
| id | entry | input | reading |
|---|---|---|---|
| `census-rename` | 6 | clone, `ledger_rows_are_the_twenty_nine_measured_behaviours_in_order` renamed, uncommitted | red · `gone 1`, the name printed |
| `census-plain` | 6 | clone, unmodified | green · `anchor 2399 · tree 2461 · gone 0` |
| `guard-rename` | 29 | the same rename | red · `guard: outside 1 files` |
Recorded in `.andromeda/runs/2026-12-01T22-12-27Z-phase/census-controls.md`.

## Must-fail reading per acceptance entry
- Clause 1 — the census (6): a pre-seam name gone → `gone ≥ 1`, red (`census-rename`); the layers (9–11): any red test →
  no `"ok":true`; CI (32): any failed check → `verdict: red`.
- Clause 2 — entry 3: a row added, dropped, renamed or reordered fails the 29-id guard; entry 4: a fixture byte changed
  → `git diff --quiet` exit 1, or an untracked file → last line ≥ 1; entry 5: a relied row other than pass → red.
- Clause 3 — entry 21: `pass-count` other than `29/29`, `failing` other than `none`, `verify-exit` other than 0.
- Clause 4 — entry 24: `session-start` unseen, a reply not `ok`, `send-1-wakes` 0 or null, `wake-origin: human`,
  `wheel-after-fire` not `kept`.
- Security — entry 28: the real stamps file's hash moved → `cmp` exit 1; a `changed-by-rig` word on any start; more
  starts than the cap → the rig's own `cap` refusal.
- Preservation — entry 29, none outside this list (the list is empty): any change under `src crates schemas plugin
  fixtures scripts tests fuzz Cargo.toml Cargo.lock rust-toolchain.toml deny.toml .github` from base `06421039` → red
  (`guard-rename`).

## The live round — item · live starts · rig · what it records
| item | live starts | rig | what it records |
|---|---|---|---|
| 12–13 CLI version, install path and PATH | 0 (`--version` only) | — | `2.1.333`; a newer install is a STOP, said plainly |
| 14 · 22 · 25 · 27 census | 0 | `viola-live-rig census` | `census: 0` |
| 15 plain build + hashes | 0 | — | `target/debug/viola`, `viola-live-rig` sha256 |
| 16 real stamps hashed | 0 | — | `evidence/live-stamps-before.sha` |
| 17 host read | 0 | hostwatch | report-only |
| 18 · 19 · 20 absent / space | 0 | — | scratch base empty · `target/live-rig/claude-default` absent · `/tmp` ≥ 2048 MB |
| 21 `WS` — operator step 1 of 2 | 1 (running count 1; 9 `claude` spawns inside verify) | `live WS --cap 1 --spare 1` | ledger line, `pass-count`, kept stamp |
| 23 kept stamp present | 0 | — | `wake-stamp.json` in this chunk's out dir, no R3W ledgered |
| 24 `R3W` — operator step 2 of 2 | 1 (running count 2; three model turns) | `live R3W --cap 2 --spare 1` | ledger line, session, two replies, the wake |
| 26 `R3W-2`, the one spare | 1 only on `wake: unfired` (running count 3) | `live R3W-2 --cap 3 --spare 1` | as R3W |
| 28 real stamps re-read | 0 | — | byte-equal |

## What each capped start needs on disk outside the tree (and the no-start entry that reads it)
- WS needs PRESENT: `~/.local/share/mise/installs/claude/2.1.333/claude` (12) · `~/.viola/ledger/stamps.json` (16, its
  hash) · `~/.claude/.credentials.json` inside its token window (the rig's own check, a refusal before the ledger
  line; no entry reads it, verification-harness.md 2026-11-18). ABSENT: `/tmp/viola-rig-<uid>/` empty or absent (18).
  In-tree and ignored: `target/live-rig/claude-default` absent (19).
- R3W needs PRESENT: `target/live-rig/claude-default/wake-stamp.json` (23) and the same CLI (12). ABSENT: WS's
  scratch, read by WS's own `scratch: absent` atom and the census (22).
- Kept: nothing outside the tree. The 2026-11-20 `target/live-rig/wake-stamp.json` is left as found and read by no
  start.

## Refusals and their letter lines
- The rig, exit 3, before its ledger line (no start counted): `version` (a CLI other than 2.1.333) · `stamp` (R3W with
  no kept stamp) · `cap` / `spent` (past the cap, or a label already ledgered) · `ci` (under CI) · the token window
  (under 20 minutes). Letter: plan step 6 — «A refusal before the ledger line … is no start and is reported as read»;
  `version` is the STOP of entry 13's note.
- A red reading, exit 1: plan step 6 — «A start reading red ends the round: no later live entry fires»; Goal — «a red
  reading is recorded as read, never as verification … and leaves v3-03 unclaimed».
- Anything outside the cap: plan §Constraints — «No start beyond the cap, no typed key, no write under the real home
  and no CLI other than 2.1.333 without asking first, in plain words (inputs#I3 Q1). The rig's stop stands.»

## Bounds, each with what it bounds
- `--deadline 1200` s: WS's watchdog; entry 21's `timeout 1500` s the gate's kill above it.
- `--stand 300` s: how long R3W waits for the CLI's wake after send 1; `--deadline 900` s its watchdog; `timeout 1100` s
  the gate's kill.
- `--settle` 60 s (default): one screen settle wait inside a start.
- `--cap 1 / 2` and `--spare 1`: base starts as a running total, and the one spare (`crates/viola-e2e/src/rig/ledger.rs:82-98`).
- 2048 MB: `/tmp`'s free-space floor (31488 MB free at P3).
- 20 minutes: the token window under which the rig refuses.
- 2400 / 3600 s: the suite entries' kills; 1980 s the CI read (`--wait 1800` + 180).

## Pattern-derived lists, read whole against their printed hits
- The census's gone list: printed empty on the tree, one name on `census-rename`.
- The deleted test-source lines: 20, each read at P3 (`git diff -U0 9cebcc926 HEAD`), all four admitted differences or a
  moved census needle; implement writes them into `seam-differences.md`.
- The cited master rows: 11 handles, each found in its rows file (one hit each).

## Concretization preview — matrix#v3-03
- Current acceptance: «Under the default adapter the whole pre-existing claude test suite and every relied ledger row
  read as before the version, and one live wrapped claude drive on the founder's host reads as it did, within the
  operator's live cap.»
- Proposed concrete form: «Under the default adapter, against the anchor `9cebcc926`: every test function name of the
  anchor stands in the tree (the seam census reads `gone 0`) and `run --unit`, `run --integration`, `run --e2e` and CI on
  the pre-CI commit read green; `LedgerRow::ALL` holds the anchor's 29 ids in order and `fixtures/claude` is byte-equal
  to the anchor's; one live `viola verify` of the tree's build against `claude` 2.1.333 reads `29/29` counted,
  `failing: none`; and one live wrapped `claude` 2.1.333 session under that stamp reads `session-start: seen`, two
  replies `ok`, `wake: fired` by `harness` and `wheel-after-fire: kept`, as the pre-seam R3W of 2026-11-20 read — within
  the operator's cap of 2 base starts and 1 spare. «Unchanged» admits by name the four differences ruled since the
  anchor: the launch member's `agent` word (v3-04), the model word's `/` and `:` (v3-06), `viola hook` exiting only
  after the wrapper's append, and the hook's frame write bounded as a whole (the operator's own word, inputs#I3 Q2).»
- Never weaker: each clause of the current acceptance stands; the live drive is named by its events; the admission is
  the operator's own ruling, written beside it as a dated note.

## Beyond the plan
- v3-03's requirement line is re-worded at the next route's Phase A to admit the four ruled differences (the operator's
  own word, inputs#I3 Q2); until then the admission stands in v3-03's claim note.
- `rig_rehearsal_ws_keeps_the_wake_stamp_at_26_rows` asserts `29/29` under a name that still says 26
  (`crates/viola-e2e/tests/rig_rehearsal.rs:1367`): carried by the report to the wrap's route adaptation, owner a later
  entry of the wrap's choosing; this chunk writes no tracked file.

Apply? (yes / review / cancel)
