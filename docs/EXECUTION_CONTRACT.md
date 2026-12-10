# Execution contract (draft)

A request identifies an operator-registered artifact and bounded input bytes. The first transport uses JSON with base64 for arbitrary bytes. WASI commands consume stdin and emit stdout/stderr; OCI commands use the same convention. JSON business results are an application convention, not a universal guest ABI.

```json
{"artifact":"transform-v1","backend":"auto","input_base64":"e30=","limits":{"timeout_ms":3000,"memory_bytes":67108864,"output_bytes":65536},"network":"deny","filesystem":"none"}
```

Memory semantics must be reported by backend; reject requests that require a host RSS guarantee when only guest memory can be bounded. Operator maxima apply even when a caller omits limits. No arbitrary host paths, shell command strings or caller-selected image URLs.

Lifecycle: accepted -> running -> terminating (when needed) -> terminal. Terminal outcomes: succeeded, guest_failed, rejected, timed_out, cancelled, resource_exhausted, infrastructure_error. Cleanup failure is an explicit infrastructure error with the original outcome retained for diagnosis. Cancellation and completion races resolve to one terminal result. A deadline includes queue time; document any separate compilation budget.

Return execution ID, selected backend, status, exit code when available, bounded stdout/stderr, truncation flags, queue and execution durations, and available resource metrics with units. Missing metrics are absent, not zero. No automatic retries of guest execution.

Backend interface: capabilities, execute, cancel/terminate and cleanup confirmation. Define concrete Rust types during M1 rather than freeze speculative traits now.
