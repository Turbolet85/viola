@task_prose part=chunk
First, the carry: a hook's frame write to the wrapper ends, written whole or cut and read send-deadline, within 500 ms TOTAL from the write's start whatever the reader's pace, replacing today's per-blocked-send timeout.
It adds a witness for that bound: a slow steady reader taking a few bytes at a time, red on today's tree, made deterministic by a bounded reading rather than a sleep-timed race.
Then the entry's line: the test harness's boot takes an agent choice (--agent), and boot's readiness wait and status's document read per the booted adapter's kind.
It handles unstamped sessions, a booted session whose adapter takes no viola verify stamp, and adds a fake stand-in program put first on a test PATH so no test reaches a real agent CLI.
At the wrap it re-amends the six named rows on the hook send bound on a new answer card.
@task_file n=1 path=crates/viola-channel/src/client.rs mark=edits
what: the channel client a hook writes its frame through to the wrapper's socket — edits: the SEND_DEADLINE bound and the socket send timeout set from it
@task_file n=2 path=crates/viola-e2e/src/bin/viola-harness.rs mark=edits
what: the test harness program viola-harness — edits: its boot, status and cleanup and their JSON documents
@task_file n=3 path=scripts/agent-run.sh mark=re-reads
what: the thin shim over the test harness, its contract kept unchanged
@task_item n=1 part=needs
The hook frame write bound: 500 ms counted from the write's start, in total, ending in a whole write or a cut read as send-deadline, regardless of how slowly yet steadily the wrapper reads.
@task_item n=2 part=needs
The send-deadline outcome a hook reports when its frame write is cut, as the word a reader of the hook's result sees.
@task_item n=3 part=needs
The test harness boot taking the agent choice, and the launch pair it passes to viola run after the dashes, with claude the only adapter that exists in code today.
@task_item n=4 part=needs
Readiness per adapter kind: what the harness waits on after boot before a session counts as ready, and what replaces the viola verify stamp for an adapter that takes none.
@task_item n=5 part=needs
The harness status document per adapter kind, and what a status promises for an unstamped session.
@task_item n=6 part=needs
The viola verify stamp record as the reading the harness keys readiness on for a claude session, and its absence for other kinds.
@task_item n=7 part=needs
The passed start output of viola run as what the harness reads back when it boots a session.
@task_item n=8 part=needs
The fake stand-in program on a test PATH: a test-only program first on PATH so no test starts a real claude, agy, pi or hermes and no live rig, window or mutation run is started.
@task_item n=9 part=needs
The machine-readable output rule over the harness's JSON documents: one document per call, results on stdout and the rest on stderr.
@task_item n=10 part=needs
The new deterministic test of the slow steady reader and the tests of boot, status and cleanup per adapter kind, none of them timed by sleep or luck.
@task_item n=1 part=not_needed
The web surface: viola renders no page and this chunk adds none.
@task_item n=2 part=not_needed
The terminal fleet console: its frame floor, key line, redraw and off-loop reads; the chunk touches no console drawing.
@task_item n=3 part=not_needed
The fleet board of viola list: its columns, row order, truncation, colour depth, stale rows, links block and BAY line.
@task_item n=4 part=not_needed
CLI token rendering and styling: colour roles, SGR styling, spacing, radius, motion tokens and TTY expression level.
@task_item n=5 part=not_needed
The viola send output and readback mirror lines, and the viola wait, last and answer outputs.
@task_item n=6 part=not_needed
The viola mcp tools and their tool results.
@task_item n=7 part=not_needed
viola revive: its list, refusals, preflight order and JSON error codes.
@task_item n=8 part=not_needed
viola link and unlink output, viola plugin install output, viola switch output and the wheel verb output of pause and release.
@task_item n=9 part=not_needed
Help text and hints: the viola --help groups, per-verb usage and the hint wording rules for refusals.
