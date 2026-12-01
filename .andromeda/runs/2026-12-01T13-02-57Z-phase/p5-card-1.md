# P5 review card 1 — «Launch profile per adapter» (`2026-12-01-launch-profile-per-adapter`)

Written 2026-12-01T13:56:52Z. Plan rev 5 (tx 6357), research rev 3 (tx 6355), scope rev 3 (tx 6345).

**Read the plan** at `.andromeda/cache/docs/2026-12-01-launch-profile-per-adapter/plan.md`, a render of
`doc:2026-12-01-launch-profile-per-adapter/plan` you can open in an editor. No plan file stands in the chunk's folder.
Writing in that file changes no record until a `put`. `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/rec.py
diff --root . 2026-12-01-launch-profile-per-adapter` shows the chunk's records as a diff.

## Goal
- **The declaration.** The agent contract carries one optional declaration: the model and effort flag words and the
  default pair (`Option<LaunchFlags>`). It replaces today's mandatory `default_pair`, `launch_flags` and
  `launch_args`. Claude declares `--model`, `--effort` and `DEFAULT_PAIR`, so a claude start's argv is byte-for-byte
  what it was.
- **The two-tier strip.** The strip is composed at `src/agent.rs` from two tiers:
  - the adapter's own set;
  - viola's every-adapter floor, which is every inherited `CLAUDE*` name (fork B, `inputs#I2`). Its names stay in
    `viola-agent-claude` (fork A).
  - `claude_env_keep` is Claude's own: a claude child keeps a kept name, any other adapter's child keeps none
    (`inputs#I3`).
- **The start.** It goes through `adapter_of(launch.agent)`.
- **The model word.** It grows by `/` and `:` (fork C, `inputs#I2`).
- **What is not touched.** Program resolution on `run`, `open` and `up` is not touched.

## Touchpoints (16, no new file)
Product:
- `crates/viola-core/src/lib.rs`
- `crates/viola-agent/src/lib.rs`
- `crates/viola-agent-claude/src/adapter.rs`
- `src/agent.rs`
- `src/run/launch.rs`
- `src/run/mod.rs`
- `src/cmd/run.rs`
- `src/run/switch.rs`
- `schemas/config.v1.json`

Tests moved off `a/b`:
- `src/cmd/revive.rs`
- `src/cmd/adopt.rs`
- `crates/viola-state/src/board.rs`
- `tests/cli_controls_not_disableable.rs`

New witness cases:
- `tests/path1_run_start.rs`
- `tests/cli_open.rs`

## Test commands (26 entries; the fence parses)
| Entries | What runs |
|---|---|
| 1-2 | fmt and clippy |
| 3 | the sync crates' check |
| 4-7 | the core, state, contract and Claude adapter crates, each whole |
| 8 | the root binaries' units |
| 9 | 11 e2e binaries (the two arrival witnesses, `tui_env_strip`, and the start neighbours) |
| 10 | the five census suites |
| 11-12 | the preservation guards |
| 13-15 | `cargo deny`, the sole-root tokio ban, `deny-probes` |
| 16 | the host read |
| 17-19 | the harness unit, integration and e2e layers |
| 20-22 | the operator boot smoke (`profile-smoke`): boot, status, cleanup |
| 23 | pre-push |
| 24 | hygiene |
| 25 | push |
| 26 | `ci.py` |

Not run: no live leg, no real CLI, no window, no mutation run (`inputs#I1`).

## Refusals met in this run, each with its letter line
1. **The Bash guard refused** `gate.py run … | grep -E …`, a pipeline tool's output piped into a filter.
   - The letter line: «A tool's stdout is never sent to a file and its output never through a filter: the Bash guard
     refuses a redirect, a `tee`, and a pipe into head, tail, grep, cut, sed or awk» (phase SKILL.md, Setup 1).
   - It was re-issued once, bare, and ran.
2. **A usage refusal, exit 2:** `rec.py find --text "--plugin-dir"` (argparse read the value as a flag).
   - It was re-issued as `--text=plugin-dir`. This is no letter line: the argparse rule, not a guard.

