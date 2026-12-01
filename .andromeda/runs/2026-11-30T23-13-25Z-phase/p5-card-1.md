# P5 review card 1 — 2026-11-30-agent-adapter-seam «Agent adapter seam» (Part 1 of a PROVISIONAL split)

For the driving overseer (the operator is away, inputs#I1). The plan's render, to open in an editor:
`.andromeda/cache/docs/2026-11-30-agent-adapter-seam/plan.md` (rev 3). No plan stands in a chunk's folder; writing in
that file changes no record until a `put`. A diff of the chunk's records:
`python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py diff --root . 2026-11-30-agent-adapter-seam`.

## Goal
A new sync crate `viola-agent` holds one `Agent` trait and the agent-neutral types (`AgentError` moved whole, `StripPlan`,
`Search`, `Response` + `DialogKind`, `typed_text` + `SUBMIT_TRIM`); `viola-agent-claude` implements it with a unit struct
`Claude` delegating to its unchanged free functions and re-exports every moved item at its old path; the root bin
reaches it through one module, `src/agent.rs`. The start side (run, revive, adopt, up, switch, open, focus, the console)
takes program, resolution, strip, plugin args/files, default pair, effort words, launch flags/args, resume flag/args and
the session-id check through the contract; `viola-mcp` drops `viola-agent-claude` for `viola-agent`. 12 steps, 32 files
(6 new, 26 modified), 35 gate entries, 11 criteria. **No capability is claimed** (inputs#I2): v3-01 stays pooled until
Part 2.

## Provisional forks (the operator's, his own word owed — `.andromeda/runs/2026-11-30T23-13-25Z-phase/founder-forks.md`)
- **OF-1** — v3-01 read as «every session path through the seam; a closed, named list of Claude host-side modules may
  name the adapter», proved by `CLAUDE_ADAPTER_NAMERS`, ONE constant in `tests/contract_agent_seam.rs`.
- **OF-2** — Part 1 alone. **Narrowed at P4**: the live-session listing (`claude agents --json`'s rows) moves to Part 2 —
  `AgentsRow` carries Claude's raw listing for verify's recorder and Claude's status words, so a neutral row type is a
  design of its own (plan §Constraints). So `src/cmd/list.rs` and `src/run/agents.rs` are not touched here, and revive's
  and up's listing lines stay on the allow-list's Part-2 class.
- **OF-3** (new, inputs#I3, delegate viola-overseer 2026-12-01T00:02:48Z) — the new crate `viola-agent` against the older
  `(architecture · decision/second-agent-sibling-crate)` («… the adapter trait is extracted into viola-core»); one module
  tree with deps core could take, so a move into core is a path change.

## Top acceptance criteria — each with its must-fail reading (baselines on the untouched tree)
| Criterion | Entry | Must-fail reading |
|---|---|---|
| `viola-agent` on the sync list, the sync crates check alone | 3, 4 | 4: `last line 0`, exit 1 (3 green: the five listed crates) |
| sole-root tokio ban and `cargo deny` pass | 20, 19 | 20: exit 1, no manifest |
| moved `Response` / typed-text cases run in `viola-agent` by name | 5, 6 | exit 101, no package (vacuous red: implement's red-before-green) |
| the cases left the Claude crate | 9 | last line `…hook.rs:1,…dialog.rs:1` |
| `claude_adapter_answers_as_its_literals` (literal oracles) | 7 | exit 4, 0 selected; `adapter-lit` control |
| only `CLAUDE_ADAPTER_NAMERS` name the adapter (walk ≥ 100 files) | 11 | exit 94, no binary; `seam-allow` control |
| MCP depends on the contract, not the Claude adapter | 11, 17 | 17: `last line 1` |
| deadline test moved, token-equal | 12, 13 | 12: exit 94; 13: `last line 1` |
| both census `PRODUCT_ROOTS` read the new crate | 15, 14 | 15: `…:0,…:0` (14 green, 127 tests) |
| no other tracked test, fuzz, rig or snapshot changes | 18 | empty last line; clone must-pass green, stray-edit must-fail red (`controls-p5.md`) |
| the whole existing suite green | 26-28 | none of its own: the preservation reading, its witnesses the rows above |
| CI green on the final HEAD | 35 | operator pass |

## The remove-the-guard controls (implement's one-shot `gate.py control`, `--timeout 900`, each on its filtered entry)
| id | File · the edit removes | Case | Entry |
|---|---|---|---|
| `seam-allow` | `tests/contract_agent_seam.rs` · the `"src/run/version_gate.rs",` line of `CLAUDE_ADAPTER_NAMERS` | `only_the_named_files_name_the_claude_adapter` | 11 (`binary(contract_agent_seam)`) |
| `adapter-lit` | `crates/viola-agent-claude/src/adapter.rs` · the `PLUGIN_DIR_FLAG` element of `plugin_args` | `claude_adapter_answers_as_its_literals` | 7 (filtered to that case) |
Each fails on its own assertion with no wait, so a `timeout` reading would not read the guard as held. No control for
the MCP manifest: removing the new edge breaks the build before any assertion; entry 17's count is its must-fail.

## Tests whose place or text changes (directive item 2, inputs#I1; T4, inputs#I2)
- The `Response` and typed-text unit cases move into `viola-agent`: names and bodies kept, `use` lines only.
- `mcp_call_deadline_sits_between_the_wrapper_bounds_and_the_client_read` moves from `crates/viola-mcp/src/tools.rs`
  lines 658-687 to `tests/contract_mcp_deadline.rs`, its assertions token-equal; implement's report shows the moved body
  beside the old. The old body, as it stands at 9cebcc926864:
  `assert_eq!(MCP_CALL_DEADLINE, Duration::from_secs(55)); assert_eq!(MCP_CLIENT_BOUND_READ, Duration::from_secs(120));
  assert_eq!(GATE_MAX_WAIT + COMPACT_CONFIRM_WINDOW, Duration::from_millis(48_500)); assert!(GATE_MAX_WAIT +
  COMPACT_CONFIRM_WINDOW < MCP_CALL_DEADLINE); assert_eq!(GATE_MAX_WAIT + CONFIRM_WINDOW_FALLBACK,
  Duration::from_millis(18_500)); assert!(GATE_MAX_WAIT + CONFIRM_WINDOW_FALLBACK < MCP_CALL_DEADLINE);
  assert_eq!(GATE_MAX_WAIT + PASTE_BOUND + COMPACT_CONFIRM_WINDOW, Duration::from_millis(53_500)); assert!(GATE_MAX_WAIT +
  PASTE_BOUND + COMPACT_CONFIRM_WINDOW < MCP_CALL_DEADLINE); assert_eq!(GATE_MAX_WAIT + PASTE_BOUND +
  CONFIRM_WINDOW_FALLBACK, Duration::from_millis(23_500)); assert!(Duration::from_millis(WAIT_CAP) < MCP_CALL_DEADLINE);
  assert!(MCP_CALL_DEADLINE < MCP_CLIENT_BOUND_READ);`
- `PRODUCT_ROOTS` in `tests/contract_error_bodies.rs` and `tests/contract_bounded_readers.rs`: 8 → 9 (one line each, a
  coverage widening so the new crate is not invisible to the error and reader censuses). No assertion moves.

## Touchpoints
New: `crates/viola-agent/Cargo.toml`, `crates/viola-agent/src/lib.rs`, `crates/viola-agent-claude/src/adapter.rs`,
`src/agent.rs`, `tests/contract_agent_seam.rs`, `tests/contract_mcp_deadline.rs`. Modified: `Cargo.toml`, `Cargo.lock`,
`scripts/sync-crates.txt`, the Claude crate's `Cargo.toml` / `lib.rs` / `dialog.rs` / `hook.rs`, `viola-mcp`'s
`Cargo.toml` / `tools.rs`, `src/main.rs`, `src/run/{mod,launch,switch,window}.rs`, `src/cmd/{run,revive,adopt,up,open,
focus,answer,send}.rs`, `src/cmd/run/test_cases.rs`, `src/console/action.rs`, the two census tests.

## Test commands (35 entries) and their baselines
fmt, clippy (seen green); the sync-crates check (green); entries 4-18 (the new subjects, red or vacuous as above; 8, 10,
14, 16 green: 806, 1608, 127, 96 tests); `cargo deny` (green); the deny-sync ban (red, no manifest); channel-tokio-free,
deny-probes, rmcp-features, orphans (green, 0.21 / 10.63 / 0.13 / 70.99 s); the host read (recorded); the harness's
unit, integration and e2e layers (seen green at the last wrap); the operator pass: the boot smoke
(`boot --session seam-smoke` mint, `status` read on that session, `cleanup`), pre-push, hygiene, the push
(`git push -u origin build/viola-0.3.0`, clean tree asserted; no upstream yet), `ci.py conclusion --sha HEAD --wait 1800`.
Not run: no round, no live entry, no live start, no real `claude`, no window, no mutation run.

## Mechanical checks (validation.md)
1 sections present · 2 every modify path exists, none a master, every Expected-amendments entry names a master · 3 new
paths creatable; the minted name `viola-agent` meets `decision/second-agent-sibling-crate` (OF-3) · 4 (0) the fence parses
(`gate.py run --dry-run`: 35 entries), (2) the boot smoke stands, (9) 23 entries baseline-run, entry 18's must-pass and
must-fail read over a clone · 5 no placeholder (planlint 0 hits) · 6 about 330 lines of prose · 7 graph consulted (3
queries) · 9 Platform issues `none` (no runner-only bullet; the one CI read is an operator entry) · 10 `inputs.py verify`:
I1, I2 unchanged, I3 a message, 0 uncited · 11 the smoke ends only its own session by name · 12 (d) the ten listed
«unchanged» phrases each name the untouched tree as a baseline, none a claim a step contradicts.
Validation-1: aligned with the scope under its own Sizing bullet (Part 1 alone); the listing's move to Part 2 is the
one narrowing, named above.

## What this window did that a reader should know (directive item 6)
- **Refusals, with the letter line followed:** the Bash guard refused (1) `cd` into a skill references dir and (2) `cd`
  into the gate log dir — «absolute paths … or a subshell» (host-linux.md §Paths), each re-issued with absolute paths;
  (3) a pipeline tool's output piped into `tail` — «a tool's stdout is never … through a filter» (SKILL.md Setup 1),
  re-issued bare. No other refusal.
- **Landed TXs so far:** promote 6046 · scope 6048, 6051 · research 6052, 6055 · plan 6056, 6058, 6060 · evolve 6049,
  6050, 6053, 6057. P5's `rec.py outputs land` line follows the word (step 5) and will be quoted then.
- **The live-start rule held:** no claude, agy, window, live arm or mutation run was started.

## Owed by the first wrap, beyond the chunk (inputs#I1 item 6)
- The operator's recorded word on security-plan `decision/switch-refusal-order` («Подтверждаю (Recommended)», the
  route's intake, 2026-11-30).
- The route's uncommitted files: `.andromeda/runs/2026-11-30T22-27-24-route/`, `viola-0.3.0/`, the master-route heading.
- The wrap says whether `decision/claude-first-no-adapter-trait` is retired or rewritten, by the letter's door (inputs#I2).

## Beyond the plan
| # | Proposal the word would approve that neither the plan nor a ledger write holds |
|---|---|
| 1 | A new working-route entry right after this one in Epoch 1, «Hook parsing and readiness behind the seam» (hook parsing, dialog mapping, readiness, send confirmation and the live-session listing through the contract; it carries v3-01's claim) — PROPOSED at this chunk's wrap for the operator's word, not minted by this phase (inputs#I2, OF-2). |
| 2 | The amendment of `(architecture · decision/second-agent-sibling-crate)` — PROPOSED at the wrap for the operator's own word, never made on the delegate's; until then the row stands with the contradiction named (inputs#I3, OF-3). |
| 3 | v3-01 left unclaimed by this chunk (no deferral, no note): its claim rides row 1's entry (inputs#I2). |

Apply? (yes / review / cancel)
