@history_item n=1 marker=amd-i533i55p
**amd-i533i55p** — (2026-12-01-hook-and-readiness-seam, Part 2 of the adapter seam) added decision/control-edit-still-compiles: a remove-the-guard control over a fixed-size array moves its length with the line, and the adapter's mappings carry a wildcard arm for that reason. This chunk grows the adapter seam with an agent kind, so its controls must keep compiling the same way.

@history_item n=2 marker=amd-kdzdt5fs
**amd-kdzdt5fs** — (self-healing-state) landed the classified snapshot read and the read-or-replay function: an unsupported `v` or a parse failure goes to replay, a field no line gave is absent, and the replay writes no file. The kind's replay rides this mechanism, and "older state read as `claude`" has to land as a default for an absent field, not as a new failure path.

@history_item n=3 marker=amd-qibcnfiz
**amd-qibcnfiz** — (lineage-registry) extended decision/snapshot-replay-fields with lineage, where the last line wins, and contract/run-start-events/order with a lineage line between wheel and session-start. This is the precedent for adding a new recorded start field (kind) to the replay set and to the start's event order.

@history_item n=4 marker=amd-um343dxz
**amd-um343dxz** — (model-and-effort-at-launch) added launch to the replay's fixed field set, replaced whole by the last launch line (`apply_launch_line`). A kind carried on the launch line, or on a new line, must extend this closed row in the same way.

@history_item n=5 marker=amd-wuzhcs73
**amd-wuzhcs73** — (model-and-effort-at-launch) decision/snapshot-replay-from-log now also names the launch pair. The pair is proved through `list --json` after a killed wrapper's cut snapshot, because a revive over a replayed snapshot is refused cwd-missing. This trap applies directly to proving that a replayed kind reads `claude`.

@history_item n=6 marker=amd-j2dzflf5
**amd-j2dzflf5** — (viola-open-2) gave the replay its current closed set: links, agent_session_id, wheel, lineage, launch and window, the last such line winning. A recorded kind makes this row stale unless it is amended.

@history_item n=7 marker=amd-vwmlqbwm
**amd-vwmlqbwm** — (model-and-effort-at-launch) moved contract/run-start-events/order from 3 to 4 records, with a launch line from the wrapper after lineage. This is where an agent kind would most naturally be recorded in the events log, and every reader of the start order is pinned to it.

@history_item n=8 marker=amd-c5n5bfiq
**amd-c5n5bfiq** — (model-and-effort-at-launch) moved contract/boot-readiness/events to read four start lines. The harness readiness probe counts start records exactly, so a kind written as a new line moves this harness row and the probe.

@history_item n=9 marker=amd-73ontppm
**amd-73ontppm** — (viola-open-2) contract/run-start-events/order gained a window line for a start under `--origin`. This is `viola open`'s start record. The chunk threads `--agent` through open's closed argv to the `viola run` it spawns.

@history_item n=10 marker=amd-5utbns2n
**amd-5utbns2n** — (session-workspace-restored-by-up) extended the start order's window line to a start that read its window. This is the current wording of contract/run-start-events/order that the kind change edits.

@history_item n=11 marker=amd-aml2265l
**amd-aml2265l** — (live-round-on-the-trimmed-product) contract/event-log/start-wheel-record: wheel{driver,start} is first and session-start is last, and a human-input wheel may come before session-start where trust keys pass through. A kind record must sit inside this bracket.

@history_item n=12 marker=amd-uwsvrnci
**amd-uwsvrnci** — (live-round-on-the-trimmed-product) added decision/start-lines-read-from-start-offset: a start's lines are read from its own offset, never from line 1, because a reused name keeps earlier starts' lines. The kind-in-log assertions must follow this rule.

@history_item n=13 marker=amd-y3yli4an
**amd-y3yli4an** — (viola-open-2) contract/viola-list-json/items reached its current closed item shape, adding window? and origin? after an earlier model?/effort? (amd-voiwyzhm) and parent?/role? (amd-vdo6ha64). Whether `list --json` shows the kind is open to P3, and either way this closed row and the channel mirror must stay unchanged for a `claude` instance.

@history_item n=14 marker=amd-jqjfbovx
**amd-jqjfbovx** — (cli-machine-contract) landed the completeness case `every_flag_variable_and_config_key_is_a_row_of_the_table`. It reads the `Options:` of `viola --help`, the `VIOLA_*` literals and the config properties against the controls table. A new `--agent` flag on run, open and hook may have to become a row of decision/controls-not-disableable.

