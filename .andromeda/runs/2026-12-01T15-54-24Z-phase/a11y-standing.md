# a11y · standing conventions

- S1 · every new test is an assertion inside the existing test suites, with no separate a11y driver or suite of its own · bootstrap-phases-derive-for-route-setup-project
  decision/a11y-runs-in-existing-test-suites · a11y runs in the existing test suites — The CLI and TUI a11y cases are ordinary nextest cases in the test job's coverage suite, with no a11y gate, lint, aggregation, upload step, separate driver or suite value of their own.
  decision/no-separate-a11y-driver · No separate a11y driver or suite value — A11y adds no second driver outside the harness `run` command and no new `suite` value such as `a11y`.
- S2 · a new test's failure is a nextest failure under the push/PR workflow's coverage suite, and no case is skipped · 9-ci-integration
  decision/a11y-ci-github-actions · A11y checks in the GitHub Actions push/PR workflow — A11y checks run in the one GitHub Actions push/PR workflow on an `ubuntu-latest` matrix; the scheduled nightly workflow carries no a11y step.
  decision/a11y-failures-are-nextest-failures · a11y failures are nextest failures — An a11y failure surfaces only as a nextest failure in the harness run JSON, with no a11y violation rows and no a11y artifact of its own.
  decision/no-own-a11y-artifact · No a11y artifact of its own — A11y uploads no artifact of its own: a cli or tui failure is a nextest failure in the harness `run` JSON `suites[].failures[]`.
- S3 · every new test is deterministic, with no retry and no soft threshold, and a failing case fails the build · 10-slo-invariants-a11y-budgets
  decision/no-soft-a11y-slo · No soft a11y SLO — An a11y SLO is never soft: it triggers a build or deploy failure on its threshold.
- S4 · a new log line stays off the terminal and carries only the fields the default-deny rule admits · a11y-scope-summary
  contract/log-identity/service-name · log identity tags · service_name — Records carry `service_name:"viola"` and `version`.
