@pick n=1 row=contract/timestamps/format v=no
@pick n=2 row=contract/channel/framing v=no
@pick n=3 row=contract/channel-result/refusal v=no
@pick n=4 row=decision/tolerant-serde-external v=no
@pick n=5 row=decision/rust-toolchain-pinned v=no
@pick n=6 row=decision/rmcp-for-mcp v=no
@pick n=7 row=decision/one-shared-persist-helper v=no
@pick n=8 row=decision/no-crates-io-publish v=no
@pick n=9 row=decision/ndjson-logs-and-json-snapshots v=no
@pick n=10 row=decision/local-cargo-install v=no
@pick n=11 row=decision/interprocess-local-sockets v=no
@pick n=12 row=decision/dual-mit-apache-license v=no
@pick n=13 row=decision/claude-shapes-isolated v=yes mode=contradict
@pick n=14 row=decision/clap-for-cli v=no
@pick n=15 row=decision/anyhow-only-root-bin v=no
@pick n=16 row=decision/wrap-unmodified-claude v=no
@pick n=17 row=decision/second-agent-sibling-crate v=yes mode=stale
@pick n=18 row=decision/new-capabilities-as-verbs v=no
@pick n=19 row=decision/modular-monolith-no-daemon v=no
@pick n=20 row=contract/mcp-output/stdout v=no
@pick n=21 row=contract/hook-output/stdout v=no
@pick n=22 row=contract/exit-21-human-hints/socket-dir v=no
@pick n=23 row=contract/config-json/unknown-keys v=no
@pick n=24 row=contract/channel-params/v v=no
@pick n=25 row=contract/channel-params/sender-version v=no
@pick n=26 row=contract/channel-errors/32602-newer-request v=no
@pick n=27 row=decision/viola-home-resolution v=no
@pick n=28 row=decision/untrusted-upstream-text v=no
@pick n=29 row=decision/unconfirmed-delivery-not-delivered v=no
@pick n=30 row=decision/tokio-containment v=no
@pick n=31 row=decision/thiserror-messages-interpolate-nothing v=no
@pick n=32 row=decision/serde-json-unbounded-depth-banned v=no
@pick n=33 row=decision/sanitised-error-surfaces v=no
@pick n=34 row=decision/same-user-endpoint-trust v=no
@pick n=35 row=decision/run-terminal-child-only v=no
@pick n=36 row=decision/plugin-paths-forward-slashes v=no
@pick n=37 row=decision/os-gated-tests-named v=no
@pick n=38 row=decision/os-gated-tests-name-reason v=no
@pick n=39 row=decision/no-other-os-test-gates v=no
@pick n=40 row=decision/no-environment-configuration v=no
@pick n=41 row=decision/mixed-version-tolerance v=no
@pick n=42 row=decision/hooks-fail-open v=yes mode=stale
@pick n=43 row=decision/hook-exits-on-untrusted-instance v=no
@pick n=44 row=decision/hashed-short-endpoint-names v=no
@pick n=45 row=decision/diagnostics-level-sole-log-level v=no
@pick n=46 row=decision/crash-safe-disk-writes v=no
@pick n=47 row=decision/content-detail-per-instance v=no
@pick n=48 row=decision/config-precedence v=no
@pick n=49 row=decision/codes-only-process-logs v=no
@pick n=50 row=decision/cli-verbs-human-stderr v=no
@pick n=51 row=decision/clap-without-color-feature v=no
@pick n=52 row=decision/ci-linux-fake-agent v=no
@pick n=53 row=decision/capability-ledger-gate v=no
@pick n=54 row=decision/bounded-readers v=no
@pick n=55 row=decision/agents-join-read-ungated v=no
@pick n=56 row=decision/agent-driven-development v=no
@pick n=57 row=contract/viola-verify-exit-codes/1 v=no
@pick n=58 row=contract/viola-run-start-refusals/pinned-hash-mismatch v=no
@pick n=59 row=contract/viola-run-start-exit-codes/1 v=no
@pick n=60 row=contract/viola-revive-json/list v=no
@pick n=61 row=contract/viola-revive-exit-codes/2 v=no
@pick n=62 row=contract/viola-revive-exit-codes/1 v=no
@pick n=63 row=contract/viola-revive-exit-codes/0 v=no
@pick n=64 row=contract/viola-plugin-install-exit-codes/21 v=no
@pick n=65 row=contract/viola-plugin-install-exit-codes/2 v=no
@pick n=66 row=contract/viola-plugin-install-exit-codes/1 v=no
@pick n=67 row=contract/viola-plugin-install-exit-codes/0 v=no
@pick n=68 row=contract/viola-mcp-exit-codes/1 v=no
@pick n=69 row=contract/viola-mcp-exit-codes/0 v=no
@pick n=70 row=contract/viola-list-exit-codes/21 v=no
@pick n=71 row=contract/viola-list-exit-codes/2 v=no
@pick n=72 row=contract/viola-list-exit-codes/1 v=no
@pick n=73 row=contract/viola-list-exit-codes/0 v=no
@pick n=74 row=contract/viola-link-exit-codes/21 v=no
@pick n=75 row=contract/viola-link-exit-codes/20 v=no
@pick n=76 row=contract/viola-link-exit-codes/1 v=no
@pick n=77 row=contract/viola-link-exit-codes/0 v=no
@pick n=78 row=contract/viola-cli-arguments/verify v=no
@pick n=79 row=contract/viola-cli-arguments/run-role v=yes mode=add-to fact=F1
@pick n=80 row=contract/viola-cli-arguments/run-place v=yes mode=add-to fact=F1
@pick n=81 row=contract/viola-cli-arguments/run-parent v=yes mode=add-to fact=F1
@pick n=82 row=contract/viola-cli-arguments/run-origin v=yes mode=add-to fact=F1
@pick n=83 row=contract/viola-cli-arguments/run-model v=yes mode=add-to fact=F1
@pick n=84 row=contract/viola-cli-arguments/run-effort v=yes mode=add-to fact=F1
@pick n=85 row=contract/viola-cli-arguments/revive-origin v=no
@pick n=86 row=contract/viola-cli-arguments/revive v=no
@pick n=87 row=contract/viola-cli-arguments/plugin-install v=no
@pick n=88 row=contract/viola-cli-arguments/list v=no
@pick n=89 row=contract/viola-cli-arguments/link-unlink v=no
