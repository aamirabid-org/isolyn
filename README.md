# Isolyn

Run short-lived WebAssembly modules and Linux workloads through a common execution interface. The engine selects a compatible backend from an explicit policy, rather than requiring callers to manage each runtime themselves.

The first release targets developers embedding custom functions in SaaS products and workflow systems. AI code execution is a secondary use case.

## Status

Design stage. No runtime implementation, published packages, security guarantees or measured performance results yet. Isolyn is the chosen product name; package and trademark clearance is pending.

Start with [requirements](docs/PRD.md), [architecture](docs/ARCHITECTURE.md) and [threat model](docs/THREAT_MODEL.md). The [roadmap](docs/ROADMAP.md) defines the first implementation slice.
