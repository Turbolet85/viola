# security · standing conventions

- S1 · every new test runs under its own home, never the user's viola home or Claude home · secret-management
  decision/e2e-home-removal-own-dirs-only · Test-side removal only of its own dirs — A test-side removal under target/e2e-home never takes anything but a dir the test side itself created.
  decision/no-secrets-in-git · No secrets or local homes in git — .env files, local --home test directories and signing material are never committed to git.
  decision/test-homes-gitignored · Test homes kept out of git — Local --home test directories are git-ignored so recorded state never lands in git.
  decision/test-removal-own-dirs-only · Test-side removal only of test-created dirs — A test-side removal under the e2e home takes only a directory the test side itself created, by its owner record, its own temp dir or its session name prefix, or another build's stamp dir whose lock it takes with try_lock.
- S2 · every new test seam sits only under the fake-agent feature · security-anti-patterns
- S3 · every new crate is unpublishable, built locally from source · threat-model-summary
  decision/local-cargo-install · Local install from source — viola is installed locally with cargo install --path . and runs only on the local machine.
- S4 · every new dependency is exact-pinned, crates.io-sourced and inside the deny graph · dependency-security
- S5 · every new error type follows the error-enum convention with fixed display messages · error-handling
