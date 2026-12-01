@leaf_group group=test-plan+obs-plan
@leaf_read leaf=.claude/rules/observability.md lines=48
last: - 2026-11-28: A new `ObsEvent` moves three lists, not two: b
@leaf_edit n=1 leaf=.claude/rules/observability.md line=25 class=omission
leaf-text: a new value needs an obs Decisions Log entry and a `schemas/diag-line.v1.json` update.
source: dec-5evhfogo «A hand-maintained JSON Schema of the process-log line is committed, and its event, process, parser and hook-decision detail enums must each equal the code's ObsEvent variants and closed literals»
replace-with: a new value needs an obs Decisions Log entry and a `schemas/diag-line.v1.json` update. That schema's event, process, parser and hook-decision detail enums must each equal the code's `ObsEvent` variants and closed literals (a tests-owned check), and a closed word enters it only with its emitter.
