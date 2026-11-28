# layouts · standing conventions

- S1 · a console test drives the built console under an outer PTY in a home the test owns, and reads its verdict from the console's records and the verbs it runs, never from the screen · surface-console
- S2 · state is always a printed word and colour only a second cue beside it, for every new line or check the chunk asserts · surface-cli
  contract/cli-token-rendering/color-accent · CLI token rendering · color-accent — The design system's attention SGR token at truecolor, 256 or 16-colour depth, set only on the DIALOG word and always followed by the uncoloured kind word.
  contract/viola-list-board/stale-row-dim · viola list board · stale row — A wrapped stale row is dim from its first byte to its last, NAME dim and bold.
  contract/viola-list-board/stale-row-with-dialog · viola list board · stale row with a dialog — On a cocked and stale row, the DIALOG word stays amber and not dim, while the kind word and the rest of the row stay dim.
  decision/amber-means-dialog · Amber means DIALOG only — Amber means `DIALOG` and nothing else, and `stale` is SGR dim in the terminal.