@history_item n=15 marker=amd-o6hxlf3v
**amd-o6hxlf3v** — (cli-output-discipline) pinned `viola --help` by the `HELP` literal and added `help_lists_only_served_verbs`, which reads each served verb's `--help`. A flag added to run, open and hook touches these literal pins, and the chunk says no existing expectation may be edited.

@history_item n=16 marker=amd-tahrpyqs
**amd-tahrpyqs** — (sanitised-error-surfaces) the exit-2 paths write a fixed stderr line and no document, whatever `--json` says (decision/cli-json-one-document except). If the unknown agent word is a clap usage refusal (exit 2), this is its output form. Revive and other verbs read a clap usage error as exit 2 (contract/revive-exit-codes/2).

@history_item n=17 marker=amd-vvb3f4ku
**amd-vvb3f4ku** — (sanitised-error-surfaces) a refusal word outside the closed list stays visible and maps to unknown, exit 14 (decision/unknown-refusal-word-stays-visible, contract/cli-exit-codes/14). Every code word must pass `is_code_word`. This bears on whether the agent refusal becomes a closed refusal word (the P3 decision).

@history_item n=18 marker=amd-tlolzudh
**amd-tlolzudh** — (exit-cause-code-catalogue) built `tests/cross_exit_causes.rs`. Each cause has a negative case with its exit, its `--json` document and its own last `hint:`, and the self-checks are `no_two_codes_share_a_hint`, `no_hint_names_release` and `every_code_is_a_code_word`. A new closed refusal for `--agent generic|agy` must join this table with a hint of its own.

@history_item n=19 marker=amd-64rglrie
**amd-64rglrie** — (home-and-code-bearing-file-integrity) placed the start's home-tree check before the wrapper log opens: a refusal opens no log, writes no line and starts no child. The unknown-agent refusal must come before even this (no home read, log, pin, spawn or frame), and its place among the existing exit-1 and exit-2 refusals is P3's to read.

@history_item n=20 marker=amd-rhpvycfa
**amd-rhpvycfa** — (unix-endpoint-and-home-hardening) added the socket-directory check to the run start before any bind, and revive's start shares it. This is one more rung of decision/run-checks-before-child-spawn, the order the agent refusal must precede.

@history_item n=21 marker=amd-5awucuml
**amd-5awucuml** — (home-and-code-bearing-file-integrity) the hook's event and dialog paths run the instance check before any config.json read or obs init, and the refused cases fail open with nothing written. `viola hook --agent` parsing must keep decision/hook-instance-check-first and the silent fail-open.

@history_item n=22 marker=amd-ecjzx2kw
**amd-ecjzx2kw** — (server-verification-before-any-frame) named the hook fail-open matrices by their functions, `hook_fails_open_silently_within_the_spine_bound` and `hook_dialog_tier_fails_open_silently`, under the 1.0 s bound. A clap error is a row of that matrix, so an unknown `--agent` word on `viola hook` must exit 0 with empty streams (decision/hooks-fail-open), not refuse.

@history_item n=23 marker=amd-53cvkxi4
**amd-53cvkxi4** — (status-line-interception-removed) narrowed contract/viola-hook/exit-code and /stdout to `viola hook <event>` alone, retiring the statusline arm. These are the hook contract rows that the `--agent` flag on hook must leave true.

@history_item n=24 marker=amd-umfgzpfz
**amd-umfgzpfz** — (unix-endpoint-and-home-hardening) recorded the timed hook path at a mean of 2.0 to 2.3 ms with every added check, under `SPINE_DEADLINE`. Any agent parsing added to `viola hook` sits in this timed path (decision/hook-deadline-timing, decision/performance-budget-tests-for-hook-deadlines).

@history_item n=25 marker=amd-wyfbpfsd
**amd-wyfbpfsd** — (budget-gate-removed) added decision/retired-words-as-fixtures: old own-format shapes live as committed fixtures under a viola-0.1.0 directory that the identifier probes skip. This is the precedent for holding an "older snapshot/log with no kind" as a fixture.

@history_item n=26 marker=amd-xntsyub4
**amd-xntsyub4** — (budget-governor) scoped decision/state-files-never-hand-written: a reader's own unit cases may plant a malformed state file only by writing through the writer and then padding, replacing or re-versioning the bytes. This constrains how an older kind-less snapshot is made for the replay cases.

@history_item n=27 marker=amd-wxxquupj
**amd-wxxquupj** — (a-new-cli-version-stamped-automatically) decision/single-writer-state-files: only the wrapper writes snapshot.json and only verify writes stamps.json. Recording the kind in the snapshot must keep the wrapper as its single writer (guard `only_the_wrapper_writes_the_snapshot_and_only_verify_the_stamps`).

