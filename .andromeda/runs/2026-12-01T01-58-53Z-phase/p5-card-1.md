# P5 card 1 — 2026-12-01-hook-and-readiness-seam «Hook parsing and readiness behind the seam» (written 2026-12-01T02:46:32Z)

To the driving overseer (inputs#I2: «the P5 card comes to the overseer»). The operator is away; no dialog was raised.

**The plan:** `doc:2026-12-01-hook-and-readiness-seam/plan` rev 3 (tx 6126), rendered for an editor at
`.andromeda/cache/docs/2026-12-01-hook-and-readiness-seam/plan.md`. No plan stands in the chunk's folder; writing in
that file changes no record until a `put`. `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root .
2026-12-01-hook-and-readiness-seam` diffs the chunk's records. Research rev 2 (tx 6122), scope rev 4 (tx 6127).

## Goal
A pure move: every agent-specific decision the session paths still take from `viola_agent_claude` directly is reached
through the `viola_agent::Agent` contract, answered by the Claude adapter. That covers:
- hook event parsing;
- dialog classification and its answer body;
- the readiness screen model;
- the send's post-conditions, windows, paste bound, delivery match, transcript check and echo count;
- the live listing, as neutral `LiveList`, `LiveSession`, `LiveStatus` and `LiveFailure`.

No behaviour change and no expectation edited. `deliver` keeps `notify`, and `tests/hook_events.rs` is untouched
(OF-4). The census allow-list goes from 21 entries to 11: the host half plus `src/cmd/hook/capture.rs`.

## Touchpoints
- 5 new files: `src/cmd/hook/capture.rs`, and `crates/viola-agent/src/{hook,screen,send,live}.rs`.
- 21 files to modify, among them:
  - the 11 owed session-path files;
  - 7 adapter files;
  - the contract's `lib.rs`;
  - `tests/contract_agent_seam.rs` (the allow-list);
  - `tests/contract_bounded_readers.rs`: the two `--capture` rows' `file:` moves to `capture.rs`, with needles and
    witnesses unchanged. This is the one test whose PLACE moves; no expectation moves.
- Tests whose source moves but whose assertions don't:
  - the `hook.rs` units (contract handles for `HookEvent` variants);
  - the `gate.rs` and `classify.rs` tests (the literal oracles);
  - the `list.rs` tests (parse through the contract);
  - `send/test_support.rs`;
  - the capture-arm units, which move with the arms.

## Test commands
31 entries. Baselines for the 9 new entries:

| entry | baseline on the untouched tree | controls |
|---|---|---|
| 5 (adapter literal and listing cases) | green, 1 run | the new case is implement's red-before-green |
| 10 (`hook_events` minus the OF-4 case) | green, 7 run, 1 skipped | — |
| 11 (the owed files name no adapter) | red, its subject | must-pass green |
| 12 (`deliver` keeps `notify`) | green, 1 | must-fail red |
| 13 (contract manifest: no tracing, vt100, state, channel or tokio) | green, 0 | must-fail red |
| 14 (`--diff-filter=M` guard) | red on an empty diff | must-pass green, must-fail red |
| 15 (added/removed guard) | green | must-fail red, untracked and staged |
| 16 (consumers untouched) | green | must-fail red twice |
| 21 (host read) | recorded | — |

Controls are in `.andromeda/runs/2026-12-01T01-58-53Z-phase/controls-p5.md`, over a scratch clone at fd5feb05.

**Entry 15 was re-spelt during the review.** Its first form missed an untracked added test, a green control on an
input it had to fail. It now also reads `git ls-files --others --exclude-standard`, and entry 16 does the same. The
whole check set was re-run after the edit.

**The OF-4 case:** entry 10 filters it out. The integration layer, pre-push and CI still run it. A red on that ONE case
alone is recorded beside `cry-q23354ui` and is never re-run for green.

## Acceptance criteria and each entry's must-fail reading
1. **Session paths through the contract.** Census entry 8, plus probe 11.
   - Must-fail: implement's `seam-allow` control on entry 8.
   - Must-pass and must-fail for 11: controls-p5.md.
   - Claims matrix#v3-01, PROVISIONAL.
2. **The adapter answers by literals.** Entry 5.
   - Must-fail: `hook-tier` and `live-status` at implement, both on entry 5, which is filtered to its two cases.
3. **The contract crate stays sync and viola-core-only.** Entries 13 and 18.
   - 13 must-fail: controls-p5.md.
   - 18's ban is proven to fire by entry 19, `deny-probes.sh`.
4. **A pure move.** Entries 4, 6, 7 and 9, plus guards 14 and 15.
   - Must-fail for 14 and 15: controls-p5.md.
   - Entries 4/6/7/9 are suites with no single must-fail reading of their own; the guards hold "no assertion changed".
5. **The whole suite.** Entries 22 to 24.
   - Suite layers: no must-fail reading of their own.
6. **The listing's consumers untouched.** Entry 16.
   - Must-fail: controls-p5.md.
7. **`deliver` keeps `notify`.** Entry 12.
   - Must-fail: controls-p5.md.
8. **CI green.** Entry 31 (operator): `verdict: green` on the pre-CI commit's run.

No entry is ended by a later step of the plan:
- the guards read `--diff-filter=M`, or added files tracked and untracked;
- the chunk adds no file under the guarded paths, so the pre-CI commit tracking `capture.rs` and the contract modules
  turns nothing red at the wrap.

## Controls (one-shot, implement's `gate.py control`)
Each runs with `--timeout 900` on its own case. A timeout would NOT read the guard as held.

| id | entry | case |
|---|---|---|
| `seam-allow` | 8 | `only_the_named_files_name_the_claude_adapter` |
| `hook-tier` | 5 | `claude_adapter_answers_as_its_literals` |
| `live-status` | 5 | `claude_live_rows_keep_pid_session_and_status` |

## Concretization preview (the never-weaken checkpoint)
- **v3-01, current acceptance:** «Every agent-specific decision a wrapped session makes is reached through the one
  adapter seam: no crate outside the adapters names a Claude behaviour, the MCP server included, and the Claude adapter
  alone answers for claude sessions.»
- **Proposed, PROVISIONAL on OF-1 (inputs#I2):** «Every agent-specific decision a wrapped session's paths make is
  reached through the one adapter seam, the `viola_agent::Agent` contract. That covers start, hook events, dialog
  classification and answer body, send readiness, confirmation and post-conditions, the live-session listing and MCP.
  Outside `crates/viola-agent-claude` and `crates/viola-e2e`, only the 11 files of `CLAUDE_ADAPTER_NAMERS` name the
  adapter: the Claude host half (`src/agent.rs`, verify, the version gate, auto-verify, the trust record, the
  marketplace, the fake agent, the tracing target list, the hook capture arm). This is held by
  `only_the_named_files_name_the_claude_adapter`. `viola-mcp` depends on the contract alone. The Claude adapter alone
  answers for claude sessions (`claude_adapter_answers_as_its_literals`).»
- **This NARROWS the acceptance.** It is the provisional reading, not the cap's sentence. The claim's note lists,
  verbatim, what the strict reading would still fail:
  1. The root `viola` crate names `viola_agent_claude` in the 11 host-half files and depends on it normally in the root
     `Cargo.toml`.
  2. 10 files under `tests/` name it.
  3. The test-only `viola-e2e` names it.
  4. `plugin/hooks/hooks.json` and the diagnostics `hook_event` enum carry Claude's ten hook words.
  5. The root log words `claude-agents-json` and `agents-probe` stay.

  The note also names the census's blind spot: by construction it walks neither `tests/` nor the root manifest.
  Because a learning bars refining a cap down to what was built, the narrowing is shown here for the word. It is not
  written as verified.

## The census line, for the operator's answer (not made here, inputs#I2)
Adding one line to `walked()` in `tests/contract_agent_seam.rs`, `rs_files(&root().join("tests"), &mut sources);`,
would make the census walk `tests/`. It would then read red at once:
- 10 test files name the adapter;
- the census file itself spells both crate names;
- the root manifest would need `manifests.push(root().join("Cargo.toml"))` beside it.

## Refusals met in this run (each with its letter line)
- **bash-guard**, «Blocked: a cat/tee heredoc with a file target …». At the new-session released-caps query: re-issued
  once as a Write-tool script.
- **bash-guard**, «Blocked: cd (…) moves the session cwd …». At P3's rows-file grep: re-issued as a subshell.
- **bash-guard**, «Blocked: a pipeline tool's output piped into a filter …». At P5's baseline loop: re-issued bare.
- **stamp-ahead hook**, «Stamp ahead of the clock: 2026-12-01T02:40Z (+3 min) written to …founder-forks.md …». At P4:
  the stamp was re-read from `date -u` and corrected.

## Landed
- `landed 2026-12-01-hook-and-readiness-seam/plan rev 3 · 0 new · 2 revised · 0 retired · 108 kept · tx 6126`
- `landed 2026-12-01-hook-and-readiness-seam/scope rev 4 · 0 new · 1 revised · 0 retired · 20 kept · tx 6127`

  Validation-1 amended the `cry-q23354ui` bullet: decided at P4, neither arm, OF-4.

## Beyond the plan
- **OF-4.** The hook-order red (`cry-q23354ui`) is the operator's fork, written to
  `.andromeda/runs/2026-12-01T01-58-53Z-phase/founder-forks.md`. At this chunk's wrap the carry is re-pinned to the
  entry that takes his answer (inputs#I2).
- **A residual to pin at the wrap.** The product race: the wrapper's turn and wheel logic reads the order of two
  closely spaced hooks' appends, which can land reversed. Unmeasured live; owned by OF-4's answer (arm A mends it).
- **OF-1's census blind spot.** The one line above, for the operator's answer. No route entry is minted for it here.

OF-2 and OF-3 stand untouched (`cry-ri2yyham`, `cry-gefgqk4y`).

Apply? (yes / review / cancel)
