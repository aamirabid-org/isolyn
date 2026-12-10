# Isolyn

Run short-lived WebAssembly modules and static Linux AMD64 executables through a Rust library. Operators register artifacts by digest and run them through the Wasmtime or gVisor executor with explicit limits and capability requirements.

The first release targets developers embedding custom functions in SaaS products and workflow systems. AI code execution is a secondary use case.

## Status

M2 is complete. The library supports WASI Preview 1 through Wasmtime and static Linux AMD64 ELF through pinned gVisor systrap. The [execution contract](docs/EXECUTION_CONTRACT.md) describes both profiles. The [roadmap](docs/ROADMAP.md) tracks verified milestones and adaptive selection. Package and trademark clearance is pending.

With stable Rust installed, run the benign echo fixture and rejection tests with `cargo test --locked`. Run the gated adversarial and native tests only in the documented disposable Linux environments.

Start with [requirements](docs/PRD.md), [architecture](docs/ARCHITECTURE.md) and [threat model](docs/THREAT_MODEL.md).
