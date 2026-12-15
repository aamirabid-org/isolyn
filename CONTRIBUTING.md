# Contributing

Isolyn is experimental and has a single maintainer. Open an issue to discuss a
substantial change before you start on it.

This project follows the [Code of Conduct](CODE_OF_CONDUCT.md). Do not report
security issues publicly. Follow [SECURITY.md](SECURITY.md) instead.

## Building

CI builds and tests with Rust 1.100.1 and also checks that the crate builds
with its minimum supported version, Rust 1.95. Use 1.100.1 to match CI.

```sh
cargo build --locked                  # library only
cargo build --locked --features cli   # library and the isolyn binary
```

The default library build must not pull in the service dependencies (`hyper`,
`hyper-util`, `base64`, `toml`). CI checks this.

## Test tiers

| Tier | Where it runs | Command |
|---|---|---|
| Standard | Any machine | `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings` (also with `--features cli`), `cargo test --locked --features cli` |
| Linux standard | Disposable Linux container | `sh scripts/verify-linux.sh linux/amd64 standard` (needs Docker) |
| Adversarial | Disposable Linux container, CI only | `sh scripts/verify-linux.sh linux/amd64 adversarial` |
| Native gVisor | GitHub-hosted Linux runner, CI only | `.github/workflows/gvisor-native.yml` |

Notes on the tiers:
- Some tests are Linux-only. They compile and run only in the Linux tiers.
- The adversarial and native gVisor suites run hostile fixtures. They exhaust
  memory, fork, spin and attempt escapes, and the native suite needs root to
  configure cgroups and runsc.
- Run them only where CI runs them, never on a workstation that has
  credentials or production access.
- A pull request runs the standard and adversarial suites on Linux AMD64 and
  ARM64. The maintainer starts the native workflow when a change affects the
  gVisor backend.

## Changes

Keep each change small. Include tests for the behavior it changes, and cover
the failure paths, not only the success path:
- rejected input;
- deadlines and cancellation;
- output bounds;
- cleanup after failure.

The security model rests on a few rules:
- Capabilities are denied by default.
- A backend that cannot meet a request rejects it. Nothing falls back to
  running on the host, and no isolation control is weakened to make a test
  pass.
- Errors are explicit.
- A change to the execution contract or the security model must update
  [docs/reference/execution-contract.md](docs/reference/execution-contract.md) or
  [docs/security/threat-model.md](docs/security/threat-model.md) in the same pull request.
  Record the decision under [docs/architecture/adr](docs/architecture/adr/README.md) when it changes either one.

Add a dependency only when it is clearly needed. Resolved versions are pinned
in `Cargo.lock`. `cargo-deny` and `cargo-audit` check licenses, sources and
advisories (see [docs/security/dependencies.md](docs/security/dependencies.md)).

## Evidence

Claims about security or performance need evidence that someone else can
reproduce:
- Benchmark and verification output lives under `docs/benchmarks/`, with the
  CI run ID in the filename.
- Every file there is listed in `docs/benchmarks/README.md`; run
  `python3 scripts/check-benchmark-index.py` to check.
- Each security control in
  [docs/security/security-verification.md](docs/security/security-verification.md) names the tests
  that verify it; `scripts/check-security-matrix.py` checks that those tests
  exist.

## Documentation and website text

Public text follows the [writing guide](docs/project/writing-guide.md):
American English, no dashes as punctuation, exact security wording, and
performance claims tied to a run and its conditions.

## Commits and pull requests

Use a short imperative subject with a type prefix: `feat:`, `fix:`, `test:`,
`docs:`, `refactor:` or `ci:`. Mark a breaking change with `!` and record it in
[CHANGELOG.md](CHANGELOG.md).

Report the commands you ran and their results in the pull request, including
any tests you skipped and why. For a runtime-specific failure, include the
platform, kernel, and the Wasmtime or runsc version.

Do not include secrets, private data or third-party artifacts that you may not
share.

## License

Isolyn is licensed under [Apache-2.0](LICENSE). Under section 5 of that license,
any contribution you intentionally submit is provided under the same license
unless you state otherwise.
