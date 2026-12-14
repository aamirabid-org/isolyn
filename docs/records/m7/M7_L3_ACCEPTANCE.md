# M7 L3 acceptance: integration examples and developer documentation

The owner resumed development and authorised L3 on 2026-12-14, under the approved [M7 plan](M7_PLAN.md) revision 2, §6 (W3). L3 is accepted in two stages:

| Stage | What it covers | State |
|---|---|---|
| **A. Pre-merge review** | E1 and E2 in full; E3 in its portable mode, and its fail-closed start without gVisor. Development CI, published-release verification, documentation and legacy URLs. | **Submitted for owner review.** [PR #17](https://github.com/aamirabid-org/isolyn/pull/17) is open and not merged. |
| **B. Post-merge native verification** | E3 in its mixed Wasmtime and gVisor mode on a native Linux AMD64 runner, with the binary built from `main` and with the published v0.1.0 binary | **Pending.** It cannot run before the merge: `gvisor-native.yml` runs only from `main`, and that guard stays as it is (§10). |

L3 is not accepted until both stages pass. **E3 mixed-runtime verification is pending until it has passed on the native runner.**

## 1. Checkpoint at resumption

| Check | Result |
|---|---|
| `main`, local and remote | `d334730`, the recorded stopping point. No commits during the pause. |
| Frozen release | Tag `v0.1.0` → `a53fdd4` → commit `e58625d`, unchanged. The GitHub pre-release still has 6 assets, each with the digest recorded in the [M6 acceptance report](../m6/M6_ACCEPTANCE.md). crates.io `isolyn 0.1.0` still has checksum `09e6b0d3…eb1f` and is not yanked. |
| Repository state during the pause | No Actions runs, no open pull requests, no branches other than `main`. Ruleset 29304989 matches `.github/rulesets/main.json`, with `current_user_can_bypass: never`. No Dependabot alerts and no repository security advisories. The weekly `deps.yml` schedule did not fire on 2026-12-14. |
| Ledger | Six runs had been left out, not three. The three runs that landed the L1 closure record (`d334730`, PR #16) and the three that landed `2a1408b` (PR #10) were missing, and a blank line broke the table. Corrected in `8bec833`. The total at the pause is **491 runner minutes, $0**; the [L1 record](M7_L1_ACCEPTANCE.md#35-resources) says 479. The owner accepted the reconciliation on 2026-12-14. |
| Local `isolyn-brand/` | Moved by the owner; nothing to recover. The committed brand assets under `docs/assets/brand/` are unchanged. |
| Hashed navigation asset issue | Kept for L2, untouched (L1 record §3.2) |

## 2. What changed

| Commit | Content |
|---|---|
| `8bec833` | Ledger reconciliation (§1) |
| `4889d50` | **E1** [`examples/agent-tools`](../../../examples/agent-tools/README.md): tool execution for AI agents |
| `8d9ed5d`, `51bea54` | **E2** [`examples/plugin-host`](../../../examples/plugin-host/README.md): a Rust plugin host on `isolyn = "=0.1.0"`, with a lockfile derived from the repository's audited `Cargo.lock` |
| `2a042af` | **E3** [`examples/job-worker`](../../../examples/job-worker/README.md): a job-queue worker on Wasmtime and gVisor. Also adds a native `example-e3` mode to `scripts/verify-gvisor-host.sh` and an `example: e3` input to `gvisor-native.yml`. |
| `602e099` | Verification: [`scripts/readme-commands.py`](../../../scripts/readme-commands.py) runs the README commands verbatim; a step in `ci.yml`; an `examples` job in `published.yml` |
| `ee7bf0f` | Documentation: [getting started](../../guide/getting-started.md), [integration examples](../../guide/examples.md), [troubleshooting](../../guide/troubleshooting.md), [reproducing the benchmarks](../../performance/reproduce.md) |
| this commit | This record, evidence, ledger, and the status lines of the roadmap and plan |

### No engine or production code changed

`git diff d334730 HEAD -- src Cargo.toml Cargo.lock tests benches examples/embed.rs examples/workloads` is empty. `src/`, `Cargo.toml` and `Cargo.lock` are byte-identical to the release commit `e58625d`. The crate package is unchanged: its `include` list takes only `/examples/*.rs`, so the new example directories are not packaged. Nothing was added to any runtime. The changes are confined to:
- new directories under `examples/`;
- documentation;
- one new script (`scripts/readme-commands.py`);
- CI and verification files: `ci.yml`, `published.yml`, `gvisor-native.yml` and `scripts/verify-gvisor-host.sh`.

### Workflow changes and their security effect

- **`ci.yml`** gains one step in the existing "Matched echo (linux/amd64)" job. No job, permission or required check changes, so `scripts/ci-gate.py` is unchanged. The step runs as the runner user, like the existing example step.
- **`published.yml`** gains a dispatch-only `examples` job with `attestations: read`, as the existing `archives` job has, and `contents: read` for its checkout of the example files. The other published-verification jobs take nothing from the checkout and declare no `contents` scope. `contents: read` is the read-only scope every job in `ci.yml` uses; it reads only this public repository. No job in any workflow gains a write scope, and the workflow default stays `permissions: {}`. (Corrected on 2026-12-14 before the merge: this line first said the job had the same permission as `archives`.)
- **`gvisor-native.yml`**:
  - The job-level `if: github.ref == 'refs/heads/main'` guard is unchanged, and so are the workflow permissions (`contents: read`).
  - The new `example` input is refused in combination with a soak or a competitor run.
  - E3 runs inside the same transient systemd service, with the same properties as the verification suite: private network and mounts, delegated cgroup, 2-CPU quota, 2 GiB, 512 tasks, 10-minute limit.
  - The published binary is downloaded outside that service and checked twice: against `SHA256SUMS`, and `SHA256SUMS` against its digest recorded at release (`7d38e401…`). It then gets the same root-owned staging as the built binary.
  - No new secret, token or privileged path was added.

## 3. Results of the three examples

Every result in this section was produced by Isolyn in the cited runs. The only exception is the `SIMULATED` line (§5).

### E1: tool execution for AI agents

Registered WASI tools (`html_to_text`, `glob_grep`, `fetch_url`) are called by a standard-library Python runner over `isolyn serve`. Seven fixture tool calls were checked, with 0 differences, on every runner (§4).

| Call | Real result |
|---|---|
| Page with `<script>` and a comment | `succeeded`; text only |
| 540 KB page, 4 KiB output limit | `succeeded`, `stdout_truncated: true`, exactly 4,096 bytes kept: **output truncation** |
| Log search | `succeeded` |
| 13-star glob against 200 characters | `timed_out` at the tool's 500 ms deadline: 501 ms at the client on all three published runners. **Deadline enforcement.** |
| `fetch_url http://169.254.169.254/` | `guest_failed`. The tool saw `environment variables visible: 0` and `HTTP_PROXY: not set`, although the service process had both `HTTP_PROXY` and `AGENT_API_KEY`. `/etc/hosts` was not found (`os error 44`), and `connect` failed with `operation not supported on this platform`. |
| `web_search`, declared as needing `network: allowed` | HTTP 400 `conflicting_requirements` before anything ran: **policy refusal** |
| Unknown tool name | Refused by the runner; never sent to Isolyn |
| End of run | Health `ok, in_flight 0, queued 0, quarantined 0`; `isolyn serve` exited 0 after `SIGTERM` |

### E2: operator-approved plugins in a Rust application

A standalone host uses only `isolyn = "=0.1.0"`. Its lockfile pins the crate at checksum `09e6b0d3…eb1f`, and the published job checks that value. All nine steps passed (`all checks passed`):
- the tampered plugin was refused with `artifact SHA-256 digest mismatch`;
- two plugins ran in parallel;
- every call started in a fresh instance (`calls seen by this instance: 1`, twice) with 0 environment variables and no host files;
- `alloc` ended `ResourceExhausted` at 16 MiB, `spin` ended `TimedOut` at 300 ms, and `flood` was truncated at 4,096 bytes;
- a call cancelled after 100 ms ended `Cancelled`;
- with both workers busy, a third call was refused with `QueueFull` (**bounded concurrency**);
- a call requiring `Isolation(GvisorSandbox)` was refused with `NoEligibleRuntime`;
- capacity afterwards was `in_flight 0, queued 0, quarantined 0`.

### E3: backend jobs on WebAssembly and native Linux

| Mode | Result |
|---|---|
| Portable (Wasmtime) | 12 jobs checked, 0 differences, on every runner (§4). The six simultaneous report jobs met **backpressure**: 6 submissions (ARM64) and 7 (AMD64) got `queue_full` and were requeued, and all six reports then succeeded. `export-isolated`, which requires `isolation: gvisor_sandbox`, was **refused** with HTTP 422 `no_eligible_runtime` (`wasmtime: unsupported, gvisor: unavailable`); it was not run on Wasmtime. Malformed input was dead-lettered as `guest_failed`, and an oversized report as `resource_exhausted`. The service shut down cleanly. |
| Mixed configuration without gVisor | Refuses to start: `isolyn check` exits 2 with `configuration rejected: gvisor worker: …`. Run in development CI on a non-root Linux runner (§4). Reproduced on macOS ARM64 with `gVisor requires a Linux AMD64 worker`. |
| **Mixed (Wasmtime and gVisor)** | **Pending: stage B (§10).** Expected: `export-isolated` runs on gVisor with output identical to the WASI build, `export-standard` stays on Wasmtime, and sandbox state is unchanged afterwards. **Not yet observed.** |

## 4. Verification runs

| Run | What | Result |
|---|---|---|
| [49317608463](https://github.com/aamirabid-org/isolyn/actions/runs/49317608463) | Published release verification, dispatched on `m7-l3-examples` at `51bea54`: version `0.1.0`, crate SHA-256 `09e6b0d3…eb1f` | **11 of 11 jobs passed.** The existing crate, library and archive jobs, plus the new `examples` job: crates.io on Ubuntu 24.04 AMD64, and archives on Ubuntu 24.04 AMD64 and ARM64. [Evidence](../../benchmarks/m7-l3-published-49317608463.log) |
| [49317505145](https://github.com/aamirabid-org/isolyn/actions/runs/49317505145) | Linux verification, PR #17 at `51bea54` | **Failed** in the documentation link check. Two links pointed to this record, which did not exist yet. The engineering jobs were skipped and the gate failed, as designed. This record fixes it. |
| [49320616311](https://github.com/aamirabid-org/isolyn/actions/runs/49320616311) | Linux verification, PR #17 at `7fc0474` | **Every job and `Required checks` passed** (§4.1). [Evidence](../../benchmarks/m7-l3-dev-ci-49320616311.log) |

### 4.1 Development CI

Run [49320616311](https://github.com/aamirabid-org/isolyn/actions/runs/49320616311) on `7fc0474` passed every job: change scope with the offline link check and the legacy URL check, the standard and adversarial suites on AMD64 and ARM64, the minimum Rust and packaged crate, the dependency policy, and the matched echo job with the new example step. In that step, on a runner user without root:

- **E1:** `7 tool calls checked, 0 differences`. The pathological glob was `timed_out` at 501 ms, and `web_search` got HTTP 400 `conflicting_requirements`.
- **E2 from crates.io** (`isolyn =0.1.0`, `--locked`) **and against the checkout:** `all checks passed` both times, with the tamper refusal, truncation at 4,096 bytes and `execution queue is full`.
- **E3 portable:** `12 jobs checked (portable), 0 differences`; 7 submissions met backpressure and were requeued.
- **E3 mixed without gVisor:** `configuration rejected: gvisor worker: native execution requires an operator-managed root worker`, exit 2.

The commit that adds this paragraph and its evidence file changes only documentation. Its own run must also pass `Required checks`; that run on the final head of PR #17 is the stage A gate.

### 4.2 Published artefacts: checksums and provenance

| Artefact | Check | Where | Result |
|---|---|---|---|
| crates.io `isolyn-0.1.0.crate` | SHA-256 of the downloaded `.crate` equals `09e6b0d3cb66588346c5807ddee62ddc305029c678cffaffeb441d1650d9eb1f`; E2's `Cargo.lock` pins the same checksum | 49317608463, crate jobs and `examples` (crate) | `OK` |
| `isolyn-0.1.0-x86_64-unknown-linux-gnu.tar.gz`, `isolyn-0.1.0-aarch64-unknown-linux-gnu.tar.gz` | `sha256sum -c SHA256SUMS` | 49317608463, `examples` (archive) and the four `Release download` jobs | `OK` on every runner |
| Same archives | `gh attestation verify … --source-ref refs/tags/v0.1.0` (build provenance from `release.yml` at the tag) | Same jobs, under `set -e` | Passed |
| Release assets on GitHub | Digest of each of the 6 assets compared with the M6 record | From the maintainer's session, 2026-12-14 | Unchanged |

## 5. Actual and simulated failures

| Failure | Status | Source |
|---|---|---|
| Deadline expiry | **Actual** | E1 `pathological-pattern`; E2 `spin`, 300 ms |
| Output truncation | **Actual** | E1 `oversized-page`; E2 `flood` |
| Memory exhaustion | **Actual** | E2 `alloc`; E3 `report-oversized` |
| No network, files or environment for the guest | **Actual** | E1 `fetch-internal-address`; E2 `misbehave state` |
| Policy refusal before execution | **Actual** | E1 `conflicting_requirements`; E2 and E3 `no_eligible_runtime` |
| Tampered artefact refused | **Actual** | E2 step 2 |
| Cancellation | **Actual** | E2 step 6 |
| Backpressure (`queue_full`, `QueueFull`) | **Actual** | E3 burst; E2 step 7 |
| gVisor required but unavailable | **Actual** | E3 portable `export-isolated`; E3 mixed start without gVisor |
| `cleanup_failed` | **Simulated** | E1 and E3 pass one hand-written response through their own handling code. Their output labels it `SIMULATED, not produced by this run`. No simulated output is presented as runtime behaviour. Real evidence: [M5 cleanup fault verification](../../reference/gvisor.md#m5-cleanup-fault-verification), runs [48782848465](https://github.com/aamirabid-org/isolyn/actions/runs/48782848465) and, on the release revision, [48844182966](https://github.com/aamirabid-org/isolyn/actions/runs/48844182966). |
| Native gVisor execution in E3 | **Pending** (stage B) | — |

## 6. Advantages and trade-offs against direct integration

Each example README has a "Why Isolyn here" section with run links. In summary:

**What Isolyn adds over embedding Wasmtime, or driving `runsc`, directly**
- **Artefact pinning:** SHA-256 checks before compilation or execution (E2 step 2), and at service start (all examples).
- **Stable refusals:** `conflicting_requirements`, `no_eligible_runtime` with a per-runtime decision, and `queue_full`, all before any guest runs (E1, E2, E3).
- **Limits with ceilings:** per-call deadline, memory and output limits, with distinct outcomes and a truncation flag (E1, E2).
- **Bounded admission:** immediate refusal rather than an unbounded queue (E2, E3).
- **One result shape:** the same for the library, CLI and HTTP, and for both runtimes. Moving a job to gVisor changes a requirement, not the caller (E3).
- **Cleanup confirmation:** capacity is released only after confirmed cleanup, with quarantine otherwise (verified in M5; simulated here).

**What it costs (measured, cited in the READMEs)**

Corrected on 2026-12-14, before the merge, at the owner's review: the first version of this section and of the E3 README attributed the gVisor figures to run 48843753880. That run has no native measurements; they come from the native run 48844182966. No figure changed.

| Measurement | Result | Conditions | Evidence |
|---|---|---|---|
| HTTP service over the library, WASI echo, persistent connection | 259.0 µs against 145.5 µs at p50; median paired difference **+113.0 µs** (fresh connection: +171.7 µs) | `benches/service.rs` on `e58625d`. 300 uncontended paired trials after 30 warm-up runs, path order rotated; the difference is the median of per-trial differences. Hosted Ubuntu 24.04 AMD64, 4 vCPU AMD EPYC 9V74, client and server on the same runner. | [run 48843753880](https://github.com/aamirabid-org/isolyn/actions/runs/48843753880), [log](../../benchmarks/m6-public-baseline-48843753880.log) |
| Warm Wasm execution | 122.3 µs through Isolyn against 121.9 µs through direct Wasmtime at p50 | Matched 256-byte echo harness (`benches/echo.rs`), same run and runner | same |
| Fresh gVisor sandbox, static AMD64 echo | median **88.8 ms** through Isolyn against **87.3 ms** through direct `runsc`, 12 sandboxes each | Native workflow on `e58625d`, runsc `20261207.3` (systrap), root worker in a delegated cgroup, same runner type. Twelve samples per path establish only that Isolyn adds little to `runsc`, not a precise overhead. | [run 48844182966](https://github.com/aamirabid-org/isolyn/actions/runs/48844182966), [log](../../benchmarks/m6-native-public-48844182966.log) |
| Fresh jail with nsjail 3.6 against a fresh Isolyn gVisor sandbox | ≈5 ms against ≈100 ms, four static workloads, three sessions | M5 runs 48769633938, 48771418644, 48771424485, on the 2 vCPU hosted runners the repository had while private. nsjail used namespaces and cgroup v2 limits without a seccomp policy; its guest calls the host kernel. **Different isolation classes:** this measures cost, not safety, and is no claim that either is more secure. | [M5 §2](../../performance/m5-competitive.md#2-fresh-sandbox-per-execution-nsjail-36-vs-isolyn-gvisor) |
| Compilation in every new process | 49–113 ms per module, no persistent cache | M5, hosted runners | [M5 §1.4](../../performance/m5-competitive.md#14-setup-and-compilation) |

These are measurements on hosted runners with the stated workloads. They support no general claim of speed or security relative to Wasmtime, gVisor, nsjail or any other system.

**Trade-offs stated in every example**
- In-process Wasmtime.
- Linear-memory-only limits and cooperative deadlines.
- Loopback-only HTTP without authentication.
- No warm instances.
- WASI Preview 1 only.
- gVisor needs a root worker on Linux AMD64.
- No network egress policy.

## 7. Documentation and legacy URLs

| Check | Result |
|---|---|
| New pages | Four. `guide/getting-started.md`, `guide/examples.md` and `guide/troubleshooting.md` under Getting Started; `performance/reproduce.md` under Performance. All are in `SUMMARY.md` and the documentation index, and no existing page moved or was renamed. |
| Getting started on clean runners | The guide's `crate` and `archive` blocks run verbatim in 49317608463. The first result came 208 s after starting from crates.io (mostly compilation) and 0–1 s after starting from the archive. |
| Troubleshooting | Every quoted message was produced by a 0.1.0-source release build on macOS ARM64 on 2026-12-14, or comes from the source or a cited run |
| Reproduction guide | Its local sequence (matched echo, managed, service, regression ratios) ran on macOS ARM64 in 17 s and produced every file it names. Those local numbers are not published as results. |
| Site build, links and anchors | lychee offline in the change-scope job of 49320616311: passed. Run 49317505145 had failed this check only on the two links to this record. |
| Legacy URLs, built site and v0.1.0 README | `check-legacy-urls.py` in the same job: passed |
| Legacy URLs, deployed site before the merge | `check-legacy-urls.py --site https://isolyn.dev` from the maintainer's session, 2026-12-14: 181 served at their old path, 35 redirected with targets answering 200. `--release v0.1.0`: 20 README links resolve; of the 191 `docs/` files, 159 are at their path and 32 moved as the manifest records. |

Found at stage A: [platforms and compatibility](../../guide/compatibility.md#prebuilt-binaries) still described the archives as release candidates and said nothing had been published. Corrected under the owner's conditional authorisation (§7.1).

### 7.1 Corrections authorised after the stage A review

On 2026-12-14 the owner accepted stage A and authorised narrowly scoped documentation corrections before the merge. No engine, workflow, script or example code changed in this step.

| Document | Correction |
|---|---|
| [`guide/compatibility.md`](../../guide/compatibility.md#prebuilt-binaries) | The prebuilt-binaries section now describes 0.1.0 as a publicly available experimental pre-release, links the GitHub release and the crate, and cites the published-release verification runs 48861601019 and 49317608463. The AMD64 row still says the published archive has not been run under gVisor; that stays until stage B. |
| [`guide/examples.md`](../../guide/examples.md), [`examples/README.md`](../../../examples/README.md), [E3 README](../../../examples/job-worker/README.md) | E3 `mixed` claims are marked pending native verification. The `mixed` expectations are no longer presented as observed. "CI runs the README commands" now names the marked blocks and says the `mixed` block is not among them. "Runs anywhere" is replaced by the platforms actually verified. Which refusal was checked in CI and which was observed by hand on macOS is now stated. |
| [E1 README](../../../examples/agent-tools/README.md), [E3 README](../../../examples/job-worker/README.md), §6 above | The gVisor figures now cite native run 48844182966, not 48843753880. The HTTP overhead states its conditions and method. The nsjail comparison states the isolation classes and configuration. |
| [`architecture/prd.md`](../../architecture/prd.md) | R2 now names an operator-registered static non-PIE Linux AMD64 executable with internally generated OCI bundles, under a dated clarification. It no longer reads "OCI workload". |
| [`reference/execution-contract.md`](../../reference/execution-contract.md) | The title loses "(draft)". A dated status note says it is the experimental 0.1.0 contract: not stable and not production-ready. No inbound link used the old title anchor. |
| [`docs/README.md`](../../README.md) | M6 shows as closed, with its acceptance report, and the M7 plan is linked. "Draft release notes" becomes "v0.1.0 release notes". |

Historical records (M1–M6 and M7 L1) are unchanged. The README's documentation table does not yet list the new guides: discoverability is L2 work.

## 8. Resources

L3 runs, each on public runners at 0 billable minutes, are in the [ledger](../../project/actions-ledger.md#m7-runs). **New expenditure: $0.** No account, service or paid feature was added.

## 9. Open items at stage A

1. **E3 mixed mode:** stage B (§10).
2. **Stale compatibility wording:** corrected (§7.1).
3. **The weekly `deps.yml` schedule did not run on 2026-12-14.** The dependency policy still runs inside every full CI run, including the L3 runs.

## 10. Stage B: post-merge native verification

Only after the owner approves stage A and authorises the merge.

### Procedure

1. **Land PR #17** by fast-forward, after `Required checks` pass on its head. Never bypass. Confirm the push was evaluated `pass` with `gh api "repos/aamirabid-org/isolyn/rulesets/rule-suites?ref=main"`.
2. **Site deploy.** The push runs `pages.yml`. Check the deployed site with `python3 scripts/check-legacy-urls.py --site https://isolyn.dev` (216 legacy URLs), and request the four new pages.
3. **Dispatch the native run** from `main` with no other mode:

   ```sh
   gh workflow run gvisor-native.yml --ref main -f example=e3
   ```

4. **The pass criteria,** all from the run's `example-e3.log` artifact. For each of the two binaries (built from `main`, and the published v0.1.0 binary after its checksum checks):
   - `12 jobs checked (mixed), 0 differences`;
   - `export-isolated` is `done` on `gvisor`, with output equal to the WASI build;
   - `export-standard` is `done` on `wasmtime`;
   - at least one submission met backpressure;
   - health afterwards is `ok, in_flight 0, queued 0, quarantined 0`;
   - `isolyn serve` exits 0.

   In addition, the before and after sandbox snapshots (workload cgroups, scratch entries, scratch mounts, processes) must be identical.
5. **Record the evidence** as `docs/benchmarks/m7-l3-native-e3-RUN.log`. Then mark E3 mixed mode and stage B passed in this record, add the runs to the ledger, and land that through a pull request.
6. **Present stage B** to the owner for L3 closure.

### If the native verification fails

- **Stop.** Do not rerun until the failure is understood. Classify it before changing anything:
  - **(a)** an example or workflow defect, such as an expectation or setup step;
  - **(b)** a runner or environment problem, such as noexec, delegation or a download;
  - **(c)** a possible engine defect, isolation failure, cleanup leak, or an incompatibility in the published binary.
- **(c) is reported to the owner for separate authorisation and is not fixed under L3**, as the authorisation requires.
- **Nothing public depends on E3 mixed mode.** It is documented as running on a prepared host, and no announcement refers to it.
- **Rollback.** If the owner wants the merged L3 content withdrawn:
  - revert the L3 commits on `main` with `git revert`, through a pull request with Required checks;
  - never force-push or rewrite history;
  - the revert triggers a Pages deploy of the previous content;
  - L1's legacy URLs are unaffected either way, because L3 moved and renamed nothing.
- **Partial rollback.** Alternatively, a smaller corrective pull request can mark E3 mixed mode "not verified" in its README and the walkthrough, keeping E1, E2 and portable E3.
- **The frozen release and tag are never touched in any case.**
