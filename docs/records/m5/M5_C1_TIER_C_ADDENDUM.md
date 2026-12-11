# M5 C1 addendum: Tier C (microVM) systems

Status: **deferred, nothing run.** On 2026-12-11 the owner decided that Tier C does not run in M5: microVM execution and performance comparisons move to the advanced-runtime milestone (preferably M10) on representative hardware. This addendum and the KVM probe evidence are kept for that work. The original proposal follows unchanged. The C1 approval of
2026-12-11 covers Tier B and the KVM probe only (§7.7 of
[M5_C1_COMPETITORS.md](M5_C1_COMPETITORS.md)). No Tier C software has been
downloaded, installed or executed.

## 1. What the probe established

| Run | Host | `/dev/kvm` | Result |
|---|---|---|---|
| [48700978340](https://github.com/aamirabid-org/isolyn/actions/runs/48700978340) | Azure, Xeon Platinum 8573C, a Hyper-V guest | present, `root:kvm 0660` | open denied to the runner user (no change made) |
| [48702063455](https://github.com/aamirabid-org/isolyn/actions/runs/48702063455) | AWS, Xeon 6975P-C, itself a KVM guest | present, nested `Y` | after a udev rule on the disposable runner: `KVM_GET_API_VERSION` 12, a VM and a vCPU created |

Evidence: [first probe](../../benchmarks/m5-kvm-probe-linux-amd64-48700978340.txt),
[second probe](../../benchmarks/m5-kvm-probe-linux-amd64-48702063455.txt).

So a microVM can start on a hosted runner, but only as **nested
virtualization**: the runner is already a VM. Two consequences:

- Latency and memory figures would include nested-virtualization overhead
  that a bare-metal or `.metal` host does not have. They would understate
  microVM performance and must not be presented as representative.
- Hosted runners come from more than one cloud pool. Whether every pool
  exposes nested KVM was not tested; a session can land on a runner without
  it. The job must detect that and stop, recording a blocker.

## 2. Candidate configurations

Versions as pinned in the C1 plan. Setup details below come from each
project's documentation and are **not yet verified on a runner**; any step
that fails becomes a recorded blocker, not a workaround.

| System | Boundary | Proposed configuration | Known risks |
|---|---|---|---|
| microsandbox v0.8.4 (beta), `1acfc55` | libkrun microVM | Its server on `127.0.0.1` with an API key; the same four static executables in a local OCI image; 1 vCPU, 64 MiB guest memory where the minimum allows, network disabled; fresh VM per execution and a reused VM, reported separately | Beta; guest memory minimum may exceed 64 MiB; image handling may require a registry |
| E2B runtime 2026.30, `f32ee8a` | Firecracker | Only if a single-host mode exists without cloud services; otherwise recorded as not runnable on a hosted runner | Designed for a multi-service deployment; likely blocked |
| exec-sandbox v1.2.0, `413310a` | QEMU microVM | As documented for a single host; the same executables and limits | QEMU startup under nested KVM may dominate every measurement |

Every Tier C run would follow §7 of the C1 plan unchanged: enforcement
verified with the probe, phases timed separately, three sessions, raw data
kept, and results reported per isolation class only.

## 3. Expected value

- **What it would add.** Tier C is the only comparison against a
  hardware-virtualization boundary, the main alternative to gVisor for
  running untrusted native code. Enforcement checks (memory, network,
  identity, deadlines, cleanup) and operational facts (setup, privileges,
  idle cost) remain valid under nested virtualization.
- **What it would not add.** Defensible latency numbers. Under nested KVM
  any latency result is a lower bound on microVM performance and would need
  repeating on a bare-metal host before it could inform a product decision.
- Isolyn has no microVM backend; the comparison informs positioning, not a
  current implementation choice.

## 4. Actions estimate

| Item | Sessions | Minutes per session | Minutes |
|---|---|---|---|
| microsandbox | 3 | 20 | 60 |
| exec-sandbox | 3 | 20 | 60 |
| E2B runtime feasibility check (stop at the first blocker) | 1 | 10 | 10 |
| Allowance for one failed setup per system | | | 30 |
| **Total** | | | **≈160 x64** |

Standard hosted runners only, within the included allowance; the Actions
budget stays at $0 with usage blocked rather than billed. Current M5 usage
is in the [Actions ledger](../../project/actions-ledger.md).

## 5. Recommendation

Defer Tier C performance measurement to a bare-metal host outside GitHub's
hosted runners, where microVM figures would be representative. If a
comparison is wanted within M5, limit it to one session of microsandbox
covering enforcement and operational facts only, with latency reported as
nested-virtualization figures. Either option needs explicit approval before
anything is installed.
