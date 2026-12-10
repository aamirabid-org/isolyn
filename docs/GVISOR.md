# gVisor native slice

The native worker runs one registered, statically linked Linux AMD64 ELF executable per job through Isolyn's runtime backend interface. Registration accepts digest-verified bytes and retains a private copy. The entrypoint is fixed at `/workload`. Isolyn generates a sandbox bundle and a workload bundle for every execution. Requests provide an artifact name, input, limits and capability requirements. They have no access to launcher arguments, directory paths, mounts, hooks or OCI annotations.

## Operator boundary

`GvisorExecutor::open` checks for Linux AMD64 and a root worker, verifies the official `runsc` binary and companion hashes, and checks the operator-owned scratch directory and cgroup v2 delegation. Keep this worker on a dedicated disposable Linux host or VM. The embedding application needs a separately controlled boundary if it runs without host privileges. No daemon socket or setuid program is installed by Isolyn.

Use gVisor release `20261207.1`. The downloaded official AMD64 archive passed its published SHA-512 verification. The implementation pins hashes for the launcher and all seven companion binaries used by the release. The verified archive was inspected locally without executing it. [Pinned gVisor release](https://github.com/gvisor/gvisor/releases/tag/release-20261207.1) · [Official installation and verification](https://gvisor.dev/docs/user_guide/install/#point-release)

```text
archive  https://storage.googleapis.com/gvisor/releases/release/20261207.1/x86_64/gvisor.tar.bz2
sha512   76c12315dd379cca1b1f387ea0138e2375c7431e5889ce1c5c18d4f4e16156c30bca52404a90fab341deafd9b3e317e7d2b731919e285b5ad260a80f9fdf1f44
```

The runtime files and their directory trees must be root-owned and protected from modification by other users. The scratch directory must have private permissions. Configure a dedicated cgroup v2 parent below `/sys/fs/cgroup` with `cpu`, `memory` and `pids` enabled for children. This requires prior operator approval. The worker uses the host namespace and mount permissions required by official rootful `runsc` and selects `systrap` explicitly.

## Enforcement and cleanup

The job root is read-only, with no host mounts or inherited guest environment, empty capabilities, and a non-root workload UID. The launcher disables host Unix sockets and FIFOs, uses `--network=none`, and requests a fresh empty network namespace for every gofer. That allows sandbox-local loopback and denies external networking. Requests for a total network denial reject this profile. [gVisor network modes](https://gvisor.dev/docs/user_guide/networking/#disabling-external-networking)

Before `start`, the launcher requires the expected `created` state, reads back memory, swap, CPU and PID controls, confirms the Sentry is in the workload subtree, and checks access to `cgroup.kill`. Memory is cgroup-accounted, with per-job limits from 64 to 256 MiB, zero swap, one CPU of bandwidth, and at most 128 host tasks under the measured cgroup. The supervisor and CLI control commands have separate host costs. Backend enforcement on an actual host, including placement of the gofer, still needs Linux verification.

Input is at most 1 MiB. The launcher services pipes without blocking and retains up to 64 KiB across both guest output streams. The Sentry is created with `--no-root-container`, and each sandbox receives exactly one workload subcontainer. The launcher rechecks the cgroup profile and Sentry membership before workload start. The Sentry stays alive after a fast workload exit, so `runsc wait` can return the workload status even when the wait command starts later. The two OCI bundles contain only Isolyn-generated settings, including the runsc subcontainer annotations. [Pinned create flags](https://github.com/google/gvisor/blob/release-20261207.1/runsc/cmd/create.go) · [Pinned wait implementation](https://github.com/google/gvisor/blob/release-20261207.1/runsc/boot/loader.go#L2253-L2319)

On exit, timeout, cancellation or setup failure, the launcher stops the workload cgroup using `cgroup.kill` if populated, requests deletion of the workload and sandbox, confirms that the cgroup and runtime state are gone, and checks the worker mount table for mounts in the bundle. It removes scratch files only after those checks pass. A failure retains the bundle when possible and quarantines the executor. A separate cleanup budget applies. The transient service limits the whole verifier, including trusted CLI and ancillary processes outside the workload cgroup. A host stall or unreapable runtime operation can prevent timely confirmation. [Linux cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)

## Native verification

The development host is macOS ARM64. Native verification runs on a dedicated disposable Linux AMD64 worker.

### Hosted AMD64 feasibility

A dedicated standard GitHub-hosted `ubuntu-24.04` AMD64 job is feasible in principle. This label gets a fresh VM with passwordless sudo. Systrap uses Linux seccomp rather than nested hardware virtualization, and Ubuntu 24.04 documents the `DelegateSubgroup` setting needed for a process-free cgroup parent. These facts do not establish that the pinned runtime can boot and enforce the profile on the runner's actual kernel. [GitHub-hosted runner privileges and billing](https://docs.github.com/en/actions/reference/runners/github-hosted-runners) · [gVisor platforms](https://gvisor.dev/docs/architecture_guide/intro/) · [Ubuntu 24.04 cgroup delegation](https://manpages.ubuntu.com/manpages/noble/man5/systemd.resource-control.5.html)

The [manual workflow](../.github/workflows/gvisor-native.yml) runs only from `main`. It builds as the runner user, checks the official archive checksum, stages root-owned files under `/run`, and invokes the test binaries in a bounded transient root service. The service clears the job environment, uses a private network namespace, and delegates only its own cgroup subtree. It verifies CPU, memory and PID controllers and access to `cgroup.kill` before admitting tests. The existing launcher then verifies CPU, memory, swap and PID limits on each guest cgroup before `start`. The workflow does not configure Docker, change the global kernel settings or install a persistent service.

The hosted runner uses a short-lived repository token for checkout and its own credential to publish logs and artifacts. Checkout credentials are not persisted and neither credential is passed to the privileged verifier. The private worker network and fixed OCI profile limit what the test workloads can reach. The job is intended for repository-controlled fixtures and trusted source from `main`.

The first hosted pilot passed kernel and privilege preflight, release integrity verification and cgroup delegation. All five tests reported unconfirmed cleanup and the job stopped before benchmarking. The runner result does not establish successful native execution. [Run 48630499888](https://github.com/aamirabid-org/isolyn/actions/runs/48630499888) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48630499888/artifacts/16448531306) · [Runner metadata](benchmarks/m2-native-linux-amd64-48630499888-environment.txt) · [Failure log](benchmarks/m2-native-linux-amd64-48630499888-verification.log)

The diagnostic retry reproduced the five failures. Cancellation and the cgroup OOM event were observed, but bundle removal returned Linux `EBUSY` in every case. For three short-lived workloads, the detached Sentry also exited before `runsc wait` could collect the exit status. The pinned runtime can recover the host wait status only when the Sentry is its child. [Run 48633396762](https://github.com/aamirabid-org/isolyn/actions/runs/48633396762) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48633396762/artifacts/16450267950) · [Runner metadata](benchmarks/m2-native-linux-amd64-48633396762-environment.txt) · [Failure log](benchmarks/m2-native-linux-amd64-48633396762-verification.log) · [Pinned wait implementation](https://github.com/google/gvisor/blob/release-20261207.1/runsc/sandbox/sandbox.go#L1926-L1981)

The mount diagnostic run found an `nsfs` bind mount at `<bundle>/state/null-netns` in every failing case. It remained in the worker mount namespace after the workload cgroup was emptied and then deleted. The pinned release defaults its shared root to the per-job runtime root and pins an empty network namespace there for reuse by future gofers. The launcher selects `--gofer-network-namespace=new` so the gofer still gets an empty network namespace, without a shared bind mount to remove. The diagnostic run also observed the trusted fd-parking helper in the supervisor cgroup during active cancellation. It was gone after cgroup termination. [Run 48640670712](https://github.com/aamirabid-org/isolyn/actions/runs/48640670712) · [Artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48640670712/artifacts/16453682654) · [Runner metadata](benchmarks/m2-native-linux-amd64-48640670712-environment.txt) · [Mount and process log](benchmarks/m2-native-linux-amd64-48640670712-verification.log) · [Pinned namespace implementation](https://github.com/google/gvisor/blob/release-20261207.1/runsc/container/null_netns.go)

If the runner cannot delegate the controllers, provide writable `cgroup.kill`, create the namespaces, or boot pinned `runsc` under `systrap`, keep the corresponding gate closed. A fallback is a fresh x86_64 Ubuntu 24.04 VM with two vCPUs, 8 GiB RAM, 20 GiB disk, a unified cgroup v2 hierarchy with `cgroup.kill`, and operator-approved root access. Keep production routes and credentials off that VM.

### Test coverage

The opt-in suite can also run on an approved disposable AMD64 Linux worker with the verified release and prepared private directories. The environment variables are operator settings.

```sh
cc -nostdlib -static -no-pie tests/fixtures/native-echo.S -o /path/to/native-echo
ISOLYN_DISPOSABLE_LINUX=1 \
ISOLYN_RUNSC_DIR=/path/to/verified-release \
ISOLYN_GVISOR_SCRATCH=/path/to/private-worker-directory \
ISOLYN_GVISOR_CGROUP=/sys/fs/cgroup/dedicated-parent \
ISOLYN_NATIVE_FIXTURE=/path/to/native-echo \
cargo test --release --locked --test gvisor -- --ignored --test-threads=1
```

The suite checks repeated short-lived guest exits with exact status and both output streams, signal termination, binary echo, retained output bounds, host file and loopback denial, a cgroup OOM event, an active deadline, cancellation, completed cleanup and reuse, and matching WASI/native echo result semantics. Its controlled loopback listener is on the worker side of the sandbox boundary. It uses no public service to test denial. The failed pilot did not establish that the profile meets its kernel-level resource and isolation requirements.

The manual workflow also records a [matched direct `runsc` benchmark](BENCHMARKS.md#prepared-native-runsc-baseline). It publishes runner metadata, the test log and any completed benchmark data as a workflow artifact.
