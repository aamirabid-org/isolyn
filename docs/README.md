# Documentation

## Using Isolyn

- [Hands-on evaluation guide](EVALUATION_GUIDE.md): build, configure and call Isolyn from the CLI, HTTP, Python, Node.js and Rust.
- [CLI and local HTTP API](API.md), with its [JSON schema](api/isolyn-v1.schema.json) and [client examples](api/examples/).
- [Execution contract](EXECUTION_CONTRACT.md): what a workload can rely on.
- [gVisor native runtime](GVISOR.md): operator requirements and native verification records.
- [Platform and backend compatibility](COMPATIBILITY.md): what is verified on each platform, and the prebuilt binaries.
- [Limitations](LIMITATIONS.md): what Isolyn does not do, or does not do well.

## Design and security

- [Product requirements](PRD.md) and [architecture](ARCHITECTURE.md).
- Architecture decisions: [foundation](adr/0001-foundation.md) and [runtime backend](adr/0002-runtime-backend.md).
- [Threat model](THREAT_MODEL.md) and the [security verification matrix](SECURITY_VERIFICATION.md) that maps each threat to tests and evidence.
- [M1 security review](M1_SECURITY.md).
- [Dependencies and supply chain](DEPENDENCIES.md).

## Evidence

- [Benchmarks](BENCHMARKS.md): methods and results.
- [Evidence index](benchmarks/README.md): every raw result file, with its run.
- [GitHub Actions usage ledger](ACTIONS_LEDGER.md).

## Planning and review

- [Roadmap](ROADMAP.md).
- Milestone plans: [M3](M3_PLAN.md), [M4](M4_PLAN.md) and [M5](M5_PLAN.md), with the [M5 competitor proposal (checkpoint C1)](M5_C1_COMPETITORS.md), its [Tier C addendum (deferred to a later milestone)](M5_C1_TIER_C_ADDENDUM.md), the [competitive comparison](M5_COMPETITIVE.md) and the [native disconnect root-cause analysis](M5_NATIVE_DISCONNECT.md). The [M6 plan](M6_PLAN.md) (open-source readiness) is approved and in progress.
- [Repository review](REPOSITORY_REVIEW.md), [competitive engineering](COMPETITIVE_ANALYSIS.md) and the [v0.1.0 release checklist](RELEASE_CHECKLIST.md), with the [G2 release candidate report](G2_RELEASE_CANDIDATE.md) and the [draft release notes](RELEASE_NOTES_v0.1.0.md).
- [Name, package and trademark check](NAME_RESEARCH.md).
