@leaf_group group=test-plan-2
@leaf_read leaf=.claude/rules/observability.md lines=47
last: - 2026-11-28: A new `ObsEvent` moves three lists, not two: b
@leaf_read leaf=.claude/rules/testing.md lines=135
last: - 2026-11-28: In a `viola console` keystroke case, a lone ES
@leaf_edit n=1 leaf=.claude/rules/testing.md line=29 class=omission
leaf-text: since that is what it measures.
source: dec-pp7z36mg «decision/pty-key-after-screen-stands · PTY keys given only once the previous screen stands — A PTY test's key reader gives each key only once the previous mode's screen stands, under a bounded deadline and never a sleep.»
replace-with: since that is what it measures; a PTY test's key reader gives each key only once the previous mode's screen stands, under a bounded deadline and never a sleep (a lone ESC read together with the next key decodes as one Alt sequence).
