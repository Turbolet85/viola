# P3 block — «Version done-check» (`2026-11-30-version-done-check`), for the operator

Written 2026-11-30T18:41Z (`date -u`) at P3's end, as the overseer's directive asks (`inputs#I1` items 3, 4, 6, 7).
The phase stops here: nothing is planned past this block until his word comes back.
Sources: `doc:2026-11-30-version-done-check/research` (R1-R3, §Sweeps), the scope at rev 3, and the live home's stamps (`inputs#I2`).

## 1 · v2-30 — Model and effort named at launch

What the tree and the records already hold, clause by clause (research R3):
- **Fakes only.** Every clause is proven over the fakes: a plain start, a start with a pair, after a resume, open, up
  and adopt. Each start hands the pair on argv and writes a `launch` line, and revive re-hands the recorded pair.
- **Recorded live.** R4b and the console reading recorded viola's own `launch` lines for open, up and revive on his
  host. That reading covers what viola handed and recorded, never what the CLI ran on. The only live model reading is
  verify's own `--model haiku` start (`SessionStart.compact-1` = the haiku full name). That start was not given its
  pair by viola.
- **Nothing.** «Runs on the pair» is unread for every clause. Effort was never read live, and neither was a resume
  with a pair.

The three arms, recommendation first:
1. **Defer to 0.3.0 (Recommended).**
   - Reason: «runs on» needs a reader of the CLI's own model and effort report, and nothing in the product or the rig
     has one. The architecture says the pair is handed and never read back (`decision/launch-pair-handed-not-verified`).
   - The measurement becomes a residual for 0.3.0 that names it: three starts, the reader, and the widening below.
   - The carry cry-fmziogna goes with it.
2. **Verify after 3 capped live starts.** Every start would run under the rig, on a cheap model, one short turn each:
   - S1: a `viola run` with no pair. It reads the default pair the CLI reports.
   - S2: a `viola run --model <alias> --effort <word>`. It reads that pair.
   - S3: a `viola revive` of S2's session. It reads the pair after `--resume`.
   - Open, up and adopt would rest on argv identity, proven over the fakes. Reading each one live would add 3 more
     starts.
   - Cost:
     - 3 starts and 3 short turns.
     - A new rig reader, which is code inside this chunk.
     - **A boundary widening** (below), which needs his own live word at P4 (`rul-p2zl2kgl`).
3. **Verify on what is recorded.** This holds only if the acceptance is re-worded from «runs on» to «is handed and
   recorded». That re-wording WEAKENS the acceptance, so it is his ruling alone, never a lean. By the standing rule, a
   capability whose built surface falls short is un-claimed, never refined down so that it reads verified.

## 2 · v2-31 — Switch a session's model and effort

What the tree and the records already hold:
- **Takes effect for the next turn.** Fakes only: the respawn's argv, `launch` and replay. Nothing read live (R6a).
- **The user's settings byte-identical.** Fakes only: byte- and mtime-equal. Whether the real CLI, given `--model`,
  writes nothing of its own is unread.
- **Refused mid-turn.** Fakes only, as `turn-running`. Nothing read live (R6b).
- **The console by keyboard alone.** Proven over the fakes through the real terminal path (`tests/tui_console.rs`).
  His live console reading of 2026-11-29 names `m` as NOT read.

The three arms, recommendation first:
1. **Defer to 0.3.0 (Recommended).**
   - Reason: the same reader and widening as v2-30. R6a and R6b both need a real session and a real turn.
   - Residual for 0.3.0: one start, R6a and R6b.
   - The carry cry-ejve3s6v goes with it.
2. **Verify after 1 capped live start** (three turns, under the rig):
   - Turn 1 runs. Then an idle `viola switch --model <alias> --effort <word>`, and turn 2 reads the new pair. The old
     child must be reaped inside `RESPAWN_REAP_BOUND`, and the user's settings must read sha-equal before and after.
   - A switch sent during turn 3 must refuse `turn-running`.
   - The console's `m` would be read by him at his own console. That is no builder start.
   - Cost:
     - 1 start and 3 short turns.
     - The same rig reader and the same widening.
3. **Verify on what is recorded.** Re-word «takes effect for its next turn» to «hands the new pair to the respawned
   child». That is the same weakening, and his ruling alone.

## 3 · The boundary widening any live arm carries (named, not asked here)

The rig would read two words from its own captured Stop payload:
- the effort word, `effort.level`, one of the CLI's 5;
- the model, classified by the rig into a closed family word (`haiku` · `sonnet` · `opus` · `fable` · `other`), never
  the value kept.

The CLAUDE.md invariant lists what the rig may read of Claude shapes by name: the UserPromptSubmit key names and source
word, the StopFailure key names, error word and two lengths, and the cache key name. This adds a reading beside those
names. The rows it reaches:

| master | row |
|---|---|
| security-plan | `decision/live-rig-prompt-capture-closed` |
| security-plan | `decision/live-rig-cache-key-name-read` |
| a11y-plan | `decision/no-screen-content-parsing` (except) |
| architecture | `decision/launch-pair-handed-not-verified` |

