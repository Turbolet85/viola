# Security validation — route draft

## Rewrite
- `Launch profile per adapter`: "per-adapter environment strip" → "per-adapter environment strip, the CLAUDE identity floor always removed for every adapter, names only"
  Reason: per security-plan §Secret Management (R8 strip, messaging token and socket count as secrets), a generic or agy child must never inherit the identity floor, whatever its own profile declares.
- `Launch profile per adapter`: "model word with `/` and `:`" → "model word with `/` and `:` under a closed grammar, one argv element of a direct spawn"
  Reason: per security-plan §Input Validation (launch flags checked, launch pair argv crossing), loosening the model-word grammar widens a validated boundary and needs its argv-only crossing kept.
- `Generic send`: "paste then a separate submit after a settle" → "paste-text validated on client and wrapper, then paste and a separate submit after a settle"
  Reason: per security-plan §Input Validation (paste validation on both sides, control characters refused and never stripped), the new two-step generic send must keep the breakout guard that the Claude bracketed paste relies on.
- `Generic output tail`: "bounded escape-stripped output since the last send" → "bounded, escape-stripped output since the last send, content kept off process-log lines and error bodies"
  Reason: per security-plan §Data Protection and §Error Handling (user content only in diagnostics, no upstream text in errors), the raw child output is upstream content.
- `viola emit lifecycle kinds`: "closed per-kind schema on bounded stdin" → "closed per-kind schema on MAX_FRAME-bounded stdin, re-validated by the wrapper, parser in fuzz scope"
  Reason: per security-plan §Input Validation (server-side re-validation, parser fuzz scope) and §Anti-Patterns (a new channel input needs mapping to the IPC controls), emit is a new external parser seam.
- `Emitted session and last message`: "session id kept, replaced on reset" → "session id kept only in a closed shape, replaced on reset"
  Reason: per security-plan §Input Validation (session id on child argv has a closed shape), the emitted id later goes onto agy's resume argv.
- `Emitted blocking dialogs`: "answered on CLI and MCP" → "answered on CLI and MCP under the unverified-CLI gate per adapter, closed answer enums"
  Reason: per security-plan §Authentication and §Anti-Patterns (dialog answers need a verify stamp; closed answer behaviour), non-null permission answers for non-Claude agents need the gate stated, or they skip it.
- `agy declarative profile`: "resume by session id" → "resume by a closed-shape session id as one argv element, never a shell"
  Reason: per security-plan §Input Validation (session-id argv closed shape, no shell), agy resume carries a logged value onto a child command line.
- `agy hook shim`: "hooks onto `viola emit`" → "hooks onto `viola emit` by an absolute viola path, never a PATH lookup"
  Reason: per security-plan §Anti-Patterns (hook and MCP commands use an absolute viola path), a PATH lookup on every hook event hands code execution to whatever comes first on the session's PATH.
- `Mixed-fleet board and console`: "agent kind on `list`, `--json`, MCP and the console" → "agent kind on `list`, `--json`, MCP and the console, shown only when it re-parses as a closed kind word"
  Reason: per security-plan §Input Validation (the board shows recorded fields only when they re-parse), the kind is a recorded value read back from the snapshot.
- `Agent adapter seam`: "one adapter contract behind run, hook, revive, up and MCP" → "one adapter contract behind run, hook, revive, up and MCP; new crates under cargo-deny and the sync-crate tokio ban"
  Reason: per security-plan §Dependency Security (the cargo-deny gate and the tokio ban checked for each sync crate), a new adapter crate must join the existing gates from the start.
