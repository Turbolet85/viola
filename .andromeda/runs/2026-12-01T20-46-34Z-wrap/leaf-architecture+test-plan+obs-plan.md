@leaf_group group=architecture+test-plan+obs-plan
@leaf_read leaf=.claude/docs/commands.md lines=91
last: - `scripts/agent-run.sh logs --instance <name> | jq -c 'select(
@leaf_edit n=1 leaf=.claude/docs/commands.md line=28 class=omission
leaf-text: [--agents-mode recorded|oversize|malformed]` — build, create a home, stamp via `viola verify` against the fake agent
source: ctr-vld4mihh «--agent takes a word from the closed adapter set, default claude; only claude boots, and generic or agy is a usage error with detail arguments, exit 2, before any build and with no session dir.»
replace-with: [--agents-mode recorded|oversize|malformed] [--agent <AGENT>]` — build (`--agent` a word of the closed adapter set, default `claude`; only `claude` boots, `generic` or `agy` a usage error, detail `arguments`, exit 2, before any build and with no session dir; recorded as `agent` in `session.json` and `supervise.json`), create a home, stamp via `viola verify` against the fake agent where the booted adapter kind stamps
@leaf_edit n=2 leaf=.claude/docs/commands.md line=34 class=omission
leaf-text: [--unstamped] [--cli-version] [--agents-mode recorded|oversize|malformed]` · `run
source: ctr-vld4mihh «--agent takes a word from the closed adapter set, default claude; only claude boots, and generic or agy is a usage error with detail arguments, exit 2, before any build and with no session dir.»
replace-with: [--unstamped] [--cli-version] [--agents-mode recorded|oversize|malformed] [--agent claude]` · `run
