# Documentation

<!-- description: Index of the Isolyn documentation: getting started, integration examples, the CLI and HTTP API, the execution contract, security, benchmarks and development records. -->

To try Isolyn, start with [getting started](guide/getting-started.md), then the [integration examples](guide/examples.md). If something fails, see [troubleshooting](guide/troubleshooting.md). To check the performance figures yourself, follow [reproducing the benchmarks](performance/reproduce.md). The project website, with an overview of the architecture, runtimes, performance and security, is at [isolyn.dev](https://isolyn.dev/).

## Using Isolyn

- [Getting started](guide/getting-started.md): install the published 0.1.1 release and run a first workload from the CLI and over HTTP.
- [Integration examples](guide/examples.md): agent tools (E1), a Rust plugin host (E2), and a job worker on WebAssembly and gVisor (E3), each verified in CI.
- [Troubleshooting](guide/troubleshooting.md): real error messages and what to do about each error code.
- [Hands-on evaluation guide](guide/evaluation-guide.md): build, configure and call Isolyn from the CLI, HTTP, Python, Node.js and Rust.
- [CLI and local HTTP API](reference/api.md), with its [JSON schema](api/isolyn-v1.schema.json) and [client examples](reference/api-examples.md).
- [Execution contract](reference/execution-contract.md): what a workload can rely on.
- [gVisor native runtime](reference/gvisor.md): operator requirements and native verification records.
- [Platform and backend compatibility](guide/compatibility.md): what is verified on each platform, and the prebuilt binaries.
- [Limitations](guide/limitations.md): what Isolyn does not do, or does not do well.

## Design and security

- [Product requirements](architecture/prd.md) and [architecture](architecture/architecture.md).
- Architecture decisions: [foundation](architecture/adr/0001-foundation.md) and [runtime backend](architecture/adr/0002-runtime-backend.md).
- [Threat model](security/threat-model.md) and the [security verification matrix](security/security-verification.md) that maps each threat to tests and evidence.
- [M1 security review](security/m1-security.md).
- [Dependencies and supply chain](security/dependencies.md).

## Evidence

- [Benchmarks](performance/benchmarks.md): methods and results.
- [Reproducing the benchmarks](performance/reproduce.md): on your own machine or in a fork.
- [Evidence index](benchmarks/README.md): every raw result file, with its run.
- [GitHub Actions usage ledger](project/actions-ledger.md).

## Planning and review

- [Roadmap](project/roadmap.md).
- [Writing guide](project/writing-guide.md): wording, terms and claims for public text.
- Milestone plans: [M3](records/m3/M3_PLAN.md), [M4](records/m4/M4_PLAN.md) and [M5](records/m5/M5_PLAN.md), with the [M5 competitor proposal (checkpoint C1)](records/m5/M5_C1_COMPETITORS.md), its [Tier C addendum (deferred to a later milestone)](records/m5/M5_C1_TIER_C_ADDENDUM.md), the [competitive comparison](performance/m5-competitive.md) and the [native disconnect root-cause analysis](records/m5/M5_NATIVE_DISCONNECT.md). The [M6 plan](records/m6/M6_PLAN.md) (open-source readiness) closed on 2026-12-12 with the publication of 0.1.0 ([M6 acceptance](records/m6/M6_ACCEPTANCE.md)). The [M7 plan](records/m7/M7_PLAN.md) (public launch and adoption) is in progress; see the [development records](records/README.md).
- [Repository review](records/m5/REPOSITORY_REVIEW.md), [competitive engineering](architecture/competitive-analysis.md) and the [v0.1.0 release checklist](project/release-checklist.md), with the [G2 release candidate report](records/m6/G2_RELEASE_CANDIDATE.md) and the [v0.1.0 release notes](records/m6/RELEASE_NOTES_v0.1.0.md).
- [Name, package and trademark check](records/m5/NAME_RESEARCH.md).
