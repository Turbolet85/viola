# P5 review card 2 — «Claude default proved unchanged» (`2026-12-01-claude-default-proved-unchanged`)

Card 1's word was `review` (inputs#I4, three points). Plan `doc:2026-12-01-claude-default-proved-unchanged/plan`
rev 6, its render at `.andromeda/cache/docs/2026-12-01-claude-default-proved-unchanged/plan.md`; no plan stands in the
chunk's folder, writing in that file changes no record until a `put`, and `python -X utf8
~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-12-01-claude-default-proved-unchanged` diffs the
chunk's records.

**landed tx:** `landed 2026-12-01-claude-default-proved-unchanged/plan rev 6 · 0 new · 9 revised · 0 retired · 64 kept · tx 6556`

## The three points, answered by measurement

### 1. What «29/29» counts — rows COUNTED, not rows that pass
- `pass-count` is `<counting>/<rows>` (`crates/viola-e2e/src/rig/mod.rs:3621`); a row counts through
  `viola_agent_claude::ledger::counts` (`mod.rs:3577-3584`), which is `word == "pass" || (row == BrowserToolsPrompt &&
  word == "absent")` (`crates/viola-agent-claude/src/ledger.rs:1893-1895`). So `29/29` reads green on 29 pass and on
  28 pass + 1 absent alike — card 1's expect was wrong in that it could not tell them apart.
- The WS arm seeds its private Claude config with the browser-tools key (`isolate.rs:528-550`, `seed_used_markers`
  with `browser_tools` true; only the `VP` arm leaves it out), so the prompt does not stand and the row reads `absent`.
  The pre-seam readings agree: WS of 2026-11-20 read `browser-tools-prompt: absent`; the real home's 2.1.330, .331 and
  .332 stamps each hold one non-pass row, `browser-tools-prompt` (inputs#I2, re-read at P5 by row id).
- **The honest expected reading is 28 pass and 1 absent, the absent the browser-tools-prompt row**, which the version
  gate counts as 29 of 29. Folded: entry 21 adds the atom `contains browser-tools-prompt: absent` beside
  `pass-count: 29/29` and `failing: none`; together they hold exactly 28 + 1 (29 pass reads red on
  `browser-tools-prompt: pass`; any other absent or fail drops `pass-count` and names itself in `failing`). The Goal and
  clause 3's acceptance now say it in those words.
- **To be put to the operator before the start:** he was told «green = 29 of 29 ledger rows»; the green WS reads
  28 pass and 1 absent (the browser-tools prompt, suppressed by the rig's own seed), counted 29 of 29 under the
  version gate's rule — as every pre-seam 29-row stamp read.

### 2. Two counts of one census — 2411 lines vs 2399 names
- 2411 counts fn-name LINES following a test attribute at the anchor, duplicates kept (P3's `sort`); 2399 counts
  unique NAMES (card 1's `sort -u`). The 12 between them are names the anchor holds more than once (`uniq -d`), e.g.
  `no_hint_names_release` at `src/human/hints.rs:305` and `tests/cross_exit_causes.rs:187`.
- `sort -u` hides a duplicated name lost from one of its files. Folded: entry 6 now counts a multiset (`sort`,
  duplicates kept; `comm` compares line by line), its echo names that, and the evidence file carries the one command
  and its counts. Re-baselined: `anchor 2411 · tree 2473 · gone 0`, deleted 20.
- New control `census-dup-loss`: one `no_hint_names_release` renamed in the clone → red, `gone 1`, the name printed
  (under `sort -u` it would read `gone 0`).

### 3. `target/live-rig/claude-default/` — a directory, not a new label; the row does not grow
- security-plan `decision/live-rig-kept-stamp-owner-only` (rev 5), its rule whole: «The live rig keeps a stamp from a
  scratch home of its own owner-only and no-clobber, and seeds it only into another scratch home of its own; an arm it
  seeds refuses with no kept stamp before its ledger line, the one seeded before its scratch also before any scratch.»
  **It names no label list** — no label, file name or directory (`rec.py find --doc all` for `wake-stamp`,
  `target/live-rig`, `kept stamp`: the row alone, by its own words).
- The labels are the rig's own: `WS` keeps and `R3W` / `R3W-2` seed `wake-stamp.json` (`StampShape`,
  `crates/viola-e2e/src/rig/mod.rs:391-397,435`), under `plan.out`, the existing `--out` option (default
  `target/live-rig`, `crates/viola-e2e/src/bin/viola-live-rig.rs:134-136,187-189`). `keep_stamp` makes the dir with
  `create_private_dir` and writes by `place_private_new` (`mod.rs:1711-1718`): owner-only and no-clobber in any out dir.
  So the round writes under an existing label in a directory of its own; the row's words hold as written and it does
  not grow. No amendment.
- **What stands in `target/live-rig/` today that the round must leave byte-equal:** 382 files outside
  `claude-default/` — seven kept stamps (`context-stamp.json`, `cross-stamp.json`, `cross-stamp-2.json`,
  `floor-stamp.json`, `floor-stamp-2.json`, `question-stamp.json`, and `wake-stamp.json` of 2026-11-20 on 2.1.328) and
  the earlier rounds' frame and record dirs (`HG`, `PQ`, `R4`, `R4-2`, `R4M`, `XS-2` and the `<pid>-<n>` run dirs).
  Folded: no-start entry 16 hashes every file there but `claude-default/` into `evidence/live-rig-before.sha` before the
  round; operator entry 28 re-hashes them after and asserts the same list and bytes (`no output`). Controls
  `rig-equal-pass` / `rig-equal-fail` (typed, the output path the only operand changed).

## Validation (rev 6, the whole set re-run after the fold)
- Fence parses (32 entries) · planlint 0 hits · round pre-flight exit 0, legs 3 · inputs 4 (unchanged 3, n/a 1,
  drifted 0) · scope lists parsed · evidence paths ignored.
- Baselines: 3 · 4 · 5 · 7 · 8 green as card 1 (769 · diff empty · 64 · 48 · 137); 6 re-baselined green
  (`anchor 2411 · tree 2473 · gone 0`, deleted 20).
- Validation-1: aligned.

## Controls (ids ≤ 16 chars; each edit still compiles — a renamed test fn)
| id | entry | reading |
|---|---|---|
| `census-plain` | 6 | green · `gone 0` |
| `census-rename` | 6 | red · `gone 1` |
| `census-dup-loss` | 6 | red · `gone 1` (new; `sort -u` would read 0) |
| `guard-rename` | 29 | red · `guard: outside 1 files` |
| `rig-equal-pass` | 28 (typed) | exit 0, no output |
| `rig-equal-fail` | 28 (typed) | exit 1, the moved file named |
All recorded in `.andromeda/runs/2026-12-01T22-12-27Z-phase/census-controls.md`.

## Must-fail reading per acceptance entry
- Clause 1 — census (6): a pre-seam fn-name line gone, a duplicate's copy included → `gone ≥ 1`; layers (9–11): a red
  test → no `"ok":true`; CI (32): a failed check → `verdict: red`.
- Clause 2 — guard (3): a row moved; fixtures (4): a byte changed or an untracked file; verify suite (5): a relied row
  not counting.
- Clause 3 — WS (21): `pass-count` other than `29/29`, `browser-tools-prompt` other than `absent` (29 pass included),
  `failing` other than `none`, `verify-exit` other than 0.
- Clause 4 — R3W (24): `session-start` unseen, a reply not `ok`, `send-1-wakes` 0 or null, `wake-origin: human`,
  `wheel-after-fire` not `kept`.
- Security — 28: the real stamps' hash moved, or any file under `target/live-rig/` outside `claude-default/` added,
  removed or changed; any `changed-by-rig`; past the cap → the rig's own `cap` refusal.
- Preservation — 29, none outside this list (the list is empty): any change under `src crates schemas plugin fixtures
  scripts tests fuzz Cargo.toml Cargo.lock rust-toolchain.toml deny.toml .github` from `06421039` → red.

## The live round — item · live starts · rig · what it records
| item | live starts | rig | what it records |
|---|---|---|---|
| 12–13 CLI version, install path and PATH | 0 (`--version` only) | — | `2.1.333`; a newer install is a STOP, said plainly |
| 14 · 22 · 25 · 27 census | 0 | `viola-live-rig census` | `census: 0` |
| 15 plain build + hashes | 0 | — | `target/debug/viola`, `viola-live-rig` sha256 |
| 16 before-hashes | 0 | — | real stamps sha · `target/live-rig/` 382 files' sha |
| 17 host read | 0 | hostwatch | report-only |
| 18 · 19 · 20 absent / space | 0 | — | scratch base empty · `target/live-rig/claude-default` absent · `/tmp` ≥ 2048 MB |
| 21 `WS` — operator step 1 of 2 | 1 (running count 1; 9 `claude` spawns inside verify) | `live WS --cap 1 --spare 1` | 28 pass + 1 absent (browser-tools), counted 29/29; kept stamp |
| 23 kept stamp present | 0 | — | `claude-default/wake-stamp.json`, no R3W ledgered |
| 24 `R3W` — operator step 2 of 2 | 1 (running count 2; three model turns) | `live R3W --cap 2 --spare 1` | session, two replies, the wake |
| 26 `R3W-2`, the one spare | 1 only on `wake: unfired` (running count 3) | `live R3W-2 --cap 3 --spare 1` | as R3W |
| 28 after-hashes | 0 | — | real stamps and `target/live-rig/` byte-equal |

## What each capped start needs on disk outside the tree (and the no-start entry that reads it)
- WS PRESENT: `~/.local/share/mise/installs/claude/2.1.333/claude` (12) · `~/.viola/ledger/stamps.json` (16) ·
  `~/.claude/.credentials.json` in its token window (the rig's own check, a refusal before the ledger line).
  ABSENT: `/tmp/viola-rig-<uid>/` empty or absent (18). In-tree, ignored: `target/live-rig/claude-default` absent (19).
- R3W PRESENT: `target/live-rig/claude-default/wake-stamp.json` (23), the same CLI (12). ABSENT: WS's scratch (WS's
  `scratch: absent` atom; census 22).
- Left byte-equal: every file under `target/live-rig/` but `claude-default/` (16 → 28).

## Refusals and their letter lines
- The rig, exit 3, before its ledger line: `version` · `stamp` · `cap` / `spent` · `ci` · the token window — plan step 6:
  «A refusal before the ledger line … is no start and is reported as read»; `version` is entry 13's STOP.
- A red reading — plan step 6: «A start reading red ends the round: no later live entry fires»; Goal: «recorded as
  read, never as verification … and leaves v3-03 unclaimed».
- Beyond the cap — plan §Constraints: «No start beyond the cap, no typed key, no write under the real home and no CLI
  other than 2.1.333 without asking first, in plain words (inputs#I3 Q1). The rig's stop stands.»

## Bounds, each with what it bounds
- `--deadline 1200` s WS's watchdog (gate kill 1500 s) · `--stand 300` s R3W's wait for the wake, `--deadline 900` s its
  watchdog (gate kill 1100 s) · `--settle` 60 s one screen settle · `--cap 1/2/3` the running total of base starts and
  `--spare 1` the one spare (`crates/viola-e2e/src/rig/ledger.rs:82-98`) · 2048 MB `/tmp`'s floor · 20 minutes the
  token window · 2400 / 3600 s the suite kills · 1980 s the CI read.

## Pattern-derived lists, read whole against their printed hits
- The census's gone list: empty on the tree; one name on each red control.
- The 12 duplicated names (`uniq -d` at the anchor): the difference 2411 − 2399, three named above.
- The deleted test-source lines: 20, each read at P3; implement assigns them in `seam-differences.md`.
- The 382 files under `target/live-rig/` outside `claude-default/`: hashed by entry 16, listed by the control.
- The cited master rows: 11, each found in its rows file.

## Concretization preview — matrix#v3-03
- Current: «Under the default adapter the whole pre-existing claude test suite and every relied ledger row read as
  before the version, and one live wrapped claude drive on the founder's host reads as it did, within the operator's
  live cap.»
- Proposed: «Under the default adapter, against the anchor `9cebcc926`: every test fn-name line of the anchor stands in
  the tree, duplicates counted (the seam census reads `gone 0`), and `run --unit`, `run --integration`, `run --e2e` and
  CI on the pre-CI commit read green; `LedgerRow::ALL` holds the anchor's 29 ids in order and `fixtures/claude` is
  byte-equal to the anchor's; one live `viola verify` of the tree's build against `claude` 2.1.333 reads 28 pass and
  1 absent, the absent the browser-tools-prompt row, counted 29 of 29, `failing: none`; and one live wrapped `claude`
  2.1.333 session under that stamp reads `session-start: seen`, two replies `ok`, `wake: fired` by `harness` and
  `wheel-after-fire: kept`, as the pre-seam R3W of 2026-11-20 read — within the operator's cap of 2 base starts and
  1 spare. «Unchanged» admits by name the four differences ruled since the anchor: the launch member's `agent` word
  (v3-04), the model word's `/` and `:` (v3-06), `viola hook` exiting only after the wrapper's append, and the hook's
  frame write bounded as a whole (the operator's own word, inputs#I3 Q2).»
- Never weaker: every clause of the current acceptance stands; the stamp's reading is now named row by row.

## Beyond the plan
- The operator hears, before the start, that WS's green is 28 pass and 1 absent (the browser-tools prompt the rig's
  seed suppresses), counted 29 of 29 — card point 1, the overseer's to put.
- v3-03's requirement line is re-worded at the next route's Phase A (inputs#I3 Q2); until then the admission stands in
  v3-03's claim note.
- `rig_rehearsal_ws_keeps_the_wake_stamp_at_26_rows` asserts `29/29` under a name that still says 26
  (`crates/viola-e2e/tests/rig_rehearsal.rs:1367`): carried by the report to the wrap's route adaptation.

Apply? (yes / review / cancel)
