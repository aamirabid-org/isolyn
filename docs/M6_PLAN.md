# M6 plan: experimental v0.1.0 (proposal)

Status: **proposal for owner review, not started.** Prepared on 2026-12-11 at
M5 closure. Nothing below has been run. Owner approval is needed before:
- any step that publishes, changes repository visibility, registers names or
  domains, or spends money;
- the plan itself.

The release scope is the verified M1–M5 product, as it stands. M6 adds no
runtime, isolation model or API capability. It makes the existing product
installable, documented, supportable and verifiable by someone who is not its
author. It ends with a v0.1.0 release candidate, held for the owner's
decision to publish.

Inputs: the [release checklist](RELEASE_CHECKLIST.md), the
[repository review](REPOSITORY_REVIEW.md) (R1, R12, R13, R16), the
[M5 limitations](ROADMAP.md#m5-acceptance) and the
[competitive comparison](M5_COMPETITIVE.md).

## 1. Workstreams

### 1.1 Public repository readiness

| Item | Work | Exit criterion |
|---|---|---|
| Contributor onboarding (R12) | Replace `START_HERE.md` and `CONTRIBUTING.md` with: how to build, the test tiers, why native and adversarial tests run only in CI, the evidence rules and commit conventions. Add issue and pull-request templates. | A new contributor can build and run the standard tests from `CONTRIBUTING.md` alone, checked on a clean hosted runner |
| Agent instruction files | Decide whether `AGENTS.md` and `CLAUDE.md` stay in a public repository (decision O7) | Decision recorded and applied |
| History and content review | Scan the full history for secrets, personal data and absolute local paths before visibility changes. Check every evidence file for runner or account details that should not be public. Never rewrite history: anything found is reported to the owner first. | Scan report recorded; owner sign-off |
| Repository settings | Proposed for the owner to apply: description, topics, branch protection on `main` with the required checks, private vulnerability reporting, Dependabot alerts. Nothing changes until approved. | Settings proposal reviewed |
| Community files | Support statement (experimental, best effort). A code of conduct only if the owner wants one (O8). | Files present |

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

Proposed channels, each subject to owner decision O2 or O3:

| Channel | Proposal | Notes |
|---|---|---|
| Source | `git clone` and `cargo build --features cli` | Always available |
| crates.io | Publish the `isolyn` crate as 0.1.0 | Irreversible: a published version can be yanked but not deleted. Requires the name decision (O1). |
| Prebuilt binaries | `x86_64-unknown-linux-gnu` (Wasmtime and gVisor), and optionally `aarch64-unknown-linux-gnu` (Wasmtime only), on GitHub Releases | No macOS or Windows binaries in v0.1.0; macOS stays a source build for development |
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

## 2. Sequence and approval gates

| Gate | Before | Owner decision |
|---|---|---|
| G0 | Any M6 work | Approve this plan, its budget and the decisions marked "now" in §4 |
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

## 4. Decisions for the owner

| ID | Decision | Recommendation | When |
|---|---|---|---|
| O1 | Keep the name "Isolyn" for the public release, given that [NAME_RESEARCH.md](NAME_RESEARCH.md) is not legal clearance | Obtain a qualified clearance opinion, or accept the risk explicitly | Before G2 |
| O2 | Publish to crates.io, or release on GitHub only | GitHub release first; crates.io once the API decisions (O4) are final | Before G2 |
| O3 | Prebuilt binary targets | Linux AMD64 only, with ARM64 (Wasmtime only) optional | Now |
| O4 | R16 breaking rename before v0.1.0 | Decide now; making the change later costs a breaking 0.y release | Now |
| O5 | Vulnerability reporting channel | GitHub private vulnerability reporting, plus a stated response target | Before G1 |
| O6 | Documentation hosting | GitHub Pages under the organization domain, after the repository is public | Before G1 |
| O7 | Keep `AGENTS.md` and `CLAUDE.md` in the public repository | Keep: they document how the project is developed; they hold no secrets | Before G1 |
| O8 | Code of conduct | Owner preference | Before G1 |
| O9 | Launch channels and timing | Owner decision; nothing is posted without approval | Before G3 |
| O10 | M6 Actions cap of 700 job-minutes | Approve | Now |

## 5. Acceptance criteria (proposed)

- Every blocking item in the [release checklist](RELEASE_CHECKLIST.md) is done, or recorded as an owner decision.
- The installation workflow passes on every listed platform from source, from the packaged crate and from the draft release binaries.
- The quick start is tested in CI.
- The documentation site builds with no broken links.
- The evaluation guide passes against the release build.
- `SECURITY.md`, the limitations page and the changelog are complete and consistent with M5 evidence.
- A full release verification run passes on the release-candidate commit, and its run IDs are recorded.
- The release candidate is presented to the owner, unpublished.
