# M3 policy and admission plan

## 1. Resolve artifacts and enforce policy

Add a library entry point that resolves a registered workload to its operator-approved variants. An explicit backend request considers only that backend. Automatic selection considers the available, registered variants of that workload and uses operator-defined priority after policy and capability checks. Keep Wasmtime and gVisor bound to their own prepared artifacts.

Combine caller requirements with operator requirements before choosing a backend. Reject conflicts, unknown artifacts, unavailable backends and unsupported limits before execution. Check the exact isolation boundary, resource accounting and access declarations. Apply the same checks to explicit selection. Use the existing backend validators for final admission so the selector and the executors enforce the same limits. Once execution is assigned, report backend failure through the existing result contract without retrying another backend.

## 2. Bound admission and cancellation

Add a bounded queue and explicit global and per-backend in-flight limits. Compute one deadline at submission, include queue time, and pass only the remaining deadline budget to the backend. Reject expired or cancelled queued work before it starts. Route in-flight cancellation through the existing cancellation token.

Retain capacity until execution and cleanup are confirmed. Remove quarantined executors from admission and expose their failure through the existing error contract. Keep admission state in memory and preserve the existing blocking executor APIs.

## 3. Verify the policy boundary

Test automatic and explicit selection against operator restrictions, exact guarantee mismatches, unavailable backends and requests with no compatible variant. Verify that runtime failure never causes a second invocation. Exercise queue saturation, expiry while queued, queued and running cancellation, concurrent state separation and cleanup failure. Run conformance on the existing Linux jobs and native workflow.

M3 exits when policy decisions fail closed, all queues and in-flight counts remain within their declared bounds, cancellation releases capacity only after confirmed cleanup, and both existing backend profiles still pass their regression suites. [Roadmap](ROADMAP.md) · [Architecture](ARCHITECTURE.md) · [Execution contract](EXECUTION_CONTRACT.md)


## Checkpoint verification

Managed cancellation passed in gated Linux AMD64 and ARM64 suites. Managed selection passed on the hosted native AMD64 worker. [Linux CI](https://github.com/aamirabid-org/isolyn/actions/runs/48664177819) · [Native CI](https://github.com/aamirabid-org/isolyn/actions/runs/48663732481)

## Outstanding verification

- Exercise native CPU bandwidth throttling through observable cgroup counters and PID cap enforcement through host-task pressure. The existing CPU and PID evidence consists of controller readbacks. The cgroup PID controller limits host tasks and does not by itself establish a guest-visible process limit.
- Verify native concurrency on a disposable AMD64 worker, including independent cgroups, separate streams, cancellation of one active peer, and cleanup and reuse for both. Measure native concurrent throughput separately if collected.
