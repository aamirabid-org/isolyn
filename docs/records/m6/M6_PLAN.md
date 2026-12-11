# M6 plan: experimental v0.1.0

Status: **complete; closed on 2026-12-12** ([acceptance report](M6_ACCEPTANCE.md)). Approved 2026-12-11 (G0). M5 was formally accepted the
same day. The owner's decisions (§4) and additional requirements (§1.9) are
part of the plan. G1, G2 and G3 remain mandatory approval gates.

Until the relevant gate is approved:
- the repository's visibility does not change;
- no package or public binary is released;
- no name is registered;
- nothing is purchased or announced.

The release scope is the verified M1–M5 product. M6 adds no runtime,
isolation model or API capability. Any significant architectural or product
change needs separate approval. M6 makes the existing product installable,
documented, supportable and verifiable by someone who is not its author. It
ends with a v0.1.0 release candidate, held for the owner's decision to
publish.

Inputs:
- the [release checklist](../../project/release-checklist.md);
- the [repository review](../m5/REPOSITORY_REVIEW.md) (R1, R12, R13, R16);
- the [M5 limitations](../../project/roadmap.md#m5-acceptance);
- the [competitive comparison](../../performance/m5-competitive.md).

## 1. Workstreams

### 1.1 Public repository readiness

| Item | Work | Exit criterion |
|---|---|---|
| Contributor onboarding (R12) | Replace `START_HERE.md` and `CONTRIBUTING.md` with: how to build, the test tiers, why native and adversarial tests run only in CI, the evidence rules and commit conventions. Add issue and pull-request templates. | A new contributor can build and run the standard tests from `CONTRIBUTING.md` alone, checked on a clean hosted runner |
| Agent instruction files | O7: exclude `AGENTS.md`, `CLAUDE.md` and `START_HERE.md` from the public tree and from every distribution artifact. They stay as untracked local files and are ignored by Git. Their past exposure in history is reviewed, and history is not rewritten. | Files absent from the tree, the crate and the release archives; CI checks this; history exposure recorded in the review |
| History and content review | Scan the full history for secrets, personal data and absolute local paths before visibility changes. Check every evidence file for runner or account details that should not be public. Never rewrite history: anything found is reported to the owner first. | Scan report recorded; owner sign-off |
| Repository settings | Proposed for the owner to apply: description, topics, branch protection on `main` with the required checks, private vulnerability reporting, Dependabot alerts. Nothing changes until approved. | Settings proposal reviewed |
| Community files | Support statement (experimental, best effort). Contributor Covenant as the code of conduct (O8). | Files present |

### 1.1a Carried-over engineering items

The work is limited to what release quality needs:

- The timing margin of `http_slow_clients_during_saturation_are_bounded_and_release_everything`, which failed once on ARM64. Make its setup independent of the 1 s header window without weakening any bound it asserts.
- Investigate the Wasm p95 and p99 tail ([M5_COMPETITIVE §1.3](../../performance/m5-competitive.md#13-tails-an-isolyn-weakness)) before the release text makes any latency statement.

A compilation cache and warm-sandbox pools are product changes. They are not in M6 unless the owner approves them.

**Findings (2026-12-11).**

*ARM64 test (K6).* The failing read was most likely the connection meant to be refused over the cap. Reconstructed timeline:
- The slow clients hold their connection slots only until the 1 s header deadline.
- Setup ran between connecting them and opening the over-cap connection: the `queue_full` POST (allowed up to 500 ms), a 100 ms sleep and scheduling delay on a busy 2-vCPU runner.
- If that setup passed 1 s, the slow clients' slots were already free, so the over-cap connection was accepted. It was then closed at its own header deadline with no response: `incomplete response ""`.
- The test's `< 900 ms` check came only after that read, so it could not report the cause.

It was not reproduced locally, so this is the most likely cause, not a confirmed one.

The fix:
- removes the sleep, which the server's in-order accept makes unnecessary;
- asserts that setup took under 800 ms before opening the connection, so a recurrence names its cause.

Every bound the test asserts is unchanged. Setup cannot be made fully independent of the header window:
- the Wasmtime profile caps a deadline at 3 s;
- the queued request must still be waiting after the slow clients close;
- so a wider header window would take margin from the later health check instead.

*Wasm tail.* Each Wasmtime execution spawns and joins a deadline thread (`src/deadline.rs`). A local probe on macOS ARM64 measured three distributions in microseconds, 5,000 calls × 3 runs, after the M6 changes:

| Measurement | p50 | p95 | p99 |
|---|---:|---:|---:|
| Echo execution | 62 | 90–97 | 106–147 |
| Thread spawn and join alone | 24 | 36–40 | 42–62 |
| A persistent timer thread, armed and disarmed with a synchronous acknowledgement | 6 | 12 | 18–24 |

So the per-call thread is about 40% of the median and contributes to the tail. It does not explain the whole tail: the gap between p95 and p50 is about 30 µs for the execution and about 13 µs for the thread. Store, instance and linear-memory setup are the likely remainder.

These are local, indicative numbers, not hosted-runner evidence, and the latency claims are unchanged.

**Proposed for G1:**
- Replace the per-call thread with one persistent timer thread per executor.
- Disarm it synchronously before an execution returns, so a stale deadline can never interrupt the next execution.
- Re-verify with the deadline, cancellation and adversarial suites and a hosted benchmark.

This changes a verified security control, so it waits for owner approval.

*Second ARM64 race (K6).* Run 48804706058 failed `shutdown_cancels_in_flight_work_and_logs_no_guest_data` on ARM64 ([log](../../benchmarks/m6-linux-arm64-48804706058-shutdown-race.log)):
- Health counts a request as in flight once it is admitted, before a worker is leased.
- Shutdown arrived in that gap, so the request was cancelled before execution (`code=cancelled`) rather than during it (`outcome=cancelled`).
- The service behaved correctly; the test stopped too early.

The test now also waits for a Wasmtime worker to be busy, using the health `idle` count. The assertions are unchanged.

Run 48808080784 then failed `client_disconnect_cancels_execution_and_returns_capacity_after_cleanup` on ARM64 for the same reason ([log](../../benchmarks/m6-linux-arm64-48808080784-disconnect-race.log)). Even after a whole `queue_full` request round trip, the worker had not yet been leased: parallel tests running CPU-bound guests on 2 vCPUs can starve the leasing thread. That test now waits the same way.

The remaining callers of `wait_for_in_flight` need only admission, or assert `timed_out` or `admission_timed_out`, which hold whenever the lease happens.

### 1.2 Security disclosure

- Complete `SECURITY.md` (R1):
  - name the private reporting channel (GitHub private vulnerability reporting once the repository is public, decision O5);
  - state the supported versions (v0.1.x only);
  - give a best-effort response target for a single maintainer;
  - set out a coordinated-disclosure timeline.
- Publish one limitations page, linked from the README, the API reference and the release notes. It is built from the M5 classification and the M5 acceptance limitations.
- Keep the statement that Isolyn is not for hostile multi-tenant production use and has had no independent security review.

### 1.3 Release engineering

| Item | Work |
|---|---|
| Versioning policy | SemVer 0.x. State what may change between 0.y releases, and that the HTTP contract is versioned separately as `/v1` with its JSON schema. |
| Public API decisions | Decide R16 (rename the Wasmtime executor types, a breaking change) before the first publication (O4). Rustdoc on every public item; `cargo doc` with warnings denied in CI. |
| Cargo metadata (R13) | `repository`, `readme`, `keywords`, `categories`, and a `rust-version` taken from a tested minimum. CI builds at that version, so it is not a guess. |
| Changelog (R13) | `CHANGELOG.md` with a v0.1.0 entry summarizing M1–M5 and linking to evidence |
| Crate dry run | `cargo publish --dry-run` in CI. Build and test the packaged `.crate` after extracting it, so a missing file fails CI. |
| Release workflow | A tag-triggered workflow that only *prepares* a draft release: <ul><li>builds `isolyn` for the approved targets (O3);</li><li>writes SHA-256 checksums;</li><li>adds build provenance where the plan allows (§3);</li><li>attaches third-party license notices for the binary;</li><li>writes release notes from a template.</li></ul> Publishing the draft stays a manual owner action. |
| Third-party notices | Generate license notices for the binary's dependency graph, using a pinned, CI-only tool if one is needed. This follows the M5 dependency policy. |
| Release verification run | On the release commit: <ul><li>full Linux CI;</li><li>native workflow;</li><li>dependency job;</li><li>package dry run;</li><li>documentation link check;</li><li>the evaluation guide rerun against the release build.</li></ul> Run IDs go into the release notes. |

### 1.4 Distribution

Channels follow decisions O2 and O3:

| Channel | Proposal | Notes |
|---|---|---|
| Source | `git clone` and `cargo build --features cli` | Always available |
| crates.io | Publish the `isolyn` crate as 0.1.0 | Irreversible: a published version can be yanked but not deleted. Requires the name decision (O1). |
| Prebuilt binaries | `x86_64-unknown-linux-gnu` (Wasmtime and gVisor) and `aarch64-unknown-linux-gnu` (Wasmtime only), on GitHub Releases | macOS binaries are evaluated, but they do not block the release. No Windows binaries. |
| Container image | Not proposed for v0.1.0 | The native profile needs a dedicated root worker, which an image would obscure |
| Package managers (Homebrew, apt and others) | Not proposed for v0.1.0 | Revisit after feedback |

### 1.5 Installation verification

A CI workflow installs Isolyn the way a user would, on clean hosted runners,
and runs one `check`, one `run` and one `serve` request against the published
example configuration.

The install paths are:
- from a source checkout;
- from the packaged `.crate`, extracted and built offline with its lock file;
- from the draft release binaries, after verifying their checksums.

It covers Ubuntu 24.04 and 22.04 on AMD64, Ubuntu 24.04 on ARM64 for
Wasmtime, and macOS ARM64 for Wasmtime from source. The native install path is
verified by the existing native workflow following the operator guide in
[GVISOR.md](../../reference/gvisor.md).

### 1.6 Documentation website

- A static site generated from the existing Markdown in `docs/`, so there is one source of truth. It needs no new runtime dependency in the crate. The generator runs only in CI and is pinned.
- Pages:
  - overview;
  - quick start (under ten commands, tested in CI);
  - installation;
  - operator guide (configuration, Wasmtime, native gVisor worker);
  - API reference and JSON schema;
  - execution contract;
  - security model and limitations;
  - benchmarks and the competitive comparison, with their isolation-class caveats;
  - changelog.
- A link checker runs in CI.
- Hosting: GitHub Pages under the organization's default domain once the repository is public (O6). A custom domain needs a separate purchase decision and is not proposed.

### 1.7 Practical examples

These build on the M5 examples (`examples/embed.rs`, `examples/workloads/`) and the `docs/api/examples` clients, which CI already runs. Each new example is built and run in CI, uses only registered workloads, and shows its limits and rejection paths:

- Data transformation over HTTP: CSV to JSON from Python, with a policy rejection and truncation shown.
- Embedding in a Rust service: a Rust program that calls the library from several threads, with cancellation and capacity shown.
- A native gVisor workload: a static executable run on a native worker, with the operator setup it requires.
- Moving from the CLI to the service: the same request through `isolyn run` and HTTP, showing they agree.

No example implies multi-tenant or production hostile use.

### 1.8 Launch preparation

- Release notes, a short announcement draft and a limitations summary. Every performance or security statement links to M5 evidence and names its isolation class and runner.
- No statement of general performance superiority or equivalent security. The comparison wording follows [M5_COMPETITIVE.md §4.9](../../performance/m5-competitive.md#49-positioning).
- Where and when to announce is the owner's decision (O9). Nothing is posted without approval.

### 1.9 Additional requirements (owner, 2026-12-11)

| # | Requirement | Where it is met |
|---|---|---|
| 1 | Positioning, target users, use cases and differentiation, each supported by evidence | README and the site's overview page, with every claim linked to M5 evidence |
| 2 | A professional README and documentation website | §1.6, the README rewrite |
| 3 | First successful execution within five minutes on a supported, prepared environment | A quick start whose commands CI times on a clean runner, using a prebuilt binary or a source build that is already cached |
| 4 | SBOM, SHA-256 checksums, third-party licence notices, dependency auditing and build provenance where supported | The release workflow (§1.3). Provenance applies only where the plan supports it (§3). |
| 5 | The project licence and dependency licence compatibility verified | A licence review recorded in [DEPENDENCIES.md](../../security/dependencies.md) |
| 6 | An explicit platform and isolation-backend compatibility matrix | One page, linked from the README |
| 7 | The intermittent ARM64 test and the Wasm tail latency investigated, without weakening guarantees | §1.1a, with findings recorded |
| 8 | Installation and examples validated from clean environments | §1.5 and §1.7 |
| 9 | The repository history and public-facing content reviewed for secrets, personal information, internal instructions and development artifacts | §1.1; the review report lands at G1 |
| 10 | Release claims accurate, reproducible and supported by evidence | §1.8; every claim links to evidence |

## 2. Sequence and approval gates

| Gate | Before | Owner decision |
|---|---|---|
| G0 | Any M6 work | Approved 2026-12-11 |
| G1 | Changing repository visibility | Approved 2026-12-11 with conditions (§9) |
| G2 | Publishing to crates.io or creating a public release | Release candidate verified (§1.3), name decision O1, distribution decisions O2 and O3 |
| G3 | Any announcement | Final release notes and announcement text approved (O9) |

The work order is:
1. readiness files, `SECURITY.md`, metadata and the API decisions;
2. the release and installation workflows, run against a release-candidate tag on a branch, with the draft release left unpublished;
3. the documentation site, built in CI but not deployed until G1;
4. the examples;
5. a full release verification run;
6. presentation to the owner.

## 3. Budget

| Item | Proposal |
|---|---|
| Money | $0. No purchases, domains or paid services are proposed. The Actions budget stays at $0 with further usage blocked. |
| Actions while private | A 700 job-minute cap for M6, on standard runners within the included allowance: <ul><li>about 8 full Linux CI runs ≈ 300;</li><li>3 native runs ≈ 35;</li><li>installation verification ≈ 120;</li><li>release workflow trials ≈ 100;</li><li>documentation site and link checks ≈ 40;</li><li>a reserve of ≈ 105 for final regression.</li></ul> Tracked in the [Actions ledger](../../project/actions-ledger.md) as in M5. |
| Actions after the repository is public | Standard GitHub-hosted runners do not count against the allowance for public repositories. The cap would then apply only to work done while private. To be confirmed against GitHub's billing page at that time. |
| Build provenance | GitHub artifact attestations are expected to be available for public repositories on the current plan. For private repositories they need a higher plan. If the repository stays private, the release ships SHA-256 checksums only, and that is stated. |

## 4. Owner decisions (2026-12-11)

| ID | Decision |
|---|---|
| O1 | Keep the name "Isolyn" provisionally, pending name clearance. Clearance is a G2 condition. |
| O2 | Prepare both GitHub Releases and crates.io distribution. Publishing either needs G2. |
| O3 | Ship Linux AMD64 and ARM64 binaries, each with its verified backend capabilities stated: AMD64 has Wasmtime and gVisor; ARM64 has Wasmtime only. Evaluate macOS binaries, but they do not block the release. |
| O4 | Complete the R16 breaking rename before v0.1.0, documenting the exact changes and updating every affected reference. |
| O5 | GitHub private vulnerability reporting, with `SECURITY.md` |
| O6 | GitHub Pages |
| O7 | Exclude internal agent instruction files from the public repository and from distribution artifacts. Review their historical exposure without rewriting history. |
| O8 | Contributor Covenant |
| O9 | Announcement channels and timing deferred to G3 |
| O10 | A 700-minute Actions cap and $0 expenditure |

## 5. Acceptance criteria

- Every blocking item in the [release checklist](../../project/release-checklist.md) is done, or recorded as an owner decision.
- The installation workflow passes on every listed platform from source, from the packaged crate and from the draft release binaries.
- The quick start is tested in CI.
- The documentation site builds with no broken links.
- The evaluation guide passes against the release build.
- `SECURITY.md`, the limitations page and the changelog are complete and consistent with M5 evidence.
- A full release verification run passes on the release-candidate commit, and its run IDs are recorded.
- The release candidate is presented to the owner, unpublished.
- Every additional requirement in §1.9 is met, with evidence recorded.
- The G1 report presents:
  - the completed work;
  - its verification evidence;
  - the remaining risks;
  - budget use;
  - the proposed public repository settings.

## 6. Risk register

| ID | Risk | Impact | Mitigation | Status |
|---|---|---|---|---|
| K1 | The name is not cleared (O1) | Rename after publication | No publication before clearance (G2); the name is used in few places | Accepted by the owner at G2, with the documented trademark limitations ([name check](../m5/NAME_RESEARCH.md)) |
| K2 | Internal instructions, personal data or secrets in history | Exposure when the repository goes public | Full history scan before G1; history is not rewritten, and findings go to the owner | Reviewed: no secrets; three accepted exposures for the owner |
| K3 | A breaking API change after v0.1.0 | Users hit churn | R16 completed before release (O4); versioning policy | Mitigated: R16 done |
| K4 | Claims drift from evidence | Misleading the public | Every claim links to evidence; release text is reviewed at G3 | Release notes reviewed and qualified at G2; announcement text moves to M7 gate L4 |
| K5 | The Actions cap is exceeded | Blocked runs; no charge, because the budget is $0 | Ledger per run; full CI only where needed | Closed: 356 of 700 private minutes; public runs billed 0 |
| K6 | Intermittent test failures on ARM64 | A noisy release verification | Investigation in §1.1a | Mitigated: three timing races fixed in the tests, none in the service; watch further ARM64 runs |
| K7 | Build provenance unavailable while private | Weaker supply-chain evidence | Checksums and SBOM always; attestations once public, where the plan allows | Closed: both 0.1.0 archives are attested |
| K8 | A dependency licence incompatible with Apache-2.0 distribution | Distribution blocked | Licence review; cargo-deny licence allow list | Mitigated: all licences compatible |
| K9 | Single maintainer | Slow security response | A stated best-effort response target in `SECURITY.md` | Accepted |

## 7. Progress

| Item | State | Evidence |
|---|---|---|
| R16 rename (O4) | Done | [CHANGELOG](../../../CHANGELOG.md#breaking-changes); Linux CI [48794115501](https://github.com/aamirabid-org/isolyn/actions/runs/48794115501) |
| Agent instruction files (O7) | Done: untracked, ignored, refused by CI | [History review](../m5/REPOSITORY_REVIEW.md#m6-history-and-content-review) |
| History and content review (req. 9) | Done; two decisions for G1 | [History review](../m5/REPOSITORY_REVIEW.md#m6-history-and-content-review) |
| Community files (O5, O8) | Done: CONTRIBUTING, Contributor Covenant 2.1, SUPPORT, issue and PR templates, SECURITY with private reporting | Repository root, `.github/` |
| Licence review (req. 5) | Done | [DEPENDENCIES](../../security/dependencies.md#compatibility-with-isolyns-licence) |
| Cargo metadata, `rust-version` 1.95, packaged crate tested | Done | Linux CI [48801943689](https://github.com/aamirabid-org/isolyn/actions/runs/48801943689) |
| Release workflow: binaries, notices, SBOM, checksums (O2, O3, req. 4) | Two candidates built. The second ([48804532588](https://github.com/aamirabid-org/isolyn/actions/runs/48804532588)) carries the corrected notices and README. Provenance waits for a public repository. | [Run 48802212076](../../benchmarks/m6-release-candidate-48802212076.log) |
| README and compatibility matrix (req. 1, 2, 6) | Done | [README](../../../README.md), [COMPATIBILITY](../../guide/compatibility.md) |
| Documentation site (O6) | Built and link-checked in CI; Pages deployment waits for a public repository | `scripts/build-docs-site.py`, `docs/SUMMARY.md` |
| Install verification and quick-start timing (req. 3, 8) | Done:<br>• all 8 jobs passed;<br>• archives meet the five-minute target in seconds;<br>• from source, the first build takes about 6.5 min on 2-vCPU AMD64 and 4.5 min on ARM64, which the README now states | [Run 48805948776](../../benchmarks/m6-install-verification-48805948776.log) |
| ARM64 intermittent tests (K6) | Three test races diagnosed and fixed (slow-client setup; shutdown and disconnect before lease); no service defect found | §1.1a |
| Wasm tail latency (req. 7) | Investigated; change proposed for G1 | §1.1a |
| G2 preparation | Done. Release candidate `46f25c5` passed:<br>• Linux CI;<br>• the native gVisor suite;<br>• the dependency policy;<br>• the release build;<br>• clean-environment installation.<br><br>The G2 report is ready for the owner. | [G2 report](G2_RELEASE_CANDIDATE.md) |
| Presentation phase | Done on `main`, with the engine frozen:<br>• README with tagline, diagram and use cases;<br>• navigation grouped into six sections;<br>• website plan;<br>• brand asset locations;<br>• identity review.<br><br>Only `README.md` differs from `46f25c5` among the shipped files (A6). | [G2 report §22](G2_RELEASE_CANDIDATE.md#22-presentation-phase-2026-12-11) |
| Presentation acceptance | Done:<br>• description and topics applied;<br>• noreply commit email set for this repository;<br>• direct USPTO and CIPO searches recorded;<br>• custom-domain and brand-asset intake prepared.<br><br>The final candidate waits for the owner's assets and contacts. | [G2 report §24](G2_RELEASE_CANDIDATE.md#24-path-to-the-final-release-candidate) |
| Final branding consolidation | Committed as the frozen release candidate after the G2 authorisation of 2026-12-11:<br>• assets audited and integrated;<br>• `BRAND_LICENSE.md`;<br>• contacts placed. | [G2 report §25](G2_RELEASE_CANDIDATE.md#25-final-consolidation) |
| Release and closure | Done:<br>• `e58625d` verified on public runners;<br>• tagged `v0.1.0`;<br>• release files built with provenance;<br>• published as a GitHub pre-release;<br>• crate published by the owner;<br>• both channels verified from their public endpoints;<br>• `isolyn.dev` served over HTTPS. | [M6 acceptance](M6_ACCEPTANCE.md) |
| G1 closing regression | Done:<br>• Linux CI passed every job on AMD64 and ARM64;<br>• the native gVisor suite passed 17 native and 4 native service tests | [48810809248](https://github.com/aamirabid-org/isolyn/actions/runs/48810809248), [48813315707](https://github.com/aamirabid-org/isolyn/actions/runs/48813315707) |


## 8. Public repository settings

The owner approved this proposal at G1, with additions (§9). The [applied settings](#81-applied-settings) section below records what has been done. The repository stays private until G2.

State before G1, read on 2026-12-11:
- The repository is private.
- On GitHub Free, private repositories cannot have branch protection or rulesets, so `main` has no required checks today.
- The description and topics claim more than the evidence supports: "adaptive runtime selection", "unified resource management", `ai-infrastructure`, `cloud-native`.

| Area | Proposed setting | Reason |
|---|---|---|
| Description | "Run operator-registered workloads with explicit limits: WASI modules on Wasmtime, or static Linux binaries in a fresh gVisor sandbox per execution. Experimental." | Matches the README and `Cargo.toml` |
| Topics | `sandbox`, `webassembly`, `wasi`, `wasmtime`, `gvisor`, `isolation`, `rust`, `execution-engine` | Remove topics the evidence does not support |
| Homepage | The GitHub Pages URL, once the site is deployed | O6 |
| Features | Issues on; Discussions, Projects and Wiki off | Support goes through issues (`SUPPORT.md`) |
| Merging | Squash and rebase merging allowed, merge commits off, branches deleted after merge | Keeps history linear, as it is now |
| `main` ruleset | Require the CI checks:<br>• `Change scope`<br>• `standard` and `adversarial` on `linux/amd64` and `linux/arm64`<br>• `Minimum Rust and packaged crate (linux/amd64)`<br>• `Matched echo (linux/amd64)`<br><br>Also:<br>• block force pushes and deletion;<br>• require linear history;<br>• allow the owner to bypass. | Skipped jobs count as passing for documentation-only changes |
| Security | Private vulnerability reporting (O5), Dependabot alerts, secret scanning with push protection | O5; free for public repositories |
| Actions | Default `GITHUB_TOKEN` read-only, and approval required for workflows from first-time contributors | Workflows already request only `contents: read`, except the provenance job |
| Pages | Source: GitHub Actions. A deploy job is added to the site build after approval. | O6 |
| Release provenance | The `provenance` job in `release.yml` starts producing attestations as soon as the repository is public | K7 |

### 8.1 Applied settings

Applied on the private repository on 2026-12-11, through the GitHub API, and read back:
- the description and topics in the table above;
- Issues on; Discussions, Projects and Wiki off. Discussions are to be reconsidered in M7.
- squash and rebase merging only, with branches deleted after merge;
- the default `GITHUB_TOKEN` is read-only, and workflows cannot approve pull requests;
- Dependabot alerts and Dependabot security updates are on.
  - Security-update pull requests run the full CI (about 35 minutes each) and count against the cap while the repository is private.

Every workflow now declares `permissions: {}` at the top and grants permissions per job:
- in `release.yml`, only the provenance job holds `id-token: write` and `attestations: write`;
- in `pages.yml`, only the deploy job holds `pages: write` and `id-token: write`.

The settings below are not available on a private repository under GitHub Free.
- [`scripts/apply-public-settings.sh`](../../../scripts/apply-public-settings.sh) applies them. It only prints its plan unless it is given `--apply`, and it refuses to apply while the repository is private.
- It is to be run immediately after the visibility change, once G2 is authorised. It applies:
  - the `main` ruleset with the required checks above, blocking deletion and force pushes, requiring linear history, with an owner bypass;
  - private vulnerability reporting;
  - secret scanning with push protection;
  - approval of workflow runs from first-time contributors;
  - GitHub Pages with GitHub Actions as the source, and the homepage URL.

Not applied, for the owner to consider:
- Actions can require every action to be pinned to a full commit SHA. The workflows already comply, so turning this on would only enforce it. It is not in the approved proposal.

The demonstration branch `demo/d8-injected-slowdown` was deleted on 2026-12-11, after the evidence was preserved:
- the annotated tag `evidence/d8-regression-gate-demo` keeps commit `615a227`;
- the patch is in [`benchmarks/m5-d8-regression-gate-demo-615a227.patch`](../../benchmarks/m5-d8-regression-gate-demo-615a227.patch);
- its run IDs remain in [BENCHMARKS](../../performance/benchmarks.md).

### 8.2 Decisions that were put to the owner at G1
- Whether `demo/d8-injected-slowdown` stays public as regression-gate evidence, or is deleted (its run evidence is already recorded).
- Whether the exposures accepted in the [history review](../m5/REPOSITORY_REVIEW.md#m6-history-and-content-review) are acceptable:
  - a personal email address in the author field of the GitHub-generated initial commit;
  - two commit trailers naming an AI model.
- The Code of Conduct enforcement contact. The file currently points to the maintainer's GitHub profile.
- The security response targets in `SECURITY.md`: acknowledgement in 7 days, assessment in 14 days, disclosure within 90 days.
- Whether to replace the per-call Wasmtime deadline thread (§1.1a).

## 9. G1 decisions and G2 approval items

G1 was approved on 2026-12-11 with these decisions:
- **Settings:**
  - the §8 proposal;
  - Dependabot security updates;
  - job-level permissions for the release and documentation workflows;
  - read-only default Actions permissions;
  - Discussions off until M7.
- **History:**
  - the two AI co-author trailers are accepted;
  - history is not rewritten, and `main` is never force-pushed;
  - the demonstration branch was preserved as evidence and then deleted (§8.1).
- **Security response targets:** 7, 14 and 90 days. They are best-effort targets, not guarantees, and are worded that way in `SECURITY.md`.
- **Deadline thread:** deferred until after v0.1.0, as item P1 in the [roadmap](../../project/roadmap.md#after-v010). The execution security mechanism is unchanged in M6.
- **Platforms:**
  - Linux AMD64 and ARM64 binaries;
  - macOS supported from source only;
  - macOS binaries and Apple signing deferred.
- **Name clearance:** refreshed before G2 ([NAME_RESEARCH](../m5/NAME_RESEARCH.md#refresh-before-g2-m6-2026-12-11)). These are preliminary searches, not legal clearance.

Items that need the owner's explicit decision at G2:

| ID | Item | Recommendation |
|---|---|---|
| A1 | **Personal email in history.** The initial commit `1652c4f`, created by GitHub, records a personal Gmail address as its author. Making the repository public exposes it permanently, because history is not rewritten. | Owner to confirm the exposure is acceptable before visibility changes. |
| A2 | **Commit email for future commits.** The repository's Git `user.email` is the bare string `aamirabid`, which is not an address, so GitHub cannot link commits to the account. | Set `user.email` to GitHub's noreply address for the account, `25232763+aamirabid@users.noreply.github.com`, and enable "Keep my email addresses private" in the account settings. Not changed without approval. |
| A3 | **Code of Conduct contact.** The file points to the maintainer's GitHub profile, which is not a dedicated private channel. | A dedicated, monitored mailbox used only for conduct and security reports (see below). Nothing has been created. |
| A4 | **Name.** No ISOLYN registration was found. However, two small open-source projects named Isolyn describe sandboxed or disposable environments, and the `.com`, `.io` and `.ai` domains are held by others. | Keep the name for v0.1.0, or obtain formal clearance first. This is the owner's risk decision. |
| A5 | **Visibility, publication and release.** These cannot be fully reversed. | The G2 report gives the exact sequence and the recovery procedures. |

Options for the project contact address (none created, none purchased):

| Option | Cost | Notes |
|---|---|---|
| A dedicated mailbox at a free provider, used only for Isolyn | $0 | Available immediately. Not tied to the project's name, so it reads as less official. |
| Forwarding from a project domain, for example `conduct@` and `security@` at `isolyn.dev` | Registration fee for the domain; free forwarding services exist | Recommended if the owner registers a domain. `isolyn.dev` was unregistered on 2026-12-11. |
| GitHub private vulnerability reporting for security, plus one of the above for conduct | $0 for reporting | Security reports already go through private vulnerability reporting once public. A conduct report still needs a private address. |

The recommendation is a free, dedicated mailbox now, moved to a project domain only if the owner decides to register one.
- Either way, the mailbox needs a named person who monitors it.
- Once created, its address replaces the GitHub profile link in `CODE_OF_CONDUCT.md`.
