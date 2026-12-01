# P5 card 2 — 2026-12-01-hook-and-readiness-seam «Hook parsing and readiness behind the seam» (written 2026-12-01T02:49:55Z)

To the driving overseer. This card folds its review of card 1 (`.andromeda/runs/2026-12-01T01-58-53Z-phase/p5-card-1.md`,
relayed verbatim in `relay-1.md`, inputs#I3, delegate viola-overseer): this chunk claims NO capability. The operator is
away; no dialog was raised.

**The plan:** `doc:2026-12-01-hook-and-readiness-seam/plan` rev 4 (tx 6129), rendered for an editor at
`.andromeda/cache/docs/2026-12-01-hook-and-readiness-seam/plan.md`. No plan stands in the chunk's folder; writing in
that file changes no record until a `put`. `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root .
2026-12-01-hook-and-readiness-seam` diffs the chunk's records. Research rev 2 (tx 6122), scope rev 5 (tx 6130).

## What changed from card 1
The fold changed four plan lines and one scope bullet. No step, touchpoint or gate entry moved, so the fence and every
baseline are as card 1 showed them.
- **Metadata:** this chunk claims no capability.
- **Acceptance criterion 1:** it no longer claims matrix#v3-01; it says v3-01 stays pooled until the operator's OF-1
  answer.
- **The expected amendment of `decision/claude-first-behind-adapter-contract`:** it no longer says «PROVISIONAL on OF-1»;
  it says the root's Claude host half stays as named in the census, OF-1 unanswered.
- **Implementation notes:** one new line. Implement writes no ref for v3-01, and the wrap flips no capability.
- **Scope's Capabilities bullet:** «decided at P5: NOT claimed by this chunk».
- **P5 step 4:** no `matrix.py claim`. The concretization preview of card 1 is withdrawn.

## Re-run after the change: the whole set, per the letter's re-run rule
- **`gate.py run --dry-run`:** 31 entries parse.
- **`planlint.py check`:** 0 hits. Check 12 (d) lists the same 13 «unchanged» claims, each read and none contradicted
  by a step.
- **Research lists:** parse (26 items: 5 new, 21 modify).
- **`inputs.py verify`:** I1 and I2 unchanged; I3 is a message (n/a); 0 uncited, 0 unparsed.
- **`gate.py baseline`:** 9 new entries, each still carrying its card-1 baseline; 15 seen green; 7 on a leg.
- **Validation-1** against scope rev 5: aligned.

## The move, as carded
- **The contract.** Every agent-specific decision the session paths still take from `viola_agent_claude` goes through
  the `viola_agent::Agent` contract, answered by the Claude adapter:
  - hook event parsing;
  - dialog classification and its answer body;
  - the readiness screen model, a trait object;
  - send post-conditions, windows, paste bound, delivery match, transcript check and echo count;
  - the live listing, as neutral `LiveList`, `LiveSession`, `LiveStatus` and `LiveFailure`.
- **New files:** 5 — `src/cmd/hook/capture.rs` and `crates/viola-agent/src/{hook,screen,send,live}.rs`.
- **Files to modify:** 21. The one test whose place moves is `tests/contract_bounded_readers.rs`: two `file:` lines,
  needles and witnesses unchanged. No expectation moves.
- **OF-4:** `deliver` keeps `notify`, and `tests/hook_events.rs` is untouched.
- **The census allow-list** goes from 21 entries to 11.

## Gates
31 entries. Every new entry's baseline and its controls are card 1's, recorded in
`.andromeda/runs/2026-12-01T01-58-53Z-phase/controls-p5.md`. Entries 15 and 16 also read untracked files.

| Acceptance criterion | Entries | Must-fail reading |
|---|---|---|
| 1. Session paths through the contract, no capability claimed | census entry 8, probe 11 | `seam-allow` at implement; 11 both ways in controls-p5.md |
| 2. The adapter answers by literals | entry 5 | `hook-tier` and `live-status` at implement |
| 3. The contract crate stays sync and viola-core-only | 13 and 18 | 13 in controls-p5.md; 18's ban fires in entry 19 |
| 4. A pure move | 4/6/7/9 and guards 14/15 | guards in controls-p5.md |
| 5. The whole suite | 22 to 24 | none of their own (suite layers) |
| 6. The listing's consumers untouched | 16 | controls-p5.md |
| 7. `deliver` keeps `notify` | 12 | controls-p5.md |
| 8. CI green | 31 (operator) | — |

**Controls:** one-shot runs, `--timeout 900` each, each on an entry filtered to its guard's cases.

| id | entry | case |
|---|---|---|
| `seam-allow` | 8 | `only_the_named_files_name_the_claude_adapter` |
| `hook-tier` | 5 | `claude_adapter_answers_as_its_literals` |
| `live-status` | 5 | `claude_live_rows_keep_pid_session_and_status` |

**Later steps:** no entry is ended by a later step of the plan. The guards read `--diff-filter=M`, or added files
tracked and untracked, and the chunk adds no file under the guarded paths.

**The OF-4 case:** a red on it alone is recorded beside `cry-q23354ui` and is never re-run for green.

## Refusals met in this run (each with its letter line)
- **bash-guard**, «Blocked: a cat/tee heredoc with a file target …». At the new-session released-caps query:
  re-issued once as a Write-tool script.
- **bash-guard**, «Blocked: cd (…) moves the session cwd …». At P3's rows-file grep: re-issued as a subshell.
- **bash-guard**, «Blocked: a pipeline tool's output piped into a filter …». At P5's baseline loop: re-issued bare.
- **stamp-ahead hook**, «Stamp ahead of the clock: 2026-12-01T02:40Z (+3 min) written to …founder-forks.md …». At
  P4: re-read from `date -u` and corrected.

## Landed
- `landed 2026-12-01-hook-and-readiness-seam/plan rev 4 · 1 new · 3 revised · 0 retired · 107 kept · tx 6129`
- `landed 2026-12-01-hook-and-readiness-seam/scope rev 5 · 0 new · 1 revised · 0 retired · 20 kept · tx 6130`

## Beyond the plan
- **v3-01 is claimed by the entry that follows the operator's OF-1 answer.** The wrap adds a CARRY on the next
  markerless entry, «Agent selection and kind» (`chk-xio2n4bj`), naming that claim's preconditions (inputs#I3). The
  carry holds:
  - **The five points the strict reading would still fail:**
    1. The root `viola` crate names `viola_agent_claude` in the 11 host-half files (`src/agent.rs`, verify, the version
       gate, auto-verify, the trust record, the marketplace, the fake agent, the tracing target list, the hook capture
       arm) and depends on it normally in the root `Cargo.toml`.
    2. 10 files under `tests/` name it.
    3. The test-only `viola-e2e` names it.
    4. `plugin/hooks/hooks.json` and the diagnostics `hook_event` enum carry Claude's ten hook words (owed to
       «Diagnostics schema for adapters»).
    5. The root log words `claude-agents-json` and `agents-probe` stay.
  - **The census line.** The census walks neither `tests/` nor the root manifest, by construction. Adding
    `rs_files(&root().join("tests"), &mut sources);` to `walked()` in `tests/contract_agent_seam.rs` would make it walk
    `tests/`. It would then read red at once: 10 test files name the adapter, and the census file itself spells both
    crate names. The root manifest would need `manifests.push(root().join("Cargo.toml"))` beside it.
- **OF-4.** The hook-order red (`cry-q23354ui`) is the operator's fork
  (`.andromeda/runs/2026-12-01T01-58-53Z-phase/founder-forks.md`). At this chunk's wrap the carry is re-pinned to the
  entry that takes his answer (inputs#I2).
- **A residual to pin at the wrap.** The product hook-order race: the wrapper's turn and wheel logic reads the order of
  two closely spaced hooks' appends, which can land reversed. Unmeasured live; owned by OF-4's answer (arm A mends it).

OF-2 and OF-3 stand untouched (`cry-ri2yyham`, `cry-gefgqk4y`).

Apply? (yes / review / cancel)
