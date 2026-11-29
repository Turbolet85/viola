@pick n=1 row=decision/tied-verify-kill-witness v=no
@pick n=2 row=decision/tests-never-read-host-sessions v=yes mode=stale
@pick n=3 row=decision/test-only-e2e-crate v=no
@pick n=4 row=decision/supply-chain-ci-gates v=no
@pick n=5 row=decision/strip-control-oracle-keeps-guarded-names v=no
@pick n=6 row=decision/socket-directory-refusal v=no
@pick n=7 row=decision/single-os-ci-leg v=no
@pick n=8 row=decision/sandbox-contract-trigger-layer v=no
@pick n=9 row=decision/relayed-fixtures-kept-superseded v=no
@pick n=10 row=decision/pty-key-after-screen-stands v=no
@pick n=11 row=decision/property-trigger-layer v=no
@pick n=12 row=decision/performance-trigger-layer v=no
@pick n=13 row=decision/paste-injection-test-layers v=no
@pick n=14 row=decision/os-gated-tests-registered v=no
@pick n=15 row=decision/os-gated-cases-in-binary-root v=no
@pick n=16 row=decision/one-shared-test-helper v=yes mode=stale
@pick n=17 row=decision/nextest-is-the-runner v=no
@pick n=18 row=decision/mutation-trigger-layer v=no
@pick n=19 row=decision/mutation-run-verdict v=no
@pick n=20 row=decision/multi-version-trigger-layers v=no
@pick n=21 row=decision/mcp-test-layer v=no
@pick n=22 row=decision/ipc-vector-test-layers v=no
@pick n=23 row=decision/hook-stdin-test-layers v=no
@pick n=24 row=decision/home-another-user-may-read-refused v=no
@pick n=25 row=decision/heartbeat-staleness-pure-classifier v=no
@pick n=26 row=decision/fuzz-weekly-and-corpus-gate v=no
@pick n=27 row=decision/filesystem-test-layers v=no
@pick n=28 row=decision/e2e-over-fake-agent v=no
@pick n=29 row=decision/e2e-layer-by-binary-prefix v=no
@pick n=30 row=decision/discipline-at-every-layer v=no
@pick n=31 row=decision/dialog-bodies-pinned-by-insta v=no
@pick n=32 row=decision/cross-surface-trigger-layer v=no
@pick n=33 row=decision/cli-env-test-layers v=no
@pick n=34 row=decision/child-spawn-test-layers v=no
@pick n=35 row=decision/chaos-trigger-layer v=no
@pick n=36 row=decision/chaos-fault-sources v=no
@pick n=37 row=decision/bounded-remove-the-guard-witness v=no
@pick n=38 row=decision/unit-tests-inline v=no
@pick n=39 row=decision/tokio-only-in-e2e-crate v=no
@pick n=40 row=decision/tests-create-own-home v=no
@pick n=41 row=decision/test-function-naming v=no
@pick n=42 row=decision/stamps-from-fake-agent-verify v=no
@pick n=43 row=decision/shared-e2e-helpers v=yes mode=stale
@pick n=44 row=decision/rstest-case-tables v=no
@pick n=45 row=decision/property-and-fuzz-layer v=no
@pick n=46 row=decision/no-test-retries-or-sleeps v=no
@pick n=47 row=decision/no-human-in-loop-verification v=no
@pick n=48 row=decision/mutation-run-failure-conditions v=no
@pick n=49 row=decision/machine-parseable-test-output v=no
@pick n=50 row=decision/integration-suite-per-contract v=no
@pick n=51 row=decision/integration-binary-surface-prefix v=no
@pick n=52 row=decision/insta-check-mode-only v=no
@pick n=53 row=decision/hook-deadlines-gated-by-hyperfine v=no
@pick n=54 row=decision/heartbeat-staleness-pure-function v=no
@pick n=55 row=decision/fixtures-schema-checked v=no
@pick n=56 row=decision/fixture-named-by-hook-event v=no
@pick n=57 row=decision/fault-injection-sources v=no
@pick n=58 row=decision/e2e-for-critical-paths v=no
@pick n=59 row=decision/complete-lines-reader v=no
@pick n=60 row=decision/ci-never-real-claude v=no
@pick n=61 row=contract/wrapper-channel/unlink v=no
@pick n=62 row=contract/wrapper-channel/success v=no
@pick n=63 row=contract/wrapper-channel/refusal v=no
@pick n=64 row=contract/wrapper-channel/protocol-fault v=no
@pick n=65 row=contract/wrapper-channel/max-frame v=no
@pick n=66 row=contract/wrapper-channel/link v=no
@pick n=67 row=contract/wrapper-channel/-32603 v=no
@pick n=68 row=contract/send-result/unconfirmable v=no
@pick n=69 row=contract/send-event-log/send-issued v=no
@pick n=70 row=contract/send-confirmation/prompt-submitted-driver v=no
@pick n=71 row=contract/run-start-events/order v=yes mode=stale
@pick n=72 row=contract/run-refusal/stale-heartbeat v=no
@pick n=73 row=contract/run-refusal/socket-dir-refused v=no
@pick n=74 row=contract/run-refusal/already-live v=no
@pick n=75 row=contract/revive-refusal-code/strict-modes-failed v=yes mode=stale
@pick n=76 row=contract/revive-refusal-code/stale-heartbeat v=yes mode=stale
@pick n=77 row=contract/revive-refusal-code/squatted-name v=yes mode=stale
@pick n=78 row=contract/revive-refusal-code/socket-dir-refused v=yes mode=stale
@pick n=79 row=contract/revive-refusal-code/session-live v=yes mode=stale
@pick n=80 row=contract/revive-refusal-code/pinned-hash-mismatch v=yes mode=stale
@pick n=81 row=contract/revive-refusal-code/no-session v=yes mode=stale
@pick n=82 row=contract/revive-refusal-code/internal-error v=yes mode=stale
@pick n=83 row=contract/revive-refusal-code/cwd-missing v=yes mode=stale
@pick n=84 row=contract/revive-refusal-code/already-live v=yes mode=stale
@pick n=85 row=contract/revive-json/pump-child-error v=yes mode=stale
@pick n=86 row=contract/revive-json/list-document v=yes mode=stale
@pick n=87 row=contract/revive-human/refusal v=yes mode=stale
@pick n=88 row=contract/revive-human/list-row v=yes mode=stale
@pick n=89 row=contract/revive-exit-codes/2 v=yes mode=stale
@pick n=90 row=contract/revive-exit-codes/1 v=yes mode=stale
@pick n=91 row=contract/revive-exit-codes/0 v=yes mode=stale
@pick n=92 row=contract/mcp-tool-result/wrapper-fault v=no
@pick n=93 row=contract/mcp-tool-result/refusal v=no
@pick n=94 row=contract/mcp-tool-result/ok v=no
@pick n=95 row=contract/mcp-tool-result/invalid-params v=no
@pick n=96 row=contract/mcp-tool-result/instance-unreachable v=no
@pick n=97 row=contract/mcp-stdin/oversize-before-initialize v=no
@pick n=98 row=contract/mcp-server/unknown-tool v=no
@pick n=99 row=contract/mcp-server/tools-list v=no
@pick n=100 row=contract/mcp-server/internal-fault v=no
