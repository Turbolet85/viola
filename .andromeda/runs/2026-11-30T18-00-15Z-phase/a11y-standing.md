# a11y · standing conventions

- S1 · every new a11y assertion lives inside an existing test suite, with no separate a11y driver, suite value or artifact of its own · 1-a11y-scope-summary · 9-ci-integration
  decision/a11y-ci-github-actions · A11y checks in the GitHub Actions push/PR workflow — A11y checks run in the one GitHub Actions push/PR workflow on an `ubuntu-latest` matrix; the scheduled nightly workflow carries no a11y step.
  decision/no-a11y-performance-budget · No performance budget per a11y CI run — A11y CI has no performance budget of its own: the cli and tui cases add no stage, running inside the `coverage` suite.
  decision/no-separate-a11y-driver · No separate a11y driver or suite value — A11y adds no second driver outside the harness `run` command and no new `suite` value such as `a11y`.
- S2 · every new test's a11y failure is a plain nextest failure that fails the build · bootstrap-phases-derive-for-route-setup-project · 10-slo-invariants-a11y-budgets
  contract/structured-violation-json/cli-tui-a11y-rows · Structured violation JSON · a11y rows for cli and tui — The cli and tui surfaces emit no a11y rows.
- S3 · every new test is deterministic — zero flakiness, no retries, no soft SLO · 10-slo-invariants-a11y-budgets · 11-a11y-anti-patterns-never-do-these
  decision/no-soft-a11y-slo · No soft a11y SLO — An a11y SLO is never soft: it triggers a build or deploy failure on its threshold.
- S4 · every fixed CLI string a new test asserts is pinned by its literal · 8-cognitive-accessibility
- S5 · every new boundary test is sequenced on records and never inspects claude content · keyboard-test-harness
  contract/tui-passthrough/vendor-content · viola run TUI passthrough · vendor content — The rendered content belongs to the vendor claude and is not traced; viola parses it through a vt100 feed, and no conformance claim is made about the claude TUI.
  decision/boundary-check-never-inspects-claude-content · Boundary check never inspects claude content — The keyboard boundary check never inspects claude content.
