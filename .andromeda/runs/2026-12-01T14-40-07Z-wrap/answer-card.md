# Answer card — Q1 · 2026-12-01-launch-profile-per-adapter (rul-bznresq5)

## The operator's own answers it covers
- Fork C «Разрешаю (Recommended)» — the model word grows by `/` and `:` (`inputs#I2`, the operator's own live word).
- Fork B «Все CLAUDE* (Recommended)» — the every-adapter floor is every inherited `CLAUDE*` name (`inputs#I2`, the
  operator's own live word).
- The keep-list fork «Только для claude (Recommended)» — `claude_env_keep` is Claude's own (`inputs#I3`, the operator's
  own word).

The rows say what is BUILT (`inputs#I5`, item 1): only the `claude` adapter exists; the floor and the no-flags arm are
witnessed at the unit tier.

## The operations lying wholly inside them — 10, each old beside new

1. `ops-architecture.md · contract/model-word/format` · conventions · fit: fits type 3 · fork C · cell `promise`
   - old: A model word is 1 to 64 bytes, a lower-case letter first, then lower-case letters, digits, dots or hyphens.
   - new: A model word is 1 to 64 bytes, a lower-case letter first, then lower-case letters, digits, dots, colons, slashes or hyphens.
2. `ops-main-security-plan.md · decision/launch-flags-checked` · input-validation · fit: fits type 1 · fork C · cell `rule` — BOUND-SHORTENED (bound 300; the members written as words would be 309 chars)
   - old: viola run's, revive's, adopt's and switch's --model must be a model word (1 to 64 bytes: a lowercase letter, then lowercase letters, digits, dots, dashes), --effort one of claude --help's five effort words, and run's --agent a closed agent word; a bad value is exit 2 before anything is read.
   - new: viola run's, revive's, adopt's and switch's --model must be a model word (1 to 64 bytes: a lowercase letter, then lowercase letters, digits, . : / -), --effort one of claude --help's five effort words, and run's --agent a closed agent word; a bad value is exit 2 before anything is read. (287 chars)
   - member by member, the class after the first byte: `lowercase letters` (kept as words) · `digits` (kept as words) · `.` (was «dots») · `:` (new — colon) · `/` (new — slash) · `-` (was «dashes»).
3. `ops-architecture.md · decision/claude-env-stripped-from-child` · occupied-resources · fit: fits type 2 · keep-list fork · cell `except`
   - old: A name listed in config.json claude_env_keep is kept, unless it is an identity-floor name.
   - new: A name listed in config.json claude_env_keep is kept for a claude child alone, unless it is an identity-floor name.
4. `ops-architecture.md · decision/child-env-claude-strip` · occupied-resources · fit: fits type 1 · fork B + keep-list fork · cell `rule`
   - old: Every inherited CLAUDE* name, matched exactly, is removed from the claude child's environment unless config.json claude_env_keep names it.
   - new: The child's environment strip is the adapter's own strip joined with a floor every adapter's child gets: every inherited CLAUDE* name, matched exactly, removed unless config.json claude_env_keep names it, which a claude child alone honours.
5. `ops-security-plan.md · decision/r8-claude-env-strip` · secret-management · fit: fits type 1 · fork B + keep-list fork · cell `rule`
   - old: Every inherited CLAUDE* name is removed from the child except a name in claude_env_keep, and the identity floor is removed whatever that set says; the strip and logs handle names only, never values.
   - new: Every inherited CLAUDE* name is removed from every adapter's child, the adapter's own strip joined to that floor, except a name in claude_env_keep for a claude child alone, and the identity floor is removed whatever that set says; the strip and logs handle names only, never values.
6. `ops-security-plan.md · contract/config-json/claude-env-keep` · input-validation · fit: fits type 3 · keep-list fork · cell `promise`
   - old: An array of at most 32 names each matching ^CLAUDE[A-Z0-9_]*$; a bad value is rejected whole and reported as parse-rejected; an identity-floor name in it has no effect.
   - new: An array of at most 32 names each matching ^CLAUDE[A-Z0-9_]*$, kept for a claude child alone; a bad value is rejected whole and reported as parse-rejected; an identity-floor name in it has no effect.
7. `ops-test-plan.md · decision/r8-claude-env-strip` · 1-test-scope-summary · fit: fits type 2 · keep-list fork · cell `except`
   - old: Persistent-environment names listed in config.json claude_env_keep are kept.
   - new: Persistent-environment names listed in config.json claude_env_keep are kept for a claude child alone.
8. `ops-test-plan.md · decision/child-env-strip` · 6-e2e-test-strategy · fit: fits type 2 · keep-list fork · cell `except`
   - old: a name listed in claude_env_keep survives
   - new: a name listed in claude_env_keep survives for a claude child alone
9. `ops-test-plan.md · decision/claude-floor-witnessed-at-unit-tier` · 6-e2e-test-strategy · fit: fits type 1 · fork B + keep-list fork · a NEW row
   - old: (none)
   - new: name «CLAUDE* floor witnessed at the unit tier» · rule «Every adapter's child loses every inherited CLAUDE* name, claude_env_keep keeping a name for a claude child alone; the floor and its join with an adapter's own strip are witnessed at the unit tier under remove-the-guard controls.» · why «Only the claude adapter exists, so no other kind of child can be started end to end.» · guard «floor-keep and floor-join controls; tui_env_strip»
10. `ops-obs-plan.md · decision/claude-env-strip` · span-trace-coverage · fit: fits type 1 · fork B + keep-list fork · cell `rule`
   - old: The child loses every inherited CLAUDE* name, matched exactly, except the persistent set kept in the claude_env_keep config key.
   - new: Every adapter's child loses every inherited CLAUDE* name, matched exactly; the persistent set kept in the claude_env_keep config key is kept for a claude child alone.

## Not asked (named beside the card)
- `ops-architecture.md · decision/adapter-declares-launch-flags` — staged apply on the directive, fit `not_master` type 4 (the code's trait holds it): rejected, not on the card. The refusal's arms stand in test-plan `decision/no-flags-adapter-refused-at-unit-tier` and layout-templates `contract/run-revive-start-json/internal-error` (both applied on `inputs#I5`, fit `fits`).
- Rejected as one fact twice (check 2): security-plan `decision/model-word-class` (home: architecture `contract/model-word/format`; this master's class is item 2) · test-plan `contract/model-word/format` · test-plan `contract/child-argv/model-word` · security-plan `decision/no-launch-flags-adapter-refused` · obs-plan `decision/no-flags-adapter-refused-internal-error`.

## The answer

Confirm all 10 (Recommended) — the operator's own word, the overseer's question dialog, read back 2026-12-01T15:12:23Z: «Подтверждаю все 10 (Recommended)» — he was shown each of the ten rows old beside new, the bound-shortened cell member by member, and that row 9 is new. Snapped `inputs#I6` (relay-1.md).
