@leaf_group group=architecture+security-plan+obs-plan
@leaf_read leaf=.claude/docs/gotchas.md lines=149
last: - For architectural decisions and their rationale, see `doc:
@leaf_read leaf=CLAUDE.md lines=136
last: <!-- USER:session-learnings end -->
@leaf_edit n=1 leaf=CLAUDE.md line=13 class=omission
leaf-text: the workspace library crates `viola-core`, `-pty`, `-channel`, `-state`, `-agent-claude`, `-mcp`, `-hyprland` and the test-only `viola-e2e`
source: nam-o74ftpqd «name/crate/viola-agent — viola-agent»
replace-with: the workspace library crates `viola-core`, `-pty`, `-channel`, `-state`, `-agent`, `-agent-claude`, `-mcp`, `-hyprland` and the test-only `viola-e2e`
@leaf_edit n=2 leaf=CLAUDE.md line=25 class=omission
leaf-text: - **`viola-agent-claude`** — the only crate that knows Claude
source: dec-lsinj3df «viola-agent, the agent adapter contract crate, is sync and std-only and depends only on viola-core and third-party crates; the root bin, viola-agent-claude and viola-mcp depend on it.»
replace-with: - **`viola-agent`** — the agent adapter contract crate: sync and std-only, depends on `viola-core` alone among viola crates; holds dialog response parsing, the closed dialog kind and answer behaviour enums and the typed-text line-ending normalisation, which adapters re-export; emits no log line or span; **`viola-agent-claude`** — the one adapter of the agent contract and the only crate that knows Claude
@leaf_edit n=3 leaf=CLAUDE.md line=26 class=omission
leaf-text: the only product crate that enables Tokio, on `viola-channel`'s `tokio` feature, and takes no serde
source: dec-utywhvbc «on tokio and on the agent contract crate viola-agent, has no normal dependency on the Claude adapter crate viola-agent-claude, and takes no serde.»
replace-with: the only product crate that enables Tokio, on `viola-channel`'s `tokio` feature; depends on the agent contract crate `viola-agent`, has no normal dependency on `viola-agent-claude`, and takes no serde
@leaf_edit n=4 leaf=CLAUDE.md line=87 class=omission
leaf-text: (`pty · channel · state · agent-claude · mcp · hyprland` around `core`)
source: nam-o74ftpqd «name/crate/viola-agent — viola-agent»
replace-with: (`pty · channel · state · agent · agent-claude · mcp · hyprland` around `core`)
