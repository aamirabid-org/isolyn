# Competitive engineering

Existing products establish a category, not a reason to stop. Our target is short-lived registered functions with an embedded library and a consistent fail-closed execution contract. This positioning is a hypothesis.

| Reference | What to compare |
|---|---|
| [Microsoft MXC](https://github.com/microsoft/mxc) | Unified containment and policy model; direct overlap |
| [OpenSandbox](https://github.com/opensandbox-group/OpenSandbox) | Multi-backend sandbox API and operational setup |
| [E2B](https://github.com/e2b-dev) | Agent execution workflow and self-hosting |
| [Daytona](https://www.daytona.io/docs/sandboxes) | Sandbox lifecycle and developer experience |
| [exec-sandbox](https://github.com/dualeai/exec-sandbox) | Short-lived execution, warm VM pools and local deployment |
| [Wasmtime](https://github.com/bytecodealliance/wasmtime) / [gVisor](https://gvisor.dev/) | Direct execution baseline; integration overhead |

MXC already offers multiple containment backends and policy controls. Multi-backend support alone is not differentiation. Compare embedded integration effort, per-execution overhead and explicit capability rejection. Do not assume a competitor lacks a feature without checking its current version.

No comparative benchmarks have been run. No user interviews have been conducted. Record versions, licenses and actual results as implementation progresses. The owner selected Isolyn. An existing GitHub project and unavailable .com and .io domains were reported by the owner. Package and trademark clearance remains pending.
