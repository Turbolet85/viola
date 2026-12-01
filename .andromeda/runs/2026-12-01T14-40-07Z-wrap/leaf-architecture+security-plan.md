@leaf_group group=architecture+security-plan
@leaf_read leaf=.claude/rules/api.md lines=42
last: - 2026-11-24: A verb that opens its log on a home it resolve
@leaf_edit n=1 leaf=.claude/rules/api.md line=30 class=stale
leaf-text: a model word, 1 to 64 bytes, a lower-case letter first, then lower-case letters, digits, dots and dashes
source: ctr-3ybjyp2h «A model word is 1 to 64 bytes, a lower-case letter first, then lower-case letters, digits, dots, colons, slashes or hyphens.»
replace-with: a model word, 1 to 64 bytes, a lower-case letter first, then lower-case letters, digits, dots, colons, slashes and dashes
@leaf_stands n=1 leaf=.claude/rules/api.md line=22
because: Line 22 states the code word format of viola_core::is_code_word ([a-z0-9-], a lower-case letter first) for refusal details, not the model word, so the widened model-word charset of ctr-3ybjyp2h and dec-yklnwv7k leaves it true.
