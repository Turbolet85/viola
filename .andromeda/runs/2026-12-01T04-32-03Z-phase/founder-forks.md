# Founder forks — «Agent selection and kind» (`2026-12-01-agent-selection-and-kind`), phase P3

Written at the end of P3 (the operator away, no dialog: inputs#I1). Each fork's most reversible arm stands
PROVISIONAL until his own word; the plan (P4) is written on it, and the P5 card names it again.

## K1 — does a `claude` start write its kind?

The route line asks for «kind in snapshot and events log» (v3-04: «a started instance's log and snapshot name its
agent kind»); the directive asks that every existing `claude` test stays green with no expectation edited (inputs#I1,
item 1). The two cannot both hold whole: the start's line kinds are pinned exactly in 8 places and the launch line's
data in 4 (research §Sweeps: test_cases_start.rs:29/121, path1_run_start.rs:210/220, cli_adopt.rs:167, cli_up.rs:438,
cli_revive.rs:800, test_cases.rs:692/716/719/735, cli_instance_state.rs:65/226).

- **Arm B — PROVISIONAL (the most reversible): the kind is absent for `claude`.** The launch line and the snapshot's
  `launch` carry an `agent` member only for a kind other than `claude`; absent reads `claude`, for an older log and a
  new `claude` start alike. Price: no `claude` byte changes, no `claude` expectation edited; one catalog expectation
  moves (the `launch` row of `KIND_TABLE` in crates/viola-core/src/lib.rs:690 gains the key). v3-04 is not claimed:
  no start of this entry writes a kind (only `claude` starts), so «names its kind» is met only by absence — a
  narrowed acceptance, shown, never claimed. Reversible: writing `"agent":"claude"` later is additive (no `v` move).
- **Arm A: every start writes its kind, `claude` included.** Price: v3-04's writer side provable now; every pin above
  that compares the launch data or the snapshot's `launch` is edited (at least 6 expectations), against item 1 of the
  directive. Less reversible: removing the key later is a removal (decision/protocol-version-bump-rule).

## K2 — what `--agent generic` and `--agent agy` do before their adapters land

- **Arm ii — PROVISIONAL (the most reversible): the flag's closed set grows entry by entry.** This entry accepts
  `--agent claude` alone; `generic` and `agy` are clap's usage refusal on `run` and `open` (exit 2, before anything is
  read) and a silent exit 0 on `hook` (src/main.rs:54). Their entries («Generic worker start», «`agy` declarative
  profile») add each word with its adapter. Price: no refusal word, exit code, hint or catalogue row is minted; it is
  narrower than the route line's `claude|generic|agy`; v3-02 («each accept the three agent choices») is narrowed and
  not claimed here — its remaining legs need an owner, those two entries.
- **Arm i: all three words parse; `generic` and `agy` are refused with a closed refusal word.** Price: inside the
  route line's words, but it mints a refusal word, an exit or a code with its own hint (decision/hint-for-every-cause,
  tests/cross_exit_causes.rs, NOT_ERROR_BODIES, contract/cli-refusal/json, decision/json-one-document-no-hint), a word
  that leaves again when the adapters land (the closed-word-leaves-with-its-emitter rule); v3-02 is still not met
  («accept» is refused).

## The widening both arms carry

`--agent` joins `viola open`'s closed argument allowlist (decision/open-closed-argument-allowlist,
contract/cli-verbs/open) and `viola run`'s checked launch flags (decision/launch-flags-checked,
decision/cli-input-trust-boundary): rows the operator ratified on 2026-11-27. Under K1 B with K2 ii the open argv to
the spawned `viola run` is unchanged (a `claude` agent passes no flag), so nothing new crosses; the allowlist still
grows by one flag. Escalate rows reached: rul-r74hshif, rul-p2zl2kgl (a widening halts for his live answer).
