@pick n=1 row=decision/proptest-for-randomized-data v=no
@pick n=2 row=decision/record-home-names-no-home v=no
@pick n=3 row=decision/retired-words-as-fixtures v=no
@pick n=4 row=decision/screen-fixture-box-rows-as-literals v=no
@pick n=5 row=decision/send-cases-copy-recorded-fixtures v=yes mode=stale
@pick n=6 row=decision/socket-dir-check-leaves-dir-as-found v=no
@pick n=7 row=decision/stamps-only-from-verify v=no
@pick n=8 row=decision/stand-in-move-fixture-per-workspace v=no
@pick n=9 row=decision/test-clocks-behind-clock-seam v=no
@pick n=10 row=decision/test-endpoint-dirs-made-private v=no
@pick n=11 row=decision/verify-failing-row-from-fixture-set v=no
@pick n=12 row=decision/wrapper-boots-pass-trusted-screens v=yes mode=stale
@pick n=13 row=contract/claude-fixtures/payload-path v=yes mode=stale
@pick n=14 row=contract/fake-agent-hooks/session-start-env v=no
@pick n=15 row=contract/fake-agent-receipt/cwd v=no
@pick n=16 row=contract/fake-agent-receipt/fds v=no
@pick n=17 row=contract/fake-agent-receipt/hold v=no
@pick n=18 row=contract/fake-agent-receipt/hook v=no
@pick n=19 row=contract/fake-agent-receipt/key v=no
@pick n=20 row=contract/fake-agent-receipt/line-format v=no
@pick n=21 row=contract/fake-agent-receipt/prompt v=no
@pick n=22 row=contract/fake-agent-receipt/size v=no
@pick n=23 row=contract/fake-agent-receipt/start v=no
@pick n=24 row=contract/fake-agent-receipt/step v=no
@pick n=25 row=contract/fake-foot/spawn-record v=no
@pick n=26 row=contract/mcp-fixture-scrub-refusal/absolute-path v=no
@pick n=27 row=contract/mcp-fixture-scrub-refusal/email v=no
@pick n=28 row=contract/mcp-fixture-scrub-refusal/home-path v=no
@pick n=29 row=contract/mcp-fixture-scrub-refusal/username v=no
@pick n=30 row=contract/mcp-wait-tool/timeout-bound v=no
@pick n=31 row=contract/process-exit-detail/unclean-fixture v=no
@pick n=32 row=decision/fakes-for-external-services v=yes mode=stale
@pick n=33 row=decision/filesystem-not-mocked v=no
@pick n=34 row=decision/mockall-on-seam-traits-only v=yes mode=stale
@pick n=35 row=decision/no-http-fake-servers v=no
@pick n=36 row=decision/no-http-mocking v=no
@pick n=37 row=decision/no-mocks-in-e2e v=no
@pick n=38 row=decision/pure-functions-tested-directly v=yes mode=stale
@pick n=39 row=decision/external-processes-real-stubs v=no
@pick n=40 row=decision/forced-window-hook-is-test-parameter v=yes mode=stale
@pick n=41 row=decision/hook-unit-impostor-varies-start-time v=yes mode=stale
@pick n=42 row=decision/impostor-holder-real-process v=no
@pick n=43 row=decision/impostor-server-real-listener v=no
@pick n=44 row=decision/peer-admission-by-injection v=no
@pick n=45 row=decision/peer-euid-admission v=no
@pick n=46 row=decision/real-filesystem-faults v=no
@pick n=47 row=decision/real-process-faults v=no
@pick n=48 row=decision/time-faked-through-seams v=no
@pick n=49 row=decision/unit-start-read-seam-in-code v=yes mode=stale
@pick n=50 row=decision/utc-now-read-directly v=no
@pick n=51 row=decision/wrapper-deadline-injected-clock v=no
@pick n=52 row=decision/agent-reads-ci-through-gh v=no
@pick n=53 row=decision/artifacts-behind-secret-scan v=no
@pick n=54 row=decision/build-fails-below-coverage v=no
@pick n=55 row=decision/build-fails-on-fuzz-crash v=no
@pick n=56 row=decision/build-fails-on-perf-breach v=no
@pick n=57 row=decision/build-fails-on-test-failure v=no
@pick n=58 row=decision/cargo-deny-gate v=no
@pick n=59 row=decision/channel-tokio-free-by-default v=no
@pick n=60 row=decision/ci-artifact-retention v=no
@pick n=61 row=decision/ci-lint-gate v=yes mode=stale
@pick n=62 row=decision/fmt-and-clippy-deny-warnings v=no
@pick n=63 row=decision/fuzz-corpus-replay-in-ci v=no
@pick n=64 row=decision/github-actions-ci v=no
@pick n=65 row=decision/jobs-end-in-harness-gate v=no
@pick n=66 row=decision/linux-only-ci-matrix v=no
@pick n=67 row=decision/machine-parseable-ci-reports v=no
@pick n=68 row=decision/msrv-check v=no
@pick n=69 row=decision/mutation-not-a-ci-gate v=no
@pick n=70 row=decision/mutation-output-never-uploaded v=no
@pick n=71 row=decision/no-ci-concurrency-groups v=no
@pick n=72 row=decision/no-orphan-modules v=yes mode=stale
@pick n=73 row=decision/per-suite-junit-copies v=no
@pick n=74 row=decision/perf-verdict-from-harness v=no
@pick n=75 row=decision/pinned-rust-toolchain v=no
@pick n=76 row=decision/quality-gate-command v=no
@pick n=77 row=decision/rmcp-feature-limit v=no
@pick n=78 row=decision/rust-cache-only-cache v=no
@pick n=79 row=decision/single-instrumented-test-run v=no
@pick n=80 row=decision/single-tool-version-source v=no
@pick n=81 row=decision/supply-chain-fail-closed v=yes mode=stale
@pick n=82 row=decision/weekly-advisories-run v=no
@pick n=83 row=decision/workflow-least-permissions v=no
@pick n=84 row=decision/zizmor-gate v=no
@pick n=85 row=contract/ci-artifacts/diag v=no
@pick n=86 row=contract/ci-artifacts/diag-perf v=no
@pick n=87 row=contract/ci-artifacts/harness v=no
@pick n=88 row=contract/ci-artifacts/junit v=no
@pick n=89 row=contract/ci-artifacts/perf v=no
@pick n=90 row=contract/ci-artifacts/secret-scan v=no
@pick n=91 row=contract/ci-artifacts/secret-scan-perf v=no
@pick n=92 row=decision/actions-sha-pinned v=no
@pick n=93 row=decision/cargo-deny-supply-chain-gate v=no
@pick n=94 row=decision/ci-jobs-end-in-harness-gate v=no
@pick n=95 row=decision/ci-single-ubuntu-leg v=no
@pick n=96 row=decision/ci-stamped-home-kill-line v=no
@pick n=97 row=decision/deny-bans-probed v=no
@pick n=98 row=decision/fuzz-corpus-replay-on-push v=no
@pick n=99 row=decision/harness-gate-fails-on-breach v=no
@pick n=100 row=decision/hyperfine-measures-perf v=no
