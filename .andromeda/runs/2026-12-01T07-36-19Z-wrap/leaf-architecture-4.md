@leaf_group group=architecture-4
@leaf_read leaf=.claude/rules/events.md lines=40
last: - 2026-10-16: A snapshot field that a reader expects once an
@leaf_edit n=1 leaf=.claude/rules/events.md line=16 class=stale
leaf-text: `launch` `{model, effort}` (both strings, `source: wrapper`,
source: ctr-xw4xo2fx «contract/event-data/launch · event data · `launch` — `{model, effort, agent}`, all strings, with `source: wrapper`.»
replace-with: `launch` `{model, effort, agent}` (all strings, `source: wrapper`,
@leaf_edit n=2 leaf=.claude/rules/events.md line=16 class=omission
leaf-text: appended once at every start, after `lineage`, and once at every switch, after the old child is reaped and before the respawn)
source: ctr-yemjpoxs «The wrapper appends `launch` with `source: wrapper` once at every start, after `lineage`, carrying the start's agent kind, and once at every switch, after the old child is reaped and before the respawn, ca»
replace-with: appended once at every start, after `lineage`, carrying the start's agent kind, and once at every switch, after the old child is reaped and before the respawn, carrying the recorded kind, an absent one as claude)
@leaf_edit n=3 leaf=.claude/rules/events.md line=30 class=stale
leaf-text: a `launch` line with a non-string member reading none
source: ctr-wjadxiye «a replay rebuilds it from the log, the last `launch` line replacing the held value, a non-string model or effort reading none, a non-string agent left out.»
replace-with: a `launch` line with a non-string model or effort reading none and a non-string agent left out
