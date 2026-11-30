# security · standing conventions

- S1 · every new test runs under its own viola home, never the user's, and test homes are kept out of git · secret-management · bootstrap-phases
  decision/no-secrets-in-git · No secrets or local homes in git — .env files, local --home test directories and signing material are never committed to git.
  decision/test-homes-gitignored · Test homes kept out of git — Local --home test directories are git-ignored so recorded state never lands in git.
  decision/tests-use-own-home · Tests use their own home — Development handles secrets as production does, and tests use their own --home directory.
- S2 · every new test reaches the product only through existing test seams under the fake-agent feature, compiled out of the release build · security-anti-patterns · input-validation
  decision/checks-at-seams-not-channel-client · Security checks sit at the seams, not the channel client — No check sits inside the channel crate's client connect; the checks sit at the seams, and a test may write through that client past every check by design. · why: viola-channel has no viola-state edge
  decision/no-seam-for-foreign-peer · No seam to drive a foreign peer — A foreign euid and a foreign owner are held by injected values in tests, and no seam may be added to drive them. · why: one account can make no foreign peer
- S3 · test-side removal touches only directories the test itself created, and viola never touches the e2e-home backing · security-anti-patterns-never-do-these · security-anti-patterns
  decision/probe-artifacts-cleanup · Probe artifacts owner-only and removed — Probe captures and dirs are owner-only and removed when verify passes, fails or is stopped, each run removing only what it created, never by pattern or listing. · except: a kill or a crash leaves them, and verify's own trust record in the Claude config, to be removed by hand
  decision/verify-probe-dirs-cleanup · Verify probe directories removed by drop guards — Every probe directory of viola verify is 0700 and removed when verify passes, fails or is stopped by SIGINT or SIGTERM; a guard removes only what its own run created, never by a pattern or a listing, and no remover of an earlier run's directories exists. · except: SIGKILL, a crash or a failed handler install leave the directories, and verify's own trust record in the Claude config, to be removed by hand.
  decision/viola-ignores-e2e-home-backing · viola never touches the e2e-home backing — The viola binary itself never reads or writes the target/e2e-home backing by that name.
- S4 · a new seam or environment read added for a test needs its own log entry · security-anti-patterns-never-do-these
- S5 · an internal error path a new test holds is tested at the unit layer · error-handling
  decision/internal-error-held-at-unit-layer · Internal errors tested at the unit layer — No -32603 is driven in a scanned home, by failpoint or counted panic; the unit layer holds that path. · guard: answer_a_panicking_dispatch_is_internal_error_and_closes
