# Isolyn

Run short-lived WebAssembly modules and static Linux AMD64 executables through a Rust library. Operators register artifacts by digest and run them through the Wasmtime or gVisor executor with explicit limits and capability requirements.

The first release targets developers embedding custom functions in SaaS products and workflow systems. AI code execution is a secondary use case.

## Status

M4 is complete. The library supports WASI Preview 1 through Wasmtime and static Linux AMD64 ELF through pinned gVisor systrap. The [execution contract](docs/EXECUTION_CONTRACT.md) describes both profiles. A managed engine selects among operator-approved variants by policy and admits work through a bounded queue and worker pool. The optional `isolyn` binary exposes the engine through a CLI and a loopback HTTP API with a published [JSON contract](docs/API.md). The [roadmap](docs/ROADMAP.md) tracks verified milestones. M5 (competitive engineering) is complete and awaits owner acceptance: [acceptance record](docs/ROADMAP.md#m5-acceptance), [competitive comparison](docs/M5_COMPETITIVE.md), [benchmarks](docs/BENCHMARKS.md) and the [security verification matrix](docs/SECURITY_VERIFICATION.md). M6 has not started; its [proposed plan](docs/M6_PLAN.md) is under review. Package and trademark clearance is pending.

With stable Rust installed, run the benign echo fixture and rejection tests with `cargo test --locked`. Run the gated adversarial and native tests only in the documented disposable Linux environments.

To try it as an application developer, follow the [hands-on evaluation guide](docs/EVALUATION_GUIDE.md). Start with [requirements](docs/PRD.md), [architecture](docs/ARCHITECTURE.md) and [threat model](docs/THREAT_MODEL.md). The [documentation index](docs/README.md) lists everything else.
