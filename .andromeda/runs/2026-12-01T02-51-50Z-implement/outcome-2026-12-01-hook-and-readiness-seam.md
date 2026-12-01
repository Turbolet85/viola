# Outcome — 2026-12-01-hook-and-readiness-seam

**Run:** 2026-12-01T02-51-50Z-implement · **Outcome:** green (0 fix iterations) · **Next:** the OPERATOR PASS
(entries 25–31: boot smoke mint/status/cleanup, pre-push, hygiene, push, CI read), then `/andromeda-wrap-session`.

## Files changed (25: 5 new, 20 modified — `gate.py scope`: changed 25 · listed 25)
- New: `crates/viola-agent/src/{hook,screen,send,live}.rs`, `src/cmd/hook/capture.rs`
- Modified: `crates/viola-agent/src/lib.rs`; `crates/viola-agent-claude/src/{adapter,dialog,hook,ledger,lib,screen}.rs`;
  `src/cmd/{hook,list,run}.rs`; `src/run/{agents,dialog,gate,send}.rs`; `src/run/send/{classify,echo,slot,test_support}.rs`;
  `tests/contract_agent_seam.rs`, `tests/contract_bounded_readers.rs`

## Gates (`.andromeda/runs/2026-12-01T02-51-50Z-implement/gate-2026-12-01-hook-and-readiness-seam.json`)
- Block, first firing: `entries 31 · green 23 · red 0 · recorded 1 · timeout 0 · not-run 7` — the 7 not run are the
  operator legs 25–31; the recorded one the hostwatch read. No deferral, no void. `hook_events` minus the OF-4 case
  green; the whole integration layer (the OF-4 case among it) green.
- Controls (`control-1.toml`): `control: 3 holds · 0 timeout · 0 does not hold · 0 unreproduced · clone removed`
  (seam-allow on entry 8, hook-tier and live-status on entry 5) — `{work_dir}/evidence/control-1.txt`.
- No guard entry (no `gate.py guard` in the block).
- Smoke: the boot smoke is the plan's operator entries 25–27, fired in the operator pass.
- Matrix: no capability owned by the chunk (`coverage where chunk = marker`: 0 rows); v3-01 not claimed (inputs#I3).

## Deviations (each with its justification)
1. `Agent::local_command` returns `Option<Option<PostCondition>>`, not the plan's `Option<PostCondition>`: the root's
   classify tells an unlisted text (a prompt) from a listed command with no post-condition (unconfirmable); the plan's
   type would lose that and change behaviour.
2. `Agent::dialog_tool` returns `Option<viola_agent::DialogTool { name, kind }>`, not `Option<&'static str>`: the
   wrapper's `Raise::parse` re-checks a tool's kind against the dialog kind (`-32602` on a mismatch); the name alone
   would drop that check.
3. `ScreenModel` is implemented by a new adapter type `BoundScreen` (a `Screen` with its signatures bound at
   construction), not by `Screen` itself: `Screen` holds no signatures, and `viola verify`'s own uses of `Screen`
   stay unchanged.
4. The hook-tier and live-status mappings sit in `crates/viola-agent-claude/src/adapter.rs` (where the plan's two
   controls place them), each ending in a wildcard arm so the control's removal compiles and falls as the plan
   states; `crates/viola-agent-claude/src/agents.rs` (listed to modify) is unchanged — its parser stands and
   `parse_live` maps its rows.
5. `src/run/send/echo.rs`: `tags_since` reads the capped stretch whole (`reader.take(MAX_FRAME).read_to_end(..)`) and
   counts through `count_echoes`, in place of its 64 KiB sliding window; the same bytes are read and the same tags
   counted (its six cases unchanged), the read's peak memory up to `MAX_FRAME` instead of one chunk.
6. The `seam-allow` control's edit also moves the array length `[&str; 11]` → `[&str; 10]`: the plan's letter (remove
   one line) leaves a fixed-size array that fails to compile, so the case could not read failed on its own assertion.
7. Test mechanics, no assertion changed: `src/cmd/hook.rs`'s tests take hooks by a `hook_of(word)` helper over the
   contract; `src/run/gate.rs`'s tests take the trust label as a local literal `TRUST_LABEL`, the classify and echo
   tests the echo tag and probe commands as local literals, `slot.rs`'s one window case `Duration::from_secs(10)`.
8. The capture branch now runs before the contract's word lookup in `hook()`; the arm resolves the word by Claude's
   own `HookEvent` and an unknown word still files nothing and exits 0, as before.
- Scope record: none — `gate.py scope` clean, 0 recorded.

## Surfaced
- Nothing blocking. Noted for the wrap: `tests/contract_agent_seam.rs`'s module doc (its first lines) still says the
  list holds "the session paths the second part of the seam still owes"; left as written per plan step 10 ("Nothing
  else in the file changes").

## Process hygiene
| process | started by | final state |
|---|---|---|
| none started by this run left running | — | `gate.py census` (comm viola · viola-fake-agent · cargo · cargo-nextest · args projects/viola/target/debug/viola): 2 running, neither this run's — `~/.viola/bin/0.1.0-fca8b516cd3f298c/viola mcp` and `~/.local/viola-product/bin/viola wait viola-builder …` (the pinned product's; NOT DERIVED, not this run's) |

## Decisions & corrections
- Operator directive (the invocation): operator away, forks to the driving overseer; no real claude, no live arm, no
  window, no mutation run, no timer; times from `date -u`; long runs journalled (`{work_dir}/evidence/journal.md`);
  an OF-4-only red recorded beside its carry; push entry fired WITHOUT `--run-dir`; operator pass in this window.
- Guard refusals: bash-guard refused two `cd` moves and one heredoc with a file target; each re-issued once
  (absolute path, a subshell, a Write-tool script).
