# v0.1.0 release checklist (preliminary)

Status: preliminary, prepared on December 11, 2026, for M6. Nothing here is implemented yet. M6 starts after M5 closes. Publishing anything requires the owner's approval.

The first public release is experimental. Its documentation must describe only verified capabilities, and must state the security and platform limits in the same place as the features.

## Blocking items

| Area | Requirement | Current state |
|---|---|---|
| Name | Package and trademark clearance for "Isolyn" on crates.io and GitHub | Pending, per the README |
| Security disclosure | `SECURITY.md` with a private reporting channel, supported versions and response targets. Private vulnerability reporting enabled on the public repository. | Stale: describes the design stage (review R1) |
| Known limitations | One limitations section linked from the README, API reference and release notes, covering the [M5 classification](M5_PLAN.md#5-limitations-and-release-classification) | Spread across the threat model, API and roadmap |
| Claims | Every performance or security statement in the README and release notes links to M5 evidence, with its isolation class and runner | Evidence exists through M4. Competitive results come from M5. |
| Crate packaging | `include` list; metadata (`repository`, `readme`, `keywords`, `categories`, a tested `rust-version`); `cargo package` passes in CI; `cargo publish --dry-run` reviewed | `publish = false`, and the package includes agent files and evidence (R2, R13) |
| Public API | A decision on R6 and R16 made before the first publication. `cargo doc` with no broken links. Rustdoc on every public item. | `wasmtime::Error` is exposed |
| Dependencies | M5 dependency policy passing. Third-party license notices for the binary. | Planned in M5 |
| Release binaries | A decision on whether to ship binaries. If shipped: `isolyn` built for `x86_64-unknown-linux-gnu`, and possibly `aarch64-unknown-linux-gnu`, Wasmtime only on ARM64. Built in CI from a tag, with SHA-256 checksums and build provenance. | Not started |
| Versioning | SemVer 0.x policy: what may break in 0.y, and the stability of the JSON contract (`/v1` and schema version) | Contract is versioned as `/v1`. Crate policy unwritten. |
| Changelog | `CHANGELOG.md` with a v0.1.0 entry summarizing M1–M5 | Not started (R13) |

## Required for a usable first release

| Area | Requirement |
|---|---|
| Installation and quick start | README quick start: build or download, write a configuration, `check`, `run`, `serve` in under ten commands. Tested in CI on a clean runner. |
| Platform matrix | Stated support: Linux AMD64 with Wasmtime and gVisor (native requires the documented root worker); Linux ARM64 and macOS with Wasmtime only, ARM64 being development use |
| Examples | `examples/embed.rs` and `examples/workloads/` from M5, plus the `docs/api/examples` clients, all built or run in CI |
| API documentation | API reference, JSON schema and execution contract checked against the implementation. Rustdoc published, or generated in CI. |
| Contributor onboarding | Rewritten `CONTRIBUTING.md`: building, test tiers, why native and adversarial tests run only in CI, evidence rules, commit conventions. Issue and PR templates. `START_HERE.md` removed. |
| Reproducible benchmarks | Every published figure is regenerated from `docs/benchmarks/` by checked-in scripts, with the index and reproduction commands |
| Community readiness | Repository visibility, description and topics. Code of conduct, if the owner wants one. Labels. A support statement: experimental, best effort. |
| GitHub release | Tag `v0.1.0` from a commit with green CI and a green native run. Release notes listing capabilities, limitations and evidence links. Approved by the owner before publication. |

## Release verification run

Before tagging:

- A full Linux CI run and a native workflow run on the release commit.
- The dependency job.
- `cargo package` and `cargo publish --dry-run`.
- The evaluation guide rerun against the release build.
- A documentation link check.

Record the run IDs in the release notes. Preserve the evidence for a potential later SoftwareX submission, without a separate academic workstream.
