# A11y validation — route draft

## Insert
- Between `Live Overseer to visible agy loop` and `Version done-check`: **"Fleet a11y verification — output-discipline and outer-PTY boundary cases for generic and agy; console keyboard reach; SC 1.3.2 + 1.4.1 + 3.3.1 + 3.3.3"** (epoch: `Epoch 6 — Polish & ship`)
  Reason: a11y-plan §5 Keyboard Navigation hands the console's keyboard reach to a route entry named «Fleet a11y verification», which the draft lacks; it also gives the four critical paths (§1) a Polish verification chunk. The 7 Bootstrap items need no chunks of their own: they are N/A or already in place per §3 Harness Contract (no a11y tool or artifact, portable-pty inherited, cases inside the existing coverage suite).

## Rewrite
- `Generic worker start (v3-07)`: "visible terminal, wheel, placement, focus, pause, release, list; no Claude flag or stamp" → "visible terminal holding zero viola bytes; human keys never blocked; focus, mouse and resize never move the wheel; pause, release, list"
  Reason: per a11y-plan §4 `portable-pty-outer-pty-driver` and `wheel-ignores-terminal-events`, the TUI boundary guarantees must hold for every wrapped child, generic included, and the draft leaves them out.
- `Generic send (v3-08)`: "paste then a separate submit after a settle" → "paste then a separate submit after a settle that falls on the driver, never delaying a human key"
  Reason: per a11y-plan §8 `time-bounds-never-on-human`, the time bounds are a closed list, so the new settle bound has to be declared as falling on the driver.
- `Generic output tail (v3-09)`: "bounded escape-stripped output since the last send" → "bounded escape-stripped output since the last send, remaining C0/C1 bytes escaped except newline and tab"
  Reason: per a11y-plan §1 `control-character-escaping`, `last` text escapes control bytes instead of passing them raw, and the stripped tail must keep that rule.
- `viola emit lifecycle kinds (v3-10)`: "closed per-kind schema on bounded stdin" → "closed per-kind schema on bounded stdin; listed in a `--help` group row"
  Reason: per a11y-plan §4 `cli-help/served-verbs-only` and `cli-help/group-labels`, every served verb sits under a `--help` group label, which is the CLI's structural equivalent of a landmark.
- `Mixed-fleet board and console (v3-16)`: "agent kind on `list`, `--json`, MCP and the console" → "agent kind as a printed word on `list`, `--json`, MCP and the console; caption literal re-pinned; console keeps the 80x24 floor"
  Reason: per a11y-plan §11 `list-captions-fixed` (SC 3.2.4) and §6 `state-carried-by-printed-word`, a new board column changes the pinned `CAPTION` that the console reuses, and the new state must show as a word, never as colour alone.
