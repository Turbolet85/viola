@leaf_group group=security-plan-1
@leaf_read leaf=.claude/docs/security-summary.md lines=77
last: **Full plan:** `.andromeda/security-plan.md`.
@leaf_edit n=1 leaf=.claude/docs/security-summary.md line=29 class=omission
leaf-text: and `viola open`'s parent-window lookup at most 8 ancestor pids, each held in memory only and never recorded
source: dec-neny7rke «decision/start-ancestor-walk-in-memory · Start's ancestor walk held in memory — A wrapper start's own-window lookup walks at most 8 ancestor pids up from its own process, held in memory only and never recorded.»
replace-with: `viola open`'s parent-window lookup at most 8 ancestor pids, and a wrapper start's own-window lookup at most 8 ancestor pids up from its own process, each held in memory only and never recorded
@leaf_edit n=2 leaf=.claude/docs/security-summary.md line=65 class=omission
leaf-text: up only the pinned `viola revive <name> --origin` in the recorded cwd.
source: dec-7gkxler3 «decision/start-reads-own-window-only · A start with no window step only reads its own window — A start with no window step reads its own terminal's window by one clients request alone, the window of t»
replace-with: up only the pinned `viola revive <name> --origin` in the recorded cwd. A start with no window step reads its own terminal's window by one clients request alone, the window of the nearest pid of the wrapper's ancestry, takes no window outside that ancestry and moves no window.
