# a11y · standing conventions

- S1 · each new a11y-relevant assertion lives inside the existing test suites and fails as a nextest failure, with no separate a11y driver or artifact · bootstrap-phases-derive-for-route-setup-project · 9-ci-integration
  contract/structured-violation-json/cli-tui-a11y-rows · Structured violation JSON · a11y rows for cli and tui — The cli and tui surfaces emit no a11y rows.
- S2 · each new fixed CLI string is pinned by its literal in a test · 8-cognitive-accessibility · cognitive-accessibility
- S3 · each new refusal ends with a hint beside its reason code, its failure word never coloured · 11-a11y-anti-patterns-never-do-these
  decision/no-colour-on-failure-words · Failure words are never coloured — The CLI words `unable` and `fail` are never coloured.
  decision/sgr-beside-its-word · SGR only beside its word — Every SGR span sits beside its word: amber only on DIALOG, dim only on stale rows, bold only on NAME column values; unable and fail are never coloured. · guard: cross_list_rows_style_each_span_beside_its_word_on_a_terminal
  decision/unable-fail-never-coloured · Refusal and failure words never coloured — The words `unable` and `fail` are never coloured.
- S4 · each new test is deterministic, with zero flakiness and no retry · 10-slo-invariants-a11y-budgets