Reached but unchanged: the security-plan rules' rig list and CLAUDE.md's Claude-shapes exception, which gain a named
reading beside the others and are never folded into a wider class.

Terms searched over all seven masters: `launch-pair-handed`, `never read back`, rig `key names` / `closed words`, rig
`payload`. Escalate rows read: `rul-r74hshif`, `rul-p2zl2kgl`, `rul-o2tr55aj`, `rul-bznresq5`. A live arm halts at P4
for his own answer to this widening.

## 4 · The «unmeasured on a real CLI» carries — one line

Default, recommended: **each becomes a residual for 0.3.0 naming its measurement.** The carries are cry-7jlshvj2,
cry-eqecli3c, cry-kjnputld, cry-7tv6tzc7, cry-knh33qy4 and cry-khe2afuq. Two others are met here by the live home's
own stamps (`inputs#I2`), not deferred:
- **cry-3aruqnl2:** `trust-record` reads `pass` on claude 2.1.330, 2.1.331 and 2.1.332, each from its own verify. The
  host no longer runs 2.1.326 or 2.1.327.
- **cry-hgpcvcy7:** the 21-row 2.1.325 stamp is a fact the newer 29-row stamps leave standing. No action.

## 5 · Every carry, disposed by name (20)

| carry | disposition | basis |
|---|---|---|
| cry-ufs7b7ha | met: one operator-leg entry reads his recorded «Подтверждаю (Recommended)»; v2-28 claimed | wrap 2026-11-30T17-16-05Z inputs#I1 §2 |
| cry-sh2hk5wm | built here, see below | research R1 |
| cry-77isipm2 | built here: tests for a permission `n`, a plan `y`, `busy`, up's `not-live`, and `boot-time-unread` | research §Files to modify |
| cry-x5wbcckc | cheap mend here: the 2 named waiters plus a 3rd of the same shape (`src/run/wait.rs:604`) get a reachable end within `WITHIN` | §Sweeps |
| cry-4gddmrco | cheap mend here: one case pins `viola run --help` naming `--model` and `--effort` | research |
| cry-a3aymvgi | test here: `switch` joins `tests/security_negatives_socket_dir.rs`' `VERBS` (8 → 9). The five stale master rows are expected amendments at the wrap: obs `socket-dir-refused-exit/codes` and `process-exit-detail/server-verify-failed`, arch `cli-exit-21/socket-dir-refused`, design `log-detail-codes/socket-dir-refused` and `refusal-hints/server-verify` | 9 `client::connect` callers |
| cry-pwsitilr | residual for 0.3.0: no red was met this chunk; its standing rule is kept (read the summary and frame at the next red, then mend) | — |
| cry-5us6doa7 | residual for 0.3.0, a ruling owed on who removes a `.lock` sibling. It recurs: 3097 `.lock` and 517 sockets since the 11-29 reboot | P3 count |
| cry-va7zl3oi | residual to the next route's Phase A: no form edits a claimed cap's requirement line | route-resolve |
| cry-fmziogna | follows the v2-30 arm | §1 |
| cry-ejve3s6v | follows the v2-31 arm | §2 |
| cry-52renbg6 | residual for 0.3.0: a reading at his compositor | — |
| cry-3aruqnl2 | met by inputs#I2 | §4 |
| cry-hgpcvcy7 | met by inputs#I2, no action | §4 |
| cry-7jlshvj2 | residual: the start-side S1 reading past 2.1.325 is unread. Verify's own `trust-record` row does not read the start's write | §4 |
| cry-eqecli3c | residual: 2.1.330 to 2.1.332 read `absent`, because no prompt appears on this host. The literal is unread past 2.1.325 | §4 |
| cry-kjnputld · cry-7tv6tzc7 · cry-knh33qy4 · cry-khe2afuq | residuals for 0.3.0, each naming its measurement | §4 |

**cry-sh2hk5wm in detail.** The pid names the binary, not the case: the truncated profile was written while 8 processes
of `tests/cli_focus.rs` ran. Its local `Started::end` SIGKILLs every member of a wrapper's tree, descendants first, so
the wrapper can be killed inside its own exit. The mend moves that teardown onto the shared `end_trees`. The witness is
`scripts/profraw-census.sh --case cli_focus …` reading 0 refused.

## 6 · Size: one implement window, no split proposed

- **Code.** Two test files take the teardown swap and the help case. Three test files take new cases: `tui_console`,
  `cli_up` and the socket-dir negatives. Two product files take inline-test edits only: `src/run/wait.rs` and
  `src/console/mod.rs`. One product file, `src/cmd/up.rs`, takes a one-call seam (`upped` takes its boot reading from
  its one caller, `src/cmd/up.rs:189`).
- **Readings.** All of them are no-start reads: v2-28's operator leg, G2 over the kept homes, and the 29 relied rows.
  The window ends with the pre-push and CI.
- **The one change.** If he takes a live arm for v2-30 or v2-31, the rig reader joins this window. That makes it
  heavier, and a split becomes worth weighing then: the built part first, the live readings second.
