@leaf_group group=test-plan+obs-plan
@leaf_read leaf=.claude/rules/observability.md lines=47
last: - 2026-11-28: A new `ObsEvent` moves three lists, not two: b
@leaf_edit n=1 leaf=.claude/rules/observability.md line=41 class=omission
leaf-text: under `--origin`, `run.window` (its one field `outcome`, never an address, pid or workspace) follows the trust step, before `state.snapshot_write`;
source: ctr-fcxwcpqn «A start with no window step whose hyprctl resolves opens run.window after the trust step, before state.snapshot_write, around its one compositor clients read, bounded by the seam's one read deadline and never polled»
replace-with: under `--origin`, `run.window` (its one field `outcome`, never an address, pid or workspace) follows the trust step, before `state.snapshot_write`; a start with no window step whose hyprctl resolves opens `run.window` there too, around its one compositor clients read, bounded by the seam's one read deadline and never polled (a start with no resolved hyprctl opens none);
@leaf_edit n=2 leaf=.claude/rules/observability.md line=41 class=stale
leaf-text: and the window line a start under `--origin` writes after its launch line
source: ctr-gmy57lae «A start made under --origin, or a start with no window step whose read found its window, writes one window line {address, workspace, placement, origin} with source wrapper after its launch line»
replace-with: and the window line a start under `--origin`, or a start with no window step whose read found its window, writes after its launch line (a start whose read found nothing writes none)
