@leaf_group group=obs-plan
@leaf_read leaf=.claude/docs/obs-summary.md lines=76
last: **Full plan:** `.andromeda/obs-plan.md`. Path-scoped rules: 
@leaf_read leaf=.claude/rules/observability.md lines=47
last: - 2026-11-28: A new `ObsEvent` moves three lists, not two: b
@leaf_edit n=1 leaf=.claude/rules/observability.md line=14 class=omission
leaf-text: **Library:** tracing in every instrumentable crate;
source: dec-2xldz5eq «decision/viola-agent-emits-no-telemetry · viola-agent emits no telemetry — The viola-agent crate, the sync and Tokio-free agent adapter contract, emits no log line and no span and has no log target of its own.»
replace-with: **Library:** tracing in every instrumentable crate (`viola-agent`, the sync and Tokio-free agent adapter contract crate, emits no log line and no span and has no log target of its own);
