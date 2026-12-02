# Host Recipes

Shell mechanics of the Bash tool on this host: recurring ways a recipe breaks. Every rule is measured on live work, not hypothetical.

## Paths & probes
- `cwd` may or may not persist across calls — anchor cross-call paths absolutely, or use `( cd X && … )` (Bash guard blocks bare `cd`; compound `cd` can trip a permission prompt).
- Zero-is-healthy probes (`grep -c`/`grep -q`) exit non-zero on no matches and abort `&&` chains — suffix `|| true` or chain with `;` (prefer `;` over `&&` for optional probes).

## Transports (JSON & documents)
- Never build JSON or multi-KB docs via shell quoting (`printf` collapses escapes). Write whole docs via the write tool (guard refuses `cat`/`tee` heredoc targets); append ledgers via validated `json.dumps(json.loads(...))`.
- Inline `python -c` is fine for a short, quote-free, single-expression probe; anything longer, quote-bearing, or document-carrying goes through a scratchpad file run by path.

## Compounds, processes & exit codes
- Split `rm -rf` + `mkdir` + launch into granular steps with fresh unique dirs (no `rm` in launch paths). Never `pgrep -f`/`pkill -f` on a pattern in your own cmdline — select via `ps -eo pid,comm,args` and act by pid.
- Read `$?` from bare commands — `| tail`/`| head` report the pipe's last exit (masking red gates); redirect output to a file and inspect it. Printed tool verdicts outrank unisolated `$?`.

## Encoding & heredocs
- Heredoc terminators must be column-0 and whitespace-exact. Repo pins LF via `.gitattributes` (`i/lf w/lf`); never write CRLF into a pipeline file or fix terminators with a terminator-agnostic script.

## Session Additions
- 2026-09-24: `grep` over a glob matching one file prints no `file:` prefix, so exemptions keyed on `^[^:]+:[0-9]+:` miss — use `grep -H` whenever a later stage parses the prefix.
- 2026-10-07: A backgrounded command's output file ends with the harness exit line, not the command's last line — match summaries anywhere in the file, or wait on the completion notice.
- 2026-10-10: `TMPDIR` is unset on this host, so redirects against it land at `/` and fail — write scratch output under the session scratchpad's path.
- 2026-10-17: An ad hoc `viola list` in the session shell reads the host's real `claude agents --json` — put the fake agent first on `PATH` when probing `list`, as tests do.
- 2026-10-27: Read a process listing whole before naming what runs or hangs: `| head -N` hides rows past N and misses live processes.
- 2026-11-15: Scripts naming paths under `target/e2e-home` must keep them as spelled and never resolve symlinks: the link targets per-user tmpfs, breaking root-relative spellings and leaking host paths.
- 2026-11-24: Scripted edits (python, sed) fire no PostToolUse hooks (including rustfmt): end scripted `.rs` edits with `cargo fmt --all` in the same step, before any gate reads them.
