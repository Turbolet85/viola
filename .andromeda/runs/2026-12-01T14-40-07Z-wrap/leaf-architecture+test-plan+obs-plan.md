@leaf_group group=architecture+test-plan+obs-plan
@leaf_read leaf=.claude/docs/commands.md lines=90
last: - `scripts/agent-run.sh logs --instance <name> | jq -c 'select
@leaf_stands n=1 leaf=.claude/docs/commands.md line=19
because: The line calls `--model` a model word and a bad value a usage error, exit 2, without spelling out the format, so it still matches ctr-3ybjyp2h and dec-yklnwv7k now that colons and slashes are allowed.
