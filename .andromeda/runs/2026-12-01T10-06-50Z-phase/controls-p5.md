# P5 check 4 (9) controls — revision 2 (entries 8, 9, 10)

Each fired AS THE ENTRY, `python -X utf8 ~/.claude/skills/andromeda-tools/scripts/gate.py run --chunk 2026-12-01-hook-delivery-waits-for-the-append --docs-root . --entry {n} --project-root {clone}`, no `--run-dir`, over a `git clone --shared` of the project at HEAD `a4c8e4e60` in the session scratchpad (`$TMPDIR/{scratchpad}/ctl-a`, `$TMPDIR/{scratchpad}/ctl-b`); each input an appended comment line left uncommitted in the clone. Script: `$TMPDIR/{scratchpad}/controls.sh`.

| entry | clone · input | role | line |
|---|---|---|---|
| 8 | ctl-a · unmodified (the base's two sites: `crates/viola-channel/src/client.rs:481`, `src/cmd/hook.rs:442`) | must-pass (the count form over the subject's shape) | `8 probe green · exit 0` (last line 2) |
| 9 | ctl-a · unmodified | the clone reads what the empty input reads | `9 probe red · last line … ✗ (last: '')` |
| 9 | ctl-a · `src/cmd/hook.rs`, `tests/cli_open.rs`, `tests/hook_agent_kind.rs` modified | must-pass | `9 probe green · exit 0` |
| 10 | ctl-a · the same three modified | must-pass | `10 probe green · exit 0` |
| 9 | ctl-a · plus `src/cmd/run.rs` and `crates/viola-channel/src/client.rs` modified | must-fail | `9 probe red · last line … ✗ (last: 'crates/viola-channel/src/client.rs,src/c…')` |
| 10 | ctl-a · plus `tests/hook_events.rs` modified | must-fail | `10 probe red · last line … ✗ (last: 'tests/cli_open.rs,tests/hook_agent_kind.…')` |
| 8 | ctl-b · a third `.notify(` caller appended to `src/cmd/send.rs` | must-fail | `8 probe red · last line '2' ✗ (last: '3')` |

The must-fail of entry 8 on the other side, a count below 2, is the tree as the stopped run left it (`Client::notify` and
its two callers gone): `8 probe red · exit 0 ✗ (exit 1)`, last line `0`, this run's baseline firing.
