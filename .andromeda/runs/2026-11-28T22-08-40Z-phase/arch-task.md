@task_prose part=chunk
A verification entry over the built terminal fleet console (`viola console`) and the fleet starts (`viola open`, `viola up`, `viola revive`): it re-measures the console against keyboard reach, no keyboard trap, states by word, focus visible, consistent identification and no spinner, and re-reads the fleet starts against the TUI boundary.
It builds only tests that witness what the console already does, driven under a pseudo-terminal with fake agents; any product change to the console is an operator fork, not built here.
It extends the R4b check of the founder's-host rehearsal script, rehearsal form only, with two items: two session-starts and a live parent edge per live instance, and `gone` read from the home's instance names against the board's live names.
@task_file n=1 path=scripts/r4-up.sh mark=edits
what: the R4 fleet-on-the-host check script, its R4b after-reboot reading of the fleet in rehearsal form against stand-ins — edits: the `after` phase (R4b) and its rehearsal's stand-ins
@task_item n=1 part=needs
Keyboard-only reach of the console: every console action (select, open, focus, send, answer a permission or a plan, last, pause, release, revive, switch, quit) reachable by keys alone from the list, per mode; these console actions stand on the CLI verbs of the same names and the console command.
@task_item n=2 part=needs
No keyboard trap: every console mode (the list, a confirm, an answer prompt, the editing line, a result shown, a refusal shown, the one-line frame below the 80x24 floor), every key that leaves each and where it lands, and how `q` and Ctrl-C behave in each; no row states a no-trap rule yet, and any new rule states only what the built console already does.
@task_item n=3 part=needs
States by word: wheel holder, instance liveness and state, selection, refusal, result and confirm each carried by a word in the frame, never by colour or position alone; the console draws no colour, read against the rules on colour environment variables and colour-free human output.
@task_item n=4 part=needs
Focus visible: what marks the selected row, and that the mark survives the 80-column cut and a redraw; column widths counted as terminal display width.
@task_item n=5 part=needs
Consistent identification: the label each verb, key and state carries across the 79-column key line, the prompts, the board and the help, measured against the board's item words (liveness, wheel, status, role, parent) and the session-liveness words live, stale and gone.
@task_item n=6 part=needs
No spinner: what the console draws while a child action it started runs, up to the 53.5 s bound, read against the rules for short-lived CLI verbs and their human output.
@task_item n=7 part=needs
Fleet starts keep the TUI boundary: what `open`, `up` and `revive` write to the operator's terminal and what they leave to the spawned terminal, read against the run-writes-only-the-child's-output rule, the no-document-once-the-child-held-the-terminal rule, up's parents-first order and selection rule, up writing no state, and revive in place.
@task_item n=8 part=needs
The console's children and starts reach the compositor only through the Hyprland seam with a closed argv; this chunk opens, moves, focuses or closes no window and makes no compositor dispatch, only read-only help, version or state queries, each named.
@task_item n=9 part=needs
R4b-1: the after phase reads each live instance's two newest session-start lines in its own events log, the same session id, the newer one after this boot, and prints words only, never a session id's characters.
@task_item n=10 part=needs
R4b-1: R4b reads green only with at least one live parent edge among the live instances, the parent being the lineage label of a board item.
@task_item n=11 part=needs
R4b-2: R4b reads the instance names under the home's instances folder against the board's live names, since the board omits gone instances, and reads red on a name not live; the plan states which of those names count against green (one released or gone before the reboot stands there too).
@task_item n=12 part=needs
R4b stays in rehearsal form over stand-ins, its live arm not fired; nothing is read of the real viola home or the real Claude config, and no real claude runs.
@task_item n=13 part=needs
Every test starts the console or a fleet start under a test-owned viola home and the test-scoped PATH against the fake agent only, nothing sent to a real instance and no key to a real terminal.
@task_item n=14 part=needs
A console mend (a new key, a new mode, a changed exit, a reworded label, a changed line, an indicator while an action runs) is not built; a new rule row lands only on the operator's word, so the tests witness the console's present behaviour.
@task_item n=15 part=needs
Watch: the local pre-push coverage merge once refused a truncated fake-agent coverage profile with no failed assertion; the new PTY tests run under that coverage merge and its floors.
@task_standing n=1
convention: each new test runs in its own viola home, cleaned by its owner, with its evidence surviving a killed test and its waits under the one shared bound
home: occupied-resources
@task_standing n=2
convention: each new test runs against the fake agent, never a live claude, with fake-agent seams only through the named test seam variables, never as configuration
home: ci-cd-approach
@task_standing n=3
convention: each new end-to-end test leaves zero panic lines, and its snapshots run in check mode only
home: project-directory-structure
@task_standing n=4
convention: each new OS-gated test names its reason and no test gate names another OS
home: cross-cutting-patterns
@task_standing n=5
convention: each new test file is linted under clippy with warnings denied, print macros and level macros banned, and joins its module tree with no orphan module
home: build-system
@task_item n=1 part=not_needed
The MCP server, its tools, results, stdin caps and exit codes: the chunk touches no MCP surface.
@task_item n=2 part=not_needed
Hook contracts, hook tiers, the hook-to-kind map and hook diagnostics: no hook changes.
@task_item n=3 part=not_needed
The capability ledger, viola verify, ledger stamps, probes and the trust writer code words: no verification of a CLI version is run or changed.
@task_item n=4 part=not_needed
The send pipeline's delivery rules (bracketed paste, paste bound and cut mark, typed-text normalisation, confirmation windows, local commands): the console's send is only reached by keys, not changed.
@task_item n=5 part=not_needed
Wrapper channel framing, protocol versioning, fault codes and peer admission: no channel method or frame changes.
@task_item n=6 part=not_needed
Pinned copies, the embedded plugin and plugin install: nothing about install or pinning changes.
@task_item n=7 part=not_needed
Release, dist, crates.io publishing, deployment and licensing: nothing ships here.
@task_item n=8 part=not_needed
The fuzz workspace, its toolchain and weekly fuzzing, and mutation testing at the epoch boundary: no fuzz target and no mutation run.
@task_item n=9 part=not_needed
config.json keys, configuration precedence and fallback: no configuration is read or added.
@task_item n=10 part=not_needed
Snapshot and log writers, atomic replacement, torn-line healing and crash-safe writes: the chunk writes no product state.
@task_item n=11 part=not_needed
Adopt and its refusals: adopt is no console action measured here.
@task_item n=12 part=not_needed
The child's argv, environment strip and launch pair: the fleet starts are read only for what they write to the operator's terminal.
@task_item n=13 part=not_needed
Usage-budget gating and model API calls: absent by design and untouched.
