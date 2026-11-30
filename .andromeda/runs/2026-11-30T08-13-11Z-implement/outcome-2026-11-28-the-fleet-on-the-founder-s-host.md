# Outcome — 2026-11-28-the-fleet-on-the-founder-s-host (GATED MODE)

**Run:** 2026-11-30T08-13-11Z-implement · written 2026-11-30T08:19:34Z

**Outcome: green.** Smoke skipped — no boot-path change (gated mode, no code written). Next → the OPERATOR PASS
(entries 16 `bash scripts/agent-run.sh pre-push`, 17 the seeded `gate.py hygiene`, 18 the push, 19 the `ci.py
conclusion` read), then the gated wrap.

## The gated criterion
- **Cleared by:** inputs#I12 (`relay-r4b-gated-2.md`, his new word «запускай R4b» after his reboot of
  2026-11-30T08:08:22Z) and `evidence/r4b-2.md`: `r4: green phase=after live=2 placed=2/2 order=parents-first gone=0
  resumed=2/2` · exit 0, fired once at 2026-11-30T08:14:05Z with the product `~/.local/viola-product/bin/viola`
  (HEAD 670409a1, md5 `30af9cdf…`).
- **The first reading, beside it:** `evidence/r4b.md`, 2026-11-29T15:53:10Z, `r4: red phase=after live=2 placed=1/2
  order=parents-first gone=0 resumed=2/2`; mended by `2026-11-29-up-after-a-graceful-shutdown` (the first reboot's
  unnamed `up` opened nothing) and `2026-11-29-session-workspace-restored-by-up` (the hand-started root unplaced).
- **matrix:** v2-12 → `implemented`, ref `evidence/r4b-2.md` + R4a's `chunks/2026-11-24-viola-up/evidence/r4.md` +
  the four `tests/cli_up.rs` cases, with `cleared-v2-12.md`. v2-28 held below verified: its acceptance also needs his
  readings of v2-14 and v2-15 (the two console records, gated) and his own confirmation — no ref.

## Files changed
none (gated mode). `gate.py scope`: `clean — changed 0 · listed 0 · recorded 0`.

## Deviations, with their justifications
1. **The gated re-base moved one atom:** entry 9 (the R4b rehearsal) asserted `placed=2/2`, a count the later chunk
   `2026-11-29-session-workspace-restored-by-up` moved (its rehearsal counts the hand-started root). Fired as itself in
   a scratch clone at the gated base 670409a1: `r4: green phase=after live=3 placed=3/3 order=parents-first gone=0
   resumed=3/3`; the atom now reads `placed=3/3` (plan rev 3 → 4, tx 5841; `evidence/rebase-gated.md`, second section).
2. **R4b live fired by hand, not as entry 21:** the entry names `"$(command -v viola)"` (here
   `~/.viola/bin/0.1.0-fca8b516cd3f298c/viola`) and `$HOME/.cache/viola-r4/after-…`; the relay names the product's
   path and `$XDG_RUNTIME_DIR/viola-r4b` — the relay's form fired in place of the entry, as the first reading did.
3. **Entry 20 (the presence read) fired after R4b:** green, `~/.viola/bin/0.1.0-fca8b516cd3f298c/viola` ·
   `/usr/bin/hyprctl` · `/usr/bin/jq` (`evidence/operator-entries-gated-2.md`); the live arm had checked the same needs
   first and refused none.
4. **v2-12's acceptance text is stale in two figures:** it names
   `up_leaves_out_an_instance_ended_on_purpose_or_this_boot` (renamed by `2026-11-29-up-after-a-graceful-shutdown` to
   `up_unnamed_takes_a_shutdown_end_leaves_out_an_exit_or_this_boot`) and the rehearsal line `placed=2/2` (now 3/3), and
   `evidence/r4.md` where the live line stands in `evidence/r4b-2.md`. The ref names the standing case; the text is
   the wrap's to refine (surfaced, not authored). The ref was first written with the stale name and re-written; the
   cleared notes were appended by both calls (+954 chars twice).

## Gates
`entries 21 · green 14 · red 0 · recorded 1 · timeout 0 · not-run 6` (the block), then entry 20 green
(`--operator 20`); entry 21 the hand firing above. Host read (entry 12) recorded.

## Surfaced / stuck
none; the stale acceptance figures above are named for the wrap (a matrix refine), not a gap in the product.

## Process hygiene
| process | started by | final state |
|---|---|---|
| the R4b live arm (reads only: board, window records) | this run (by hand) | terminated — the script exited 0; it starts no process but its reads |
| the gate entries' test processes | the gate entries | terminated — no `survivors` on any line |
| the scratch clone `$TMPDIR/{scratchpad}/rebase-670409a1` | this run (the re-base) | left on disk (no recursive delete) — the session scratchpad's |
| `gate.py census` (comm viola · viola-fake-agent · foot · hyprctl · viola-harness · args `projects/viola/target`) | — | 5 running, none this run's: two overseer `foot` terminals and a bare `foot`, the host plugin's `viola mcp`, the product's `viola wait` (the overseer's) |

## Decisions & corrections
- The overseer's direction (inputs#I13): the gated run by the letter, the gated report, the operator pass with its
  `ci.py` read; no live arm again.
- A gated plan's count atom can be moved by a later chunk built while the record stood gated: the re-base's
  count rule caught it here (entry 9).
- A matrix acceptance that names test cases goes stale when a later chunk renames one: read each named case in the
  tree before writing it into a ref.
