# P5 controls — 2026-11-30-version-done-check (check 4 (9)), read 2026-11-30T19:27Z

Scratch clone: `git clone --shared` of the project at HEAD 2a15c0824, at `$TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/a3a8d3f8-f997-4781-b1a4-c86f9b7683f3/scratchpad/clone3`, fired through
`gate.py run --chunk 2026-11-30-version-done-check --docs-root . --entry {n} --project-root {clone}`.

- entry 3, clone unmodified: `3 probe red · exit 1 ✗ (exit 0) · exit 0 · 0.0s · 2 B → 3.log` — the same reading as the tree (count 1).
- entry 3, clone with `tests/cli_focus.rs`'s `libc::kill(member, libc::SIGKILL);` replaced (the subject as Part A builds it):
  `3 probe green · exit 1 · 0.0s · 2 B → 3.log` — the must-pass reading.
- entry 8, clone with the pin moved to `assert_eq!(RELIED_COUNT, 28);` (the input it must fail on):
  `8 probe red · exit 0 ✗ (exit 1) · exit 1 · 0.0s · 2 B → 8.log`; on the tree green (`exit 0`, last line 1).

Typed as the tool types an entry (`/usr/bin/bash -o pipefail -c '{run}'` from the root; a script, `$TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/a3a8d3f8-f997-4781-b1a4-c86f9b7683f3/scratchpad/mustpass15.sh`), the
operator entries whose literal was copied from a raw text:
- entry 15 (matrix#v2-28) must-pass: `1`, exit 0; must-fail (a run kind that does not stand): `0`, exit 1.
- entry 16 (matrix#v2-31) must-pass: `1`, exit 0; must-fail (an absent snapshot): exit 2.
- entry 17 (matrix#v2-30) must-pass: `1`, exit 0.
