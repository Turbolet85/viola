# design · standing conventions

- S1 · each new console witness test reads the frame as ASCII-only words with control characters escaped, colour never the only cue · surface-cli · surface
  decision/ascii-only-human-output · ASCII-only human output — Human output is ASCII only (`->`, `[RB]`, `[/ ]`, `[  ]`). · except: the fleet console's editing line echoes the typed text as typed, UTF-8 included, controls escaped
  decision/cli-ascii-only · ASCII-only CLI output — CLI output is ASCII only, separators included, at high density. · except: the fleet console's editing line echoes the typed text as typed, UTF-8 included, controls escaped
- S2 · each new console witness test asserts keys and frame lines against the fleet console keys and view rows, never against a key or line those rows do not state · surface-console
