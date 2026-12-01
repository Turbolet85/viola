# Revision 1 — the controls of the two re-pointed guard entries (check 4 (9))

The scratch clone: `git clone --shared` of the project at HEAD `a4c8e4e6099902d5d53b3a326e02358b7ab8ca79`, in
`$TMPDIR/claude-1000/-home-turbolet-dev-projects-viola/27701ae0-6ed6-49ab-97f6-36bac3ff3898/scratchpad/ctl-clone`.
Each entry fired as itself: `gate.py run --chunk 2026-12-01-hook-delivery-waits-for-the-append --docs-root . --project-root {clone} --only 9,10`,
with no run dir. Each input was an appended `// control` line, left uncommitted in the clone.

| firing | clone input | entry 9 (the modified set) | entry 10 (the preservation guard) |
|---|---|---|---|
| unmodified (2026-12-01T09:58:15Z) | none | red · last line '' (the clone holds none of the tree's uncommitted edits) | red · last line '' |
| must-pass (09:58:21Z) | `crates/viola-channel/src/client.rs`, `src/cmd/hook.rs`, `tests/hook_agent_kind.rs` modified | **green** · exit 0 | **green** · exit 0 |
| must-fail (09:58:25Z) | the three above plus `src/cmd/run.rs` and `tests/hook_events.rs` | **red** · last line 'crates/viola-channel/src/client.rs,src/c… (111 chars)' | **red** · last line 'tests/hook_agent_kind.rs,tests/hook_even… (45 chars)' |

The baseline runs on the tree (this run's trail `gate-2026-12-01-hook-delivery-waits-for-the-append.json`, entries 9 and
10) read red. The tree carries the stopped implement run's two edits and not yet step 6a's test mend: 9 read
`crates/viola-channel/src/client.rs,src/cmd/hook.rs` and 10 read ''.
