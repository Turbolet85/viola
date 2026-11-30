@leaf_group group=architecture-3
@leaf_read leaf=.claude/docs/services/viola.md lines=58
last: - `doc:architecture` · `.claude/rules/api.md` · `.claude/rul
@leaf_read leaf=.claude/docs/stack.md lines=66
last: 5. Commit as `chore: bump {tool} to {version}`
@leaf_read leaf=.claude/docs/workflow.md lines=67
last: This project uses a **reference-based** CLAUDE.md architectu
@leaf_edit n=1 leaf=.claude/docs/services/viola.md line=11 class=stale
leaf-text: (not every workspace member: viola-hyprland only as a dev-dependency)
source: dec-vepzu6fa «Compositor queries and dispatches go only through viola-hyprland's closed request set; the crate is sync and tokio-free and depends on viola-core alone among viola crates»
replace-with: and viola-hyprland, the one compositor seam through whose closed request set every compositor query and dispatch goes
@leaf_edit n=2 leaf=.claude/docs/services/viola.md line=34 class=stale
leaf-text: `role_of` files every first word but `run`, `revive`, `adopt`, `mcp`, `hook` and a leading `-` flag under `cli`
source: dec-yfvq2f3a «Every role's codes-only process log goes to its home-level role file under diagnostics (run, hook, mcp, cli or console ndjson).»
replace-with: `role_of` files every first word but `run`, `revive`, `adopt`, `mcp`, `hook`, `console` (its own `console` role file) and a leading `-` flag under `cli`
@leaf_edit n=3 leaf=.claude/docs/services/viola.md line=35 class=stale
leaf-text: `verify`'s nine child spawns are each logged
source: dec-uczlwirj «one agents --json read inside Run B and one print-mode sender, verify-sender, inside Run B's cross-session turn»
replace-with: `verify`'s ten child spawns, Run B's print-mode `verify-sender` among them, are each logged
