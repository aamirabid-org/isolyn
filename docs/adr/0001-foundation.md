# ADR 0001: Single-node execution engine

Status: proposed for owner review.

Use Rust and established isolation backends rather than writing a sandbox from scratch. Begin with Wasmtime, then gVisor on Linux. Keep one crate until module boundaries justify splitting. Use explicit capability checks rather than an ordered security score. No external broker or database for the initial release.

This limits operational complexity and lets us measure the abstraction overhead early. It also means no durable scheduling, transparent artifact portability or production multi-tenant guarantees. Revisit these decisions when real workloads require them.
