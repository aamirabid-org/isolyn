# gVisor native slice

<!-- description: How Isolyn runs static Linux AMD64 executables in a fresh gVisor sandbox: operator requirements, cgroup v2 setup, the launcher, and native verification records. -->

The native worker runs one registered, statically linked Linux AMD64 ELF executable per job through Isolyn's runtime backend interface. Registration accepts digest-verified bytes and retains a private copy. The entrypoint is fixed at `/workload`. Isolyn generates a sandbox bundle and a workload bundle for every execution. Requests provide an artifact name, input, limits and capability requirements. They have no access to launcher arguments, directory paths, mounts, hooks or OCI annotations.

## Operator boundary

`GvisorExecutor::open` checks for Linux AMD64 and a root worker, verifies the official `runsc` binary and companion hashes, and checks the operator-owned scratch directory and cgroup v2 delegation. Keep this worker on a dedicated disposable Linux host or VM. The embedding application needs a separately controlled boundary if it runs without host privileges. No daemon socket or setuid program is installed by Isolyn.

Use gVisor release `20261207.3`. The downloaded official AMD64 archive passed its published SHA-512 verification. The implementation pins hashes for the launcher and all seven companion binaries used by the release. The verified archive was inspected locally without executing it. [Pinned gVisor release](https://github.com/gvisor/gvisor/releases/tag/release-20261207.3) · [Official installation and verification](https://gvisor.dev/docs/user_guide/install/#point-release)

```text
archive  https://storage.googleapis.com/gvisor/releases/release/20261207.3/x86_64/gvisor.tar.bz2
sha512   6cad8708a0adcbf4e197749c8e32247f0ece8f9c9871182a96a09f32688aded71b5511fae22e7091d99153d478de6037518b4fffac47f4bd28fa35388914f6b9
```

M2 through M4 were verified on `20261207.1`. M5 moved to `20261207.3` on December 11, 2026, after reviewing both patch releases. Release `.2` audits and tightens all seccomp filters, drops all capabilities from systrap stub processes, sets `madvdontneed=0` with a tighter `madvise` filter, and seals read-only Sentry binary mappings. Release `.3` tightens the systrap `arch_prctl` filter, makes stubs non-dumpable, and fixes memory-file teardown and netgofer end-of-stream handling. Isolyn uses systrap, so the stub hardening applies directly. No change affects the launcher's command-line flags or bundle format. `runsc`, `gvisor_sentry`, `checkpointgofer`, `runsc-netgofer` and `runsc-metric-server` changed; the other three companion binaries are byte-identical to `.1`. The native suite on the new release is recorded in [M5 verification](#m5-verification). [`.2` notes](https://github.com/gvisor/gvisor/releases/tag/release-20261207.2) · [`.3` notes](https://github.com/gvisor/gvisor/releases/tag/release-20261207.3)

The runtime files and their directory trees must be root-owned and protected from modification by other users. The scratch directory must have private permissions. Configure a dedicated cgroup v2 parent below `/sys/fs/cgroup` with `cpu`, `memory` and `pids` enabled for children. This requires prior operator approval. The worker uses the host namespace and mount permissions required by official rootful `runsc` and selects `systrap` explicitly.

## Enforcement and cleanup

The job root is read-only, with no host mounts or inherited guest environment, empty capabilities, and a non-root workload UID. The launcher disables host Unix sockets and FIFOs, uses `--network=none`, and requests a fresh empty network namespace for every gofer. That allows sandbox-local loopback and denies external networking. Requests for a total network denial reject this profile. [gVisor network modes](https://gvisor.dev/docs/user_guide/networking/#disabling-external-networking)

Before `start`, the launcher requires the expected `created` state, reads back memory, swap, CPU and PID controls, confirms the Sentry is in the workload subtree, and checks access to `cgroup.kill`. Memory is cgroup-accounted, with per-job limits from 64 to 256 MiB, zero swap, one CPU of bandwidth, and at most 128 host tasks under the measured cgroup. The supervisor and CLI control commands have separate host costs. The hosted run observed the Sentry, gofer and systrap processes in the workload cgroup. The runsc fd-parking helper runs in the supervisor cgroup.

Input is at most 1 MiB. The launcher services pipes without blocking and retains up to 64 KiB across both guest output streams. The Sentry is created with `--no-root-container`, and each sandbox receives exactly one workload subcontainer. The launcher rechecks the cgroup profile and Sentry membership before workload start. The Sentry stays alive after a fast workload exit, so `runsc wait` can return the workload status even when the wait command starts later. The two OCI bundles contain only Isolyn-generated settings, including the runsc subcontainer annotations. [Pinned create flags](https://github.com/google/gvisor/blob/release-20261207.1/runsc/cmd/create.go) · [Pinned wait implementation](https://github.com/google/gvisor/blob/release-20261207.1/runsc/boot/loader.go#L2253-L2319)

On exit, timeout, cancellation or setup failure, the launcher stops the workload cgroup using `cgroup.kill` if populated, requests deletion of the workload and sandbox, removes the workload cgroup if it is still present and empty (runsc creates it early in `runsc create`, so a cancellation that stops `create` before the sandbox is recorded leaves an empty cgroup that `runsc delete` does not know about; [analysis](../records/m5/M5_NATIVE_DISCONNECT.md)), confirms that the cgroup and runtime state are gone, and checks the worker mount table for mounts in the bundle. It removes scratch files only after those checks pass. A failure retains the bundle when possible and quarantines the executor. A separate cleanup budget applies. The transient service limits the whole verifier, including trusted CLI and ancillary processes outside the workload cgroup. A host stall or unreapable runtime operation can prevent timely confirmation. [Linux cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)

## Native verification

The development host is macOS ARM64. Native verification runs on a dedicated disposable Linux AMD64 worker.

### Hosted AMD64 feasibility

A dedicated standard GitHub-hosted `ubuntu-24.04` AMD64 job verified this profile on Linux 7.0.0-1020-azure. This label gets a fresh VM with passwordless sudo. Systrap uses Linux seccomp rather than nested hardware virtualization, and Ubuntu 24.04 documents the `DelegateSubgroup` setting needed for a process-free cgroup parent. [GitHub-hosted runner privileges and billing](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) · [gVisor platforms](https://gvisor.dev/docs/architecture_guide/intro/) · [Ubuntu 24.04 cgroup delegation](https://manpages.ubuntu.com/manpages/noble/man5/systemd.resource-control.5.html)

The [manual workflow](../../.github/workflows/gvisor-native.yml) runs only from `main`. It builds as the runner user, checks the official archive checksum, stages root-owned files under `/run`, and invokes the test binaries in a bounded transient root service. The service clears the job environment, uses private network and mount namespaces, and delegates only its own cgroup subtree. It verifies CPU, memory and PID controllers and access to `cgroup.kill` before admitting tests. The existing launcher then verifies CPU, memory, swap and PID limits on each guest cgroup before `start`. The workflow does not configure Docker, change the global kernel settings or install a persistent service.

The hosted runner uses a short-lived repository token for checkout and its own credential to publish logs and artifacts. Checkout credentials are not persisted and neither credential is passed to the privileged verifier. The private worker network and fixed OCI profile limit what the test workloads can reach. The job is intended for repository-controlled fixtures and trusted source from `main`.

The first hosted pilot passed kernel and privilege preflight, release integrity verification and cgroup delegation. All five tests reported unconfirmed cleanup and the job stopped before benchmarking. The runner result does not establish successful native execution. [Run 48630499888](https://github.com/aamirabid-org/isolyn/actions/runs/48630499888) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48630499888/artifacts/16448531306) · [Runner metadata](../benchmarks/m2-native-linux-amd64-48630499888-environment.txt) · [Failure log](../benchmarks/m2-native-linux-amd64-48630499888-verification.log)

The diagnostic retry reproduced the five failures. Cancellation and the cgroup OOM event were observed, but bundle removal returned Linux `EBUSY` in every case. For three short-lived workloads, the detached Sentry also exited before `runsc wait` could collect the exit status. The pinned runtime can recover the host wait status only when the Sentry is its child. [Run 48633396762](https://github.com/aamirabid-org/isolyn/actions/runs/48633396762) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48633396762/artifacts/16450267950) · [Runner metadata](../benchmarks/m2-native-linux-amd64-48633396762-environment.txt) · [Failure log](../benchmarks/m2-native-linux-amd64-48633396762-verification.log) · [Pinned wait implementation](https://github.com/google/gvisor/blob/release-20261207.1/runsc/sandbox/sandbox.go#L1926-L1981)

The mount diagnostic run found an `nsfs` bind mount at `<bundle>/state/null-netns` in every failing case. It remained in the worker mount namespace after the workload cgroup was emptied and then deleted. The pinned release defaults its shared root to the per-job runtime root and pins an empty network namespace there for reuse by future gofers. The launcher selects `--gofer-network-namespace=new` so the gofer still gets an empty network namespace, without a shared bind mount to remove. The diagnostic run also observed the trusted fd-parking helper in the supervisor cgroup during active cancellation. It was gone after cgroup termination. [Run 48640670712](https://github.com/aamirabid-org/isolyn/actions/runs/48640670712) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48640670712/artifacts/16453682654) · [Runner metadata](../benchmarks/m2-native-linux-amd64-48640670712-environment.txt) · [Mount and process log](../benchmarks/m2-native-linux-amd64-48640670712-verification.log) · [Pinned namespace implementation](https://github.com/google/gvisor/blob/release-20261207.1/runsc/container/null_netns.go)

The first process-free sandbox run cleared the scratch mount failure but stopped before workload execution. Isolyn had expected EOF on the create command's diagnostic pipes. The pinned runtime keeps donated stdio descriptors in the process-free Sentry until teardown. Isolyn now uses the direct child's exit status for sandbox creation, while still requiring complete output from commands that return structured data. One startup failure also exceeded the cgroup kill confirmation budget and quarantined the executor. [Run 48643136178](https://github.com/aamirabid-org/isolyn/actions/runs/48643136178) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48643136178/artifacts/16454009947) · [Runner metadata](../benchmarks/m2-native-linux-amd64-48643136178-environment.txt) · [Failure log](../benchmarks/m2-native-linux-amd64-48643136178-verification.log) · [Pinned stdio donation](https://github.com/google/gvisor/blob/release-20261207.1/runsc/sandbox/sandbox.go#L1562-L1630)

If the runner cannot delegate the controllers, provide writable `cgroup.kill`, create the namespaces, or boot pinned `runsc` under `systrap`, keep the corresponding gate closed. A fallback is a fresh x86_64 Ubuntu 24.04 VM with two vCPUs, 8 GiB RAM, 20 GiB disk, a unified cgroup v2 hierarchy with `cgroup.kill`, and operator-approved root access. Keep production routes and credentials off that VM.

### Passing hosted verification

Run 48644320868 tested implementation `24710d4` with pinned runsc `20261207.1`. All five native tests passed in 11.82 seconds. The short-lived regression exercised 18 exits across six explicit exit codes with exact stdout and stderr, then verified guest signal classification. The other fixture paths checked host filesystem and host loopback denial, an active deadline, cancellation, output truncation and executor reuse, a cgroup OOM kill, and WASI/native echo conformance. [Run](https://github.com/aamirabid-org/isolyn/actions/runs/48644320868) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48644320868/artifacts/16454792243) · [Verification log](../benchmarks/m2-native-linux-amd64-48644320868-verification.log) · [Runner metadata](../benchmarks/m2-native-linux-amd64-environment.txt)

The lifecycle log records 28 native executions from the test suite. Every job cgroup was empty after termination and missing after runtime deletion. No scratch namespace pin appeared in the worker mount table, and no fd-parking helper was observed after runtime deletion. The memory test recorded `oom_kill 1` and subsequently reused the executor. The matched benchmark ran separately with diagnostics disabled. The cgroup checks read back the CPU, PID, memory and swap settings. The OOM fixture actively exercised the memory cap. CPU saturation, PID exhaustion and native concurrency were outside this verification run. This evidence covers the pinned release and reported hosted AMD64 kernel. [Matched benchmark](../performance/benchmarks.md#matched-native-runsc-baseline)

The final acceptance run on test revision `61f05c1` passed the five native tests again in 10.99 seconds. The worker connected to listeners at 127.0.0.1 and 192.0.2.2. The guest's TCP connection failed for both destinations. The second address was assigned only inside the worker's private network namespace. The log records 29 executions. Every workload cgroup was empty after termination and absent after runtime deletion, and no `null-netns` mount appeared under scratch. The OOM event and benchmark were reproduced. [Final run](https://github.com/aamirabid-org/isolyn/actions/runs/48650505408) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48650505408/artifacts/16457432392) · [Verification log](../benchmarks/m2-native-linux-amd64-48650505408-verification.log) · [Runner metadata](../benchmarks/m2-native-linux-amd64-48650505408-environment.txt)

### M3 managed conformance

Hosted AMD64 ran six native tests on implementation `0af1f84`. The managed test selected the operator's preferred native variant, returned its guest exit code 42, rejected an explicit native request for total network denial, and selected the compatible Wasmtime variant for that same requirement under automatic selection. All existing native tests and the matched direct runsc benchmark passed. [Native CI](https://github.com/aamirabid-org/isolyn/actions/runs/48663732481) · [CI artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48663732481/artifacts/16462878454) · [Verification log](../benchmarks/m3-native-linux-amd64-verification.log)

### M3 acceptance verification

Run 48670765603 tested revision `f902694` with pinned runsc `20261207.1`. All ten native tests passed in 14.55 seconds, followed by the matched benchmark. Run 48666677742 on `e32afe3` had already passed the same tests, using the earlier CPU check that stopped at the first throttle event. [Acceptance run](https://github.com/aamirabid-org/isolyn/actions/runs/48670765603) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48670765603/artifacts/16466823038) · [Verification log](../benchmarks/m3-native-linux-amd64-48670765603-verification.log) · [Runner metadata](../benchmarks/m3-native-linux-amd64-48670765603-environment.txt) · [Earlier run](https://github.com/aamirabid-org/isolyn/actions/runs/48666677742) · [Earlier log](../benchmarks/m3-native-linux-amd64-48666677742-verification.log)

| Check | Observed on `f902694` |
|---|---|
| CPU bandwidth | The workload cgroup read `cpu.max` as `100000 100000`. The spinning guest and two host spinners in the same cgroup demanded about three CPUs. Over a 1.000 s window the cgroup used 1.004 s of CPU. All 10 periods were throttled, for 0.992 s in total. |
| PID cap | The active guest's cgroup held 22 host tasks. The probe joined it and forked 105 children to reach `pids.max` 128. The next fork failed with `EAGAIN` and `pids.events max` rose from 0 to 1. After the probe exited, the count returned to 22. |
| Concurrent workloads | Two workers ran guests in separate cgroups, and both made CPU progress. After the first was cancelled, its cgroup was gone and its streams held only its own tag. The peer cgroup stayed populated and used another 117 ms of CPU before its own cancellation. Both workers then completed a fresh echo with exact output. |
| Unconfirmed cleanup | A bind mount pinned in private scratch made cleanup fail after cancellation. The managed engine returned `CleanupFailed` with the original `Cancelled` outcome. The selector still listed the native variant, but `execute` returned `CapacityQuarantined`, both before and after the operator removed the mount. |
| Lifecycle | The log records 37 lifecycle snapshots. Every workload cgroup was absent after runtime deletion, and no `null-netns` mount appeared. |

The PID cap counts host tasks in the workload cgroup. These include the Sentry, gofer and systrap stub processes of the sandbox, which accounted for 15 to 22 tasks in this run. It is a host resource bound. It is not a guest-visible process limit, which this profile does not declare. The CPU quota likewise covers all tasks in the workload cgroup. The trusted supervisor and fd-parking helper run outside it.

### Test coverage

The opt-in suite can also run on an approved disposable AMD64 Linux worker with the verified release and prepared private directories. Run the suite in a dedicated private mount namespace and a private network namespace with loopback up and no external interfaces. The disposable supervisor needs at least two CPUs of bandwidth and sufficient room for the controlled host task probe. The hosted service uses a two-CPU quota and a 512-task outer limit. The hosted script verifies this boundary before assigning the non-loopback test address temporarily to loopback. Both listeners have positive worker-side reachability checks. The fixture requires guest connections to both endpoints to fail. The probe uses no public network.

```sh
cc -nostdlib -static -no-pie tests/fixtures/native-echo.S -o /path/to/native-echo
cc -O2 -Wall -Wextra -Werror tests/fixtures/cgroup-pressure.c -o /path/to/cgroup-pressure
(
  set -e
  test "$(readlink /proc/self/ns/net)" != "$(readlink /proc/1/ns/net)"
  test "$(readlink /proc/self/ns/mnt)" != "$(readlink /proc/1/ns/mnt)"
  test "$(ip -o link show | awk -F': ' '{print $2}')" = lo
  ip addr add 192.0.2.2/32 dev lo scope host
  trap 'ip addr del 192.0.2.2/32 dev lo' EXIT
  ISOLYN_DISPOSABLE_LINUX=1 \
  ISOLYN_RUNSC_DIR=/path/to/verified-release \
  ISOLYN_GVISOR_SCRATCH=/path/to/private-worker-directory \
  ISOLYN_GVISOR_CGROUP=/sys/fs/cgroup/dedicated-parent \
  ISOLYN_NATIVE_FIXTURE=/path/to/native-echo \
  ISOLYN_CGROUP_PRESSURE=/path/to/cgroup-pressure \
  cargo test --release --locked --test gvisor -- --ignored --test-threads=1
)
```

The suite checks repeated short-lived guest exits with exact status and both output streams, signal termination, binary echo, retained output bounds, host file and loopback denial, a cgroup OOM event, an active deadline, cancellation, completed cleanup and reuse, and matching WASI/native echo result semantics. The hosted verification log records the outcomes and host-side cleanup snapshots for this suite.

The cgroup pressure helper is a trusted test binary. It joins the already-created workload cgroup from the supervisor, then creates two CPU workers or attempts bounded host forks. The verifier collects the workload's own CPU bandwidth counters, PID limit, task count and limit events while the tagged single-process guest is active. The PID probe attempts new host tasks after joining, since migration itself can exceed `pids.max`. The helper binary is kept outside the guest root. [Linux cgroup v2 accounting](https://docs.kernel.org/admin-guide/cgroup-v2.html)

The overlap test observes CPU progress in two separate workload cgroups, cancels the first job, and follows the surviving peer before cancelling it separately. The cleanup fault test bind-mounts a controlled file inside private host scratch. It confirms the managed engine retains capacity after the cleanup error and removes the test mount with ordinary unmount in the verifier's private mount namespace.

The manual workflow also records a [matched direct `runsc` benchmark](../performance/benchmarks.md#matched-native-runsc-baseline). It publishes runner metadata, the test log and any completed benchmark data as a workflow artifact.

### M4 interface verification

Run 48683779409 tested revision `6913fdf` with pinned runsc `20261207.1` on a hosted AMD64 runner. All ten native tests passed again. `native_http_matches_cli_and_cancels_on_disconnect` started the `isolyn` binary with a native-first policy and checked the following:

- The native echo run succeeded through HTTP with the expected digest and output.
- The Wasmtime variant produced identical output.
- A request that required a gVisor sandbox but asked for Wasmtime was rejected with its decision.
- A client disconnect cancelled a running native guest. Capacity returned 33.3 ms later, after the workload cgroup had been removed and no scratch remained.
- Shutdown was clean.
- `isolyn run` produced the same result as HTTP, apart from timing fields.

The earlier run 48681678003 on `1696e45` released capacity in 24.5 ms. [Acceptance run](https://github.com/aamirabid-org/isolyn/actions/runs/48683779409) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48683779409/artifacts/16474221149) · [Verification log](../benchmarks/m4-native-linux-amd64-48683779409-verification.log) · [Runner metadata](../benchmarks/m4-native-linux-amd64-48683779409-environment.txt) · [Earlier run](https://github.com/aamirabid-org/isolyn/actions/runs/48681678003)


### M5 verification

Run 48689796628 tested revision `a78ac14` with runsc `20261207.3` on a hosted AMD64 runner. The workflow verified the archive's SHA-512 before extraction, and the launcher accepted the new binary hashes. All ten native engine tests passed. `native_http_matches_cli_and_cancels_on_disconnect` passed, and capacity returned 22.7 ms after the client disconnected. The matched benchmark ran 12 fresh sandboxes per path. The Isolyn median was 90.4 ms and the direct runsc median was 91.5 ms.

These medians are lower than M4's (about 118 ms), but this run used an AMD EPYC 9V45 runner where M4 used an EPYC 7763. The difference is not attributed to the gVisor upgrade. [Run](https://github.com/aamirabid-org/isolyn/actions/runs/48689796628) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48689796628/artifacts/16476107271) · [Verification log](../benchmarks/m5-native-linux-amd64-48689796628-verification.log) · [Runner metadata](../benchmarks/m5-native-linux-amd64-48689796628-environment.txt) · [Matched samples](../benchmarks/m5-native-linux-amd64-48689796628-matched.csv)

### M5 cleanup fault verification

Run [48782848465](https://github.com/aamirabid-org/isolyn/actions/runs/48782848465) on `6764833` injected a fault into each cleanup step that the launcher confirms. All 17 native tests and all four native service tests passed. Isolyn does not unmount anything itself; it verifies that runsc left no mount in the scratch bundle. A remaining mount is therefore how an unmount failure appears to Isolyn.

| Fault | How it is injected | Result |
|---|---|---|
| Workload cgroup cannot be removed | A child cgroup created inside the running workload cgroup | `CleanupFailed` with the original `Cancelled` outcome. The runtime cannot finish deleting the sandbox: this run hit the 5 s cleanup deadline, and an earlier run reported a failed `runsc delete`. The worker was retired, and capacity stayed retained after the operator removed the leftovers. |
| Scratch mount remains | A bind mount inside the bundle | `CleanupFailed` ("native scratch still contains a mount"), original `Cancelled`, cgroup already removed |
| Scratch directory cannot be removed | A file with the immutable attribute inside the bundle, through the HTTP service with two workers | The client received `cleanup_failed` with `original_outcome` `timed_out`. Health reported `degraded`, one quarantined slot, one in flight and one healthy, idle gVisor worker. Three later requests all succeeded on the other worker. With that worker busy, a further request was refused with `queue_full`, because the retained slot fills the limit of two. After the operator removed the leftovers, the slot stayed charged. Shutdown reported `quarantined=1` and exited non-zero. |

A unit test shows that a quarantined worker refuses every later execution before it touches scratch, cgroups or runsc, even when called outside the engine. [Excerpt](../benchmarks/m5-native-linux-amd64-48782848465-cleanup-faults.log)