## Landed
- `promoted 2026-12-01-launch-profile-per-adapter · chk-wpgji2fx · Launch profile per adapter · tx 6340`
- `landed 2026-12-01-launch-profile-per-adapter/plan rev 5 · 0 new · 2 revised · 0 retired · 88 kept · tx 6357`
- The snapped inputs:
  - `inputs#I1`: the directive.
  - `inputs#I2`: the P3 answers.
  - `inputs#I3`: the keep-list fork, the operator's own word.
- The run's agent outputs land after your word (P5 step 5, `rec.py outputs land`). Its `landed … tx` line comes with
  the report.

## The remove-the-guard controls (implement's one-shot `gate.py control`, `--timeout 900`)
Each id is at most 16 characters, and each edit removes one line and still compiles: the model predicate is three `&&`
clauses on their own lines, and the keep rule is one `matches!` statement.

| id | removes | case it reads red |
|---|---|---|
| `model-class` | the class clause of `is_model_word` | `model_word_takes_the_closed_shape` |
| `model-first` | the first-byte clause | `model_word_takes_the_closed_shape` |
| `model-len` | the 64-byte clause | `model_word_takes_the_closed_shape` |
| `floor-keep` | the `matches!` keep statement (the floor honours the keep list for every kind) | `floor_without_the_keep_list_removes_every_claude_name_kept_or_not` |
| `floor-join` | the floor's join into the child's plan | `child_strip_joins_the_adapter_set_and_the_floor_once_each` |

## Every acceptance entry's must-fail reading
- **v3-06, the validator.**
  - The `/` and `:` rows and the 512-case property read red before step 1 lands, because the old class refuses them.
    That is implement's red-before-green; the core entry is green on the untouched tree, the crate whole.
  - Each refused class has its control:
    - uppercase, `_`, `@`, whitespace and a control byte: `model-class`;
    - a leading digit, `-`, `/` or `:`: `model-first`;
    - 65 bytes: `model-len`.
- **v3-06, arrival.** `path1_run_start_hands_a_provider_model_word_as_one_argv_element` and
  `open_hands_a_provider_model_word_as_one_terminal_argv_element` read red on the old grammar: clap refuses
  `ollama/qwen2.5:7b` with exit 2 before any spawn. That is implement's red-before-green; entry 9 is green on the
  untouched tree.
- **The declaration.**
  - The two no-flags cases cannot compile before step 3 lands, so they are red-before-green.
  - The claude argv is held by the existing literal `child_launch` cases and `path1_run_start_hands_the_default_pair`.
- **The strip.**
  - `floor-keep` and `floor-join`, above.
  - On a live child, `tui_env_strip` with its own floor-keeping oracle (test-plan ·
    decision/strip-control-oracle-keeps-guarded-names).
- **Resolution (kept, not claimed).** The existing `resolve_program`, `cli_open` and `cli_up` cases, each held by its
  own standing guard.
- **The preservation guards.** Their readings are in `.andromeda/runs/2026-12-01T13-02-57Z-phase/controls-p5.md`, read
  over a `--shared` clone at 73919844:
  - Entry 11 (`--diff-filter=M`):

    | input | reading |
    |---|---|
    | untouched tree | red, empty last line |
    | the five named files modified | green |
    | `tests/hook_events.rs` modified too | red |

  - Entry 12 (added, deleted, renamed, copied, or untracked):

    | input | reading |
    |---|---|
    | untouched tree | green, no output |
    | an untracked `tests/stray_case.rs` | red |

## Preservation guards
- **Entry 11** reads `--diff-filter=M` over `tests fuzz plugin schemas crates/viola-e2e crates/viola-mcp
  crates/viola-state crates/viola-channel crates/viola-hyprland crates/viola-pty`.
  - Every step-edited file inside that read is named in its expected last line. The read holds no file a step edits
    beyond those five.
  - The product files the steps edit (core, contract, Claude adapter, `src/`) lie outside it.
- **Entry 12** reads added, deleted, renamed and copied files (`ADRC`) and the untracked files over `src crates tests
  fuzz plugin schemas scripts`.
  - Its expected last line is `no output`, and no step adds a file.
  - It reads no modification, so it lists no edited file.
- Neither guard asserts a state a later step ends: both run after every step.