@history_item n=28 marker=amd-irieg6c7
**amd-irieg6c7** — (home-and-code-bearing-file-integrity) E5 built: the replay's six product readers are revive, `list`'s `board::read`, hook connect, statusline serve (since retired), run's collision check and `live_endpoint`, with `chaos_snapshot_replay.rs`. These are the readers whose output must stay unchanged for a `claude` instance when the kind replays.

@history_item n=29 marker=amd-6grdlnwe
**amd-6grdlnwe** — (dialog-hold-for-the-driver) `state_events.rs` round-trips every kind by the rule "the length of `EventKind::ALL`" (16 then). If the kind is recorded as a new event kind, contract/event-line/round-trip and the wait-wake set rule (`WAIT_WAKE`) must take it.

@history_item n=30 marker=amd-hlgfwft6
**amd-hlgfwft6** — (self-healing-state) gave the reader its three counts: torn lines and unknown kinds are counted and not returned, and a known-kind line with unknown keys is counted once and returned (decision/defensive-log-reader). An older build reading a kind field it does not know relies on this.

@history_item n=31 marker=amd-4cs5rgtp
**amd-4cs5rgtp** — (the-board-viola-list) landed the forward-compat `list --json` leg (`chaos_forward_compat.rs`) and `e5_list_reads_a_live_wrapper_through_the_replay`. These are the existing guards that a new kind field or line must keep green (decision/forward-compatible-log-reading, decision/list-reads-live-through-replay).

@history_item n=32 marker=amd-s7tr7co2
**amd-s7tr7co2** — (viola-open-2) the fake agent stands as foot, the terminal stand-in. `viola open`'s closed argv to its spawned `viola run` is observed through that stand-in (decision/fake-agent-on-test-path, decision/fake-agent-as-claude).

@history_item n=33 marker=amd-ajzq5lzc
**amd-ajzq5lzc** — (viola-up) added contract/fake-foot/spawn-record: the fake foot appends each spawn's pid and argv. This is the witness for open passing `--agent` (or nothing, for the `claude` default) in the argv it builds.

@history_item n=34 marker=amd-a26mdwbk
**amd-a26mdwbk** — (viola-adopt) added decision/child-argv-read-from-proc: a claim about the child's argv is read from the live child's /proc cmdline, because the fake agent's start receipt records no argv. Any check of how `--agent` changes or keeps the child's argv must follow this rule.

@history_item n=35 marker=amd-2rhnl4jm
**amd-2rhnl4jm** — (version-done-check) contract/fake-agent-cli/argv-only-options: options come from argv and a fake-args file beside the exe, never from the environment, and hyprctl and foot read a mode file. If a test agent kind is ever driven, it must keep to this rule (decision/agents-stub-from-files-no-env).

@history_item n=36 marker=amd-uytq4qvd
**amd-uytq4qvd** — (session-workspace-restored-by-up) added the except to decision/test-viola-drops-session-vars: a test of a start's origin word reads the runner's inherited VIOLA_NAME. This is the precedent for start-recorded attributes whose tests depend on the spawn environment.

@history_item n=37 marker=amd-rseb4e6d
**amd-rseb4e6d** — (console-scaffold) added decision/boot-paths-declared-once: the boot paths are the binary entry point and the one shared start that run, revive and adopt go through. A chunk that changes either one changes the boot path. Threading the kind through run's start does exactly that.

@history_item n=38 marker=amd-gofdfhay
**amd-gofdfhay** — (exit-cause-code-catalogue) `tests/support/start.rs` shares the start setups (`first_life`, `stopped_life`, `kill_wrapper`, …), and no root test file copies them (decision/one-shared-test-helper). New kind cases must reuse these helpers.

@history_item n=39 marker=amd-dtswm36t
**amd-dtswm36t** — (exit-cause-code-catalogue) revive's `--json` exit-1 codes, from refusals of the start it shares with run, are each a table row. Revive reads an older log and must keep its rows (contract/revive-refusal-code/*) unchanged for a `claude` instance. Revive per adapter is a separate route entry.

@history_item n=40 marker=amd-2pa3sfd6
**amd-2pa3sfd6** — (mcp-server-for-drivers) the sync-crate list and the sole-root tokio ban were trimmed to the crates that hold them. If the kind's type lands in a new or different contract crate (viola-agent or viola-core, under OF-3), decision/sync-crates-compile-without-features and decision/tokio-banned-per-sync-crate apply: a crate joins the list when it is created.

@history_item n=41 marker=amd-grv2mh3q
**amd-grv2mh3q** — (console-scaffold) decision/literal-test-oracles gained one except, the relied-row count. Otherwise oracles are literals and never the product's own list. The closed agent words, and any refusal word for them, are asserted as literals in tests.
