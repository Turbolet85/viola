# a11y · standing conventions

- S1 · every new test is a nextest case in an existing suite; an a11y failure is a nextest failure and the gate requires coverage and doctest · bootstrap-phases-derive-for-route-setup-project
  decision/a11y-gate-breach-fails-build · Gate breach fails the build — A `gate --require coverage,doctest` breach (`suite-failed`, `suite-skipped`, `suite-missing`, `artifact-missing`) fails the build and deploy.
  decision/gate-requires-coverage-doctest · Gate requires coverage and doctest — The test job runs the harness and then gate --require coverage,doctest, with skips never allowed.
- S2 · every new test is deterministic: zero flakiness, no retries, a gate breach fails the build · 10-slo-invariants-a11y-budgets
- S3 · the CI test gate allows no skipped or ignored test · 1-a11y-scope-summary
  decision/ci-test-gate-no-skips · CI test gate allows no skips — The CI test job's gate requires coverage and doctest and never allows skips.
- S4 · every fixed string a new test asserts (the new detail word) is pinned by its literal · 8-cognitive-accessibility · cognitive-accessibility
