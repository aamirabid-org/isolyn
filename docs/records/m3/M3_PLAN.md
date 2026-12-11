# M3 policy and admission plan

## 1. Resolve artifacts and enforce policy

Add a library entry point that resolves a registered workload to its operator-approved variants. An explicit backend request considers only that backend. Automatic selection considers the available, registered variants of that workload and uses operator-defined priority after policy and capability checks. Keep Wasmtime and gVisor bound to their own prepared artifacts.

Combine caller requirements with operator requirements before choosing a backend. Reject conflicts, unknown artifacts, unavailable backends and unsupported limits before execution. Check the exact isolation boundary, resource accounting and access declarations. Apply the same checks to explicit selection. Use the existing backend validators for final admission so the selector and the executors enforce the same limits. Once execution is assigned, report backend failure through the existing result contract without retrying another backend.

## 2. Bound admission and cancellation

Add a bounded queue and explicit global and per-backend in-flight limits. Compute one deadline at submission, include queue time, and pass only the remaining deadline budget to the backend. Reject expired or cancelled queued work before it starts. Route in-flight cancellation through the existing cancellation token.

Retain capacity until execution and cleanup are confirmed. Remove quarantined executors from admission and expose their failure through the existing error contract. Keep admission state in memory and preserve the existing blocking executor APIs.

## 3. Verify the policy boundary

Test automatic and explicit selection against operator restrictions, exact guarantee mismatches, unavailable backends and requests with no compatible variant. Verify that runtime failure never causes a second invocation. Exercise queue saturation, expiry while queued, queued and running cancellation, concurrent state separation and cleanup failure. Run conformance on the existing Linux jobs and native workflow.

M3 exits when policy decisions fail closed, all queues and in-flight counts remain within their declared bounds, cancellation releases capacity only after confirmed cleanup, and both existing backend profiles still pass their regression suites. [Roadmap](../../project/roadmap.md) · [Architecture](../../architecture/architecture.md) · [Execution contract](../../reference/execution-contract.md)


## Checkpoint verification

Managed cancellation passed in gated Linux AMD64 and ARM64 suites. Managed selection passed on the hosted native AMD64 worker. [Linux CI](https://github.com/aamirabid-org/isolyn/actions/runs/48664177819) · [Native CI](https://github.com/aamirabid-org/isolyn/actions/runs/48663732481)

## Acceptance

All exit criteria passed on revision `f902694`. The native run measured sustained CPU throttling at the workload quota and host fork rejection at the PID cap. It also covered two simultaneous workloads with peer cancellation, cleanup and reuse, and retained capacity after an injected cleanup failure. The Linux jobs repeated the selection, admission and cancellation suites on AMD64 and ARM64. [Native acceptance record](../../reference/gvisor.md#m3-acceptance-verification) · [Linux CI](https://github.com/aamirabid-org/isolyn/actions/runs/48670755646) · [Native CI](https://github.com/aamirabid-org/isolyn/actions/runs/48670765603)

The PID cap counts host tasks, including the sandbox's own processes, and does not establish a guest-visible process limit. Native concurrent throughput was not measured.
