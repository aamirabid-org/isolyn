# Competitive engineering

Existing products establish a category, not a reason to stop. Our target is short-lived registered functions with an embedded library and a consistent fail-closed execution contract. This positioning is a hypothesis.

Multi-backend support alone is not differentiation, since MXC and OpenSandbox both offer it. The comparison focuses on embedded integration effort, per-execution overhead within an isolation class, and explicit capability rejection. Do not assume a competitor lacks a feature without checking its current version.

## Current state of reference projects

Checked against each project's GitHub repository on December 11, 2026, using the latest release, license and archive status. Recheck before any comparison run.

| Project | Latest release | License | Model | Notes |
|---|---|---|---|---|
| [Microsoft MXC](https://github.com/microsoft/mxc) | v1.2.0 | MIT | Policy-driven containment over pluggable backends, with SDKs | Closest overlap with Isolyn's policy and multi-backend model |
| [OpenSandbox](https://github.com/opensandbox-group/OpenSandbox) | release-1.3.0 | Apache-2.0 | Self-hosted sandbox platform for agents (Docker or Kubernetes) | Defaults to runc. gVisor and Kata are reported as options. |
| [E2B runtime](https://github.com/e2b-dev/runtime) | 2026.30 | Apache-2.0 | Firecracker microVM platform. Single-host "Embed" packaging. | Needs KVM. The SDK repository [e2b-dev/E2B](https://github.com/e2b-dev/E2B) is separate. |
| [Daytona](https://github.com/daytonaio/daytona) | v0.190.0 | Not detected by GitHub | Agent sandbox platform | Repository archived. Development moved private in June 2026. |
| [exec-sandbox](https://github.com/dualeai/exec-sandbox) | v1.2.0 | Apache-2.0 | QEMU microVMs from a Python library | Small project. Needs a hypervisor. |
| [microsandbox](https://github.com/superradcompany/microsandbox) | v0.8.4 | Apache-2.0 | libkrun microVM runtime and library | Beta. Needs KVM on Linux. |
| [Extism](https://github.com/extism/extism) | v1.42.0 | BSD-3-Clause | Embedded Wasm plugin framework | Its own plugin ABI. The closest embedded Wasm alternative. |
| [Spin](https://github.com/spinframework/spin) | v4.3.1 | Apache-2.0 | Serverless Wasm application framework (CNCF) | A different programming model |
| [nsjail](https://github.com/google/nsjail) | 3.6 | Apache-2.0 | Namespace, seccomp and cgroup process jail | No user-space kernel boundary |
| [Wasmtime](https://github.com/bytecodealliance/wasmtime) / [gVisor](https://github.com/google/gvisor) | v48.0.11 / release-20261207.3 | Apache-2.0 | Isolyn's runtimes | Isolyn pins Wasmtime 48.0.11 and runsc 20261207.1 |

Hosted services, such as E2B Cloud, Modal and Daytona's managed service, are not compared. They need accounts and payment and cannot be reproduced from this repository.

## Status

The tiered comparison set, method and acceptance criteria are in the [M5 plan](../records/m5/M5_PLAN.md#1-comparisons). No competitor benchmark has been run, and no performance or security superiority is claimed. No user interviews have been conducted.

The owner selected the name Isolyn. The owner reported an existing GitHub project with the same name, and that the .com and .io domains are unavailable. Package and trademark clearance remains pending.
