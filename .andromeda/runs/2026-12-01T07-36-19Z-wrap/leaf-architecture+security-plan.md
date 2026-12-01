@leaf_group group=architecture+security-plan
@leaf_read leaf=.claude/rules/api.md lines=42
last: - 2026-11-24: A verb that opens its log on a home it resolve
@leaf_edit n=1 leaf=.claude/rules/api.md line=29 class=omission
leaf-text: and on `run`, `revive`, `adopt` or `switch` a `--model` or `--effort` failing its check,
source: ctr-lylchid4 «viola run --agent <AGENT> names the start's agent kind, a closed agent word, today claude alone, default claude; any other word is a usage error, exit 2, before any home read, log, pin, spawn or frame.»
replace-with: and on `run`, `revive`, `adopt` or `switch` a `--model` or `--effort` failing its check, and on `run` an `--agent` that is no closed agent word (today `claude` alone),
@leaf_edit n=2 leaf=.claude/rules/api.md line=30 class=omission
leaf-text: the five effort words of `claude --help`, a bad value exit 2 before anything is read)
source: dec-yklnwv7k «viola run's, revive's, adopt's and switch's --model must be a model word (1 to 64 bytes: a lowercase letter, then lowercase letters, digits, dots, dashes), --effort one of claude --help's five effort words, and run's --agent a closed agent word; a bad value is exit 2 before anything is read.»
replace-with: the five effort words of `claude --help`, and `run`'s `--agent` a closed agent word, today `claude` alone, default `claude`, a bad value exit 2 before anything is read)
@leaf_edit n=3 leaf=.claude/rules/api.md line=30 class=omission
leaf-text: (the retired word `statusline` maps to no hook event:
source: dec-pdqlfqgk «The hook event argument maps into a closed set of ten events and no other word; an unknown event, an --agent word outside the closed agent set, any other usage error or an absent or invalid VIOLA_NAME exits 0 with nothing read or written anywhere.»
replace-with: (its hidden `--agent`, default `claude` and passed by no plugin hook config, answers through that kind's adapter, a word outside the closed agent set a silent exit 0 reading and writing nothing; the retired word `statusline` maps to no hook event:
