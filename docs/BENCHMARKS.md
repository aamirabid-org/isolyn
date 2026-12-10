# Benchmark plan

Compare direct Wasmtime with the library and HTTP path using the same module, limits and compilation/cache settings. Compare direct runsc and a relevant sandbox service using the same OCI image and isolation configuration. Do not present WASM versus VM latency as an equivalent-security comparison.

Workloads: no-op, small JSON transformation, bounded CPU task, bounded output task, timeout and concurrent requests. Record hardware, OS, architecture, runtime versions, configuration, warm/cold state, sample count and raw results. Separate queue, compilation, provisioning and execution time. Report p50/p95/p99, throughput, failures, host RSS and CPU where measurable. Include supervisor and guest processes in resource accounting.

Initial targets (not results): warm library overhead under 5 ms median for a small workload; no mandatory external services; no unsupported policy accepted in the test matrix. Investigate a 30% resource reduction for compatible short-lived workloads only against a documented comparable baseline. Report tradeoffs and missed targets. Keep benchmark commands and raw data in the repository once implemented.
