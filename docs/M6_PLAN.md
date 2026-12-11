# M6 plan: experimental v0.1.0

Status: **approved 2026-12-11 (G0), in progress.** M5 was formally accepted the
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
- the [release checklist](RELEASE_CHECKLIST.md);
- the [repository review](REPOSITORY_REVIEW.md) (R1, R12, R13, R16);
- the [M5 limitations](ROADMAP.md#m5-acceptance);
- the [competitive comparison](M5_COMPETITIVE.md).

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
- Investigate the Wasm p95 and p99 tail ([M5_COMPETITIVE §1.3](M5_COMPETITIVE.md#13-tails-an-isolyn-weakness)) before the release text makes any latency statement.

A compilation cache and warm-sandbox pools are product changes. They are not in M6 unless the owner approves them.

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
[GVISOR.md](GVISOR.md).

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
- No statement of general performance superiority or equivalent security. The comparison wording follows [M5_COMPETITIVE.md §4.9](M5_COMPETITIVE.md#49-positioning).
- Where and when to announce is the owner's decision (O9). Nothing is posted without approval.

### 1.9 Additional requirements (owner, 2026-12-11)

| # | Requirement | Where it is met |
|---|---|---|
| 1 | Positioning, target users, use cases and differentiation, each supported by evidence | README and the site's overview page, with every claim linked to M5 evidence |
| 2 | A professional README and documentation website | §1.6, the README rewrite |
| 3 | First successful execution within five minutes on a supported, prepared environment | A quick start whose commands CI times on a clean runner, using a prebuilt binary or a source build that is already cached |
| 4 | SBOM, SHA-256 checksums, third-party licence notices, dependency auditing and build provenance where supported | The release workflow (§1.3). Provenance applies only where the plan supports it (§3). |
| 5 | The project licence and dependency licence compatibility verified | A licence review recorded in [DEPENDENCIES.md](DEPENDENCIES.md) |
| 6 | An explicit platform and isolation-backend compatibility matrix | One page, linked from the README |
| 7 | The intermittent ARM64 test and the Wasm tail latency investigated, without weakening guarantees | §1.1a, with findings recorded |
| 8 | Installation and examples validated from clean environments | §1.5 and §1.7 |
| 9 | The repository history and public-facing content reviewed for secrets, personal information, internal instructions and development artifacts | §1.1; the review report lands at G1 |
| 10 | Release claims accurate, reproducible and supported by evidence | §1.8; every claim links to evidence |

## 2. Sequence and approval gates

| Gate | Before | Owner decision |
|---|---|---|
| G0 | Any M6 work | Approved 2026-12-11 |
| G1 | Changing repository visibility | History and content scan reviewed; settings proposal approved; O5, O7 and O8 decided |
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
| Actions while private | A 700 job-minute cap for M6, on standard runners within the included allowance: <ul><li>about 8 full Linux CI runs ≈ 300;</li><li>3 native runs ≈ 35;</li><li>installation verification ≈ 120;</li><li>release workflow trials ≈ 100;</li><li>documentation site and link checks ≈ 40;</li><li>a reserve of ≈ 105 for final regression.</li></ul> Tracked in the [Actions ledger](ACTIONS_LEDGER.md) as in M5. |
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

- Every blocking item in the [release checklist](RELEASE_CHECKLIST.md) is done, or recorded as an owner decision.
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
| K1 | The name is not cleared (O1) | Rename after publication | No publication before clearance (G2); the name is used in few places | Open |
| K2 | Internal instructions, personal data or secrets in history | Exposure when the repository goes public | Full history scan before G1; history is not rewritten, and findings go to the owner | Open |
| K3 | A breaking API change after v0.1.0 | Users hit churn | R16 completed before release (O4); versioning policy | Mitigated: R16 done |
| K4 | Claims drift from evidence | Misleading the public | Every claim links to evidence; release text is reviewed at G3 | Open |
| K5 | The Actions cap is exceeded | Blocked runs; no charge, because the budget is $0 | Ledger per run; full CI only where needed | Open |
| K6 | Intermittent test failure on ARM64 | A noisy release verification | Investigation in §1.1a | Open |
| K7 | Build provenance unavailable while private | Weaker supply-chain evidence | Checksums and SBOM always; attestations once public, where the plan allows | Open |
| K8 | A dependency licence incompatible with Apache-2.0 distribution | Distribution blocked | Licence review; cargo-deny licence allow list | Open |
| K9 | Single maintainer | Slow security response | A stated best-effort response target in `SECURITY.md` | Accepted |

## 7. Progress

| Item | State | Evidence |
|---|---|---|
| R16 rename (O4) | Done | [CHANGELOG](../CHANGELOG.md#breaking-changes) |