## Lists derived from a pattern, checked against the printed hits
- **`grep -rn 'a/b' src crates tests --include=*.rs`:** 22 hits in 12 files, read whole at P5.
  - 5 changed:
    - `src/cmd/revive.rs:765`
    - `src/cmd/adopt.rs:286`
    - `tests/cli_controls_not_disableable.rs:871`
    - `crates/viola-state/src/board.rs:1376`
    - `crates/viola-core/src/lib.rs:764`
  - 17 no-change: the name validator's table, link, harness and log names, and trust, marketplace and transcript paths.
  - Correction: the take-up's count came from a view cut at ten lines. The whole read found `board.rs:1376`, a board
    row that would turn green under the grown grammar. It joined step 2 and the touchpoints, the guard's expected list
    grew by it, and entry 5 (the state crate) was added and baselined green.
- **`grep -rn 'default_model.*[/:]' tests`:** 1 hit, `tests/cli_controls_not_disableable.rs:871`.
- **`grep -rn 'DEFAULT_PAIR' tests`:** 11 lines in 5 files; those lines stay as written.

## Capabilities: what the chunk claims, beside the ledger's line
- **v3-06 — claimed** (after your word, `matrix.py claim`).
  - The ledger's acceptance: «A provider-prefixed tag and a local tag with a colon are accepted and reach the session
    as one argument; an identifier with whitespace, a control character, an uppercase letter or past the length bound
    is refused.»
  - The concretised line: «`is_model_word` accepts `ollama/qwen2.5:7b`, `openrouter/anthropic/claude-sonnet-4`,
    `a/b`, `m:1` and a 64-byte word holding `/` and `:`, and refuses an uppercase letter, `_`, `@`, a space, a tab, a
    control byte, 65 bytes, a leading digit, `-`, `/` or `:` and the empty word (`model_word_takes_the_closed_shape`;
    the 512-case `model_word_prop_takes_exactly_the_closed_class`). Each refused class is held by its control
    (`model-class`, `model-first`, `model-len`). A `viola run --model ollama/qwen2.5:7b` start over the fake agent
    hands its child `--model` followed by the one element `ollama/qwen2.5:7b`, read byte-exact from
    `/proc/<child_pid>/cmdline`, and records it on its `launch` line and snapshot; `viola open --model
    ollama/qwen2.5:7b` puts it as one element on the terminal's argv.»
  - It is not weakened: every class the ledger names is refused, and «reach the session» is read on the child's own
    argv. The session is the fake agent's child, as `inputs#I2` asks: no real CLI.
- **v3-05 — not claimed** (`inputs#I2`); it stays pooled with a dated note written at step 4, naming what was built:
  - clause 1, the declaration: unit tier only;
  - clause 3, Claude's set and the every-adapter floor, the keep list Claude's own;
  - clause 4, resolution kept unchanged;
  - waiting for a second adapter: clause 2 (a non-Claude start with no Claude flag) and the `ANTIGRAVITY_*` strip;
  - a shimmed CLI under Hyprland and after `up` waits for a live window (`inputs#I1` forbids one).

## Expected amendments (wrap)
The operator's own answers (`inputs#I2` forks B and C, `inputs#I3`) carry pattern `rul-bznresq5`: the wrap halts once,
as one answer card.

| Change | Rows |
|---|---|
| The model word grows by `/` and `:` | (architecture · contract/model-word/format), (security-plan · decision/launch-flags-checked) |
| The pair is handed only for a declaring adapter; `DEFAULT_PAIR` is Claude's declared default | (architecture · contract/child-argv/launch-pair), (architecture · decision/default-launch-pair) |
| The every-adapter `CLAUDE*` floor, the keep list Claude's own | architecture r8-identity-floor, child-env-claude-strip and claude-env-stripped-from-child; security-plan r8-claude-env-strip and contract/config-json/claude-env-keep; obs-plan claude-env-strip; test-plan claude-env-strip |

## Technical leans shown for your eye (no fork)
- **An adapter that declares no flags** is refused at the start with the existing `internal-error`, and at a switch
  with the channel's existing `-32603`. No new refusal word, and no kind of the closed set reaches it.
- **These keep Claude's own strip:** `revive`'s and `adopt`'s argument checks, the hyprctl and `claude agents` reads,
  the version gate and verify.

## Beyond the plan
| # | Proposal | Owner |
|---|---|---|
| 1 | The `launch` line and pair of an adapter that declares no flags (this chunk builds only the refusal arm no kind reaches) | «Generic worker start» (carry `cry-fjodflxs`, by its working-route title) |

Apply? (yes / review / cancel)
