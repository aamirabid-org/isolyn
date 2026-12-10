# Isolyn

Run short-lived WebAssembly modules and Linux workloads through a common execution interface. The engine selects a compatible backend from an explicit policy, rather than requiring callers to manage each runtime themselves.

The first release targets developers embedding custom functions in SaaS products and workflow systems. AI code execution is a secondary use case.

## Status

M1 has a synchronous Rust library for operator-registered WASI Preview 1 commands. The experimental profile, verification commands and outstanding tests are documented in the [execution contract](docs/EXECUTION_CONTRACT.md). Package and trademark clearance is pending.

With stable Rust installed, run the benign echo fixture and rejection tests with `cargo test --locked`. Run the adversarial tests only in a disposable Linux environment.

Start with [requirements](docs/PRD.md), [architecture](docs/ARCHITECTURE.md) and [threat model](docs/THREAT_MODEL.md). The [roadmap](docs/ROADMAP.md) defines the first implementation slice.
