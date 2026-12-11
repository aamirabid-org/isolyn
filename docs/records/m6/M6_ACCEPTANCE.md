# M6 acceptance: experimental v0.1.0

M6 closed on 2026-12-12, after Isolyn 0.1.0 was published on GitHub and crates.io and both channels were verified from their public endpoints.

This report covers:
- the verification of the frozen release revision;
- the release itself;
- the distribution checks;
- the repository settings;
- costs and outstanding items.

Announcements are not part of M6. They stay on hold until the owner approves them at gate L4 of M7, which replaces M6's G3.

## 1. Release identity

| Item | Value |
|---|---|
| Version | 0.1.0, experimental |
| Release revision | `e58625db42ca70c1e32530b60c5d4aa2b1941790`, frozen on 2026-12-11 and never modified |
| Tag | `v0.1.0`, annotated (tag object `a53fdd486154a056fe6bbadcc2d3679835d7fedc`), pointing to the release revision; never moved |
| GitHub release | <https://github.com/aamirabid-org/isolyn/releases/tag/v0.1.0>, published as a pre-release on 2026-12-11 at 19:31:51 UTC |
| crates.io | <https://crates.io/crates/isolyn/0.1.0>, published by the owner on 2026-12-11 at 19:34:12 UTC |
| API documentation | <https://docs.rs/isolyn/0.1.0>, built by docs.rs |
| Website | <https://isolyn.dev>, the documentation site on GitHub Pages |
| Repository | <https://github.com/aamirabid-org/isolyn>, public since 2026-12-11 |

Commits after the release revision are post-release records only:
- `c509096` adds the published-release verification workflow;
- the commit that adds this report.

Neither changes the engine, the package contents or the release files.

## 2. Mandatory verification of the release revision

Every run below ran on `e58625d`, on GitHub-hosted public runners, at 0 billable minutes.

| Check | Run | Result |
|---|---|---|
| Linux CI, full scope:<br>• standard and adversarial suites on AMD64 and ARM64;<br>• minimum Rust 1.95;<br>• packaged crate and `cargo publish --dry-run`;<br>• matched-echo benchmark and regression gate;<br>• HTTP client examples and workload examples | [48843753880](https://github.com/aamirabid-org/isolyn/actions/runs/48843753880) | All 7 jobs passed |
| Native gVisor suite:<br>• cancellation during startup, during cgroup creation and while running;<br>• cleanup and cgroup-removal fault injection, with the worker retired and capacity kept charged;<br>• memory and OOM recovery, PID cap, CPU throttling;<br>• filesystem and endpoint denial, credential isolation, peer separation;<br>• runtime release integrity | [48844182966](https://github.com/aamirabid-org/isolyn/actions/runs/48844182966) | 17 native and 4 native HTTP service tests passed, with both native benchmarks ([evidence](../../benchmarks/m6-native-public-48844182966.log)) |
| Dependency policy (`cargo-deny`, `cargo-audit`) | [48844189844](https://github.com/aamirabid-org/isolyn/actions/runs/48844189844) | Passed |
| Documentation site build, lychee link check and deployment | [48844195296](https://github.com/aamirabid-org/isolyn/actions/runs/48844195296) | Passed |
| Push-triggered runs, re-run once the repository was public | Linux [48843640526](https://github.com/aamirabid-org/isolyn/actions/runs/48843640526), dependencies [48843640540](https://github.com/aamirabid-org/isolyn/actions/runs/48843640540) | Passed on attempt 2. Attempt 1 was refused by GitHub billing before any job started (§8). |

Every required status check on `main` has its latest result as success for `e58625d`:
- Change scope;
- standard and adversarial, each on AMD64 and ARM64;
- minimum Rust and packaged crate;
- matched echo.

The push-triggered documentation run [48843640641](https://github.com/aamirabid-org/isolyn/actions/runs/48843640641) is skipped on both attempts. That workflow only runs when the repository is public, and a re-run reuses the original push event, which recorded the repository as private. The dispatched run 48844195296 above covers the same commit.

### Public-runner performance baseline

The first runs after the repository became public used a 4 vCPU AMD EPYC 9V74 runner. Earlier private-runner figures come from 2 vCPU runners and are not directly comparable. The regression gate found no baseline for this CPU model, so it recorded ratios without comparing them:

| Metric | Isolyn compared with direct use of the same runtime |
|---|---|
| WASI echo, warm execution, p50 | 122.3 µs and 121.9 µs (Wasmtime) |
| WASI echo, HTTP persistent connection, p50 | 259.0 µs; library 145.5 µs |
| Static Linux echo, fresh gVisor sandbox, median of 12 | 88.8 ms and 87.3 ms (runsc) |

These compare Isolyn with the runtime it wraps. They are not a comparison with other isolation tools. [Evidence](../../benchmarks/m6-public-baseline-48843753880.log)

## 3. Release artefacts

Built from the tag by [48845756933](https://github.com/aamirabid-org/isolyn/actions/runs/48845756933) (Release artefacts, on `refs/tags/v0.1.0`, head `e58625d`). [Evidence](../../benchmarks/m6-release-48845756933.log)

| File | SHA-256 |
|---|---|
| `isolyn-0.1.0-x86_64-unknown-linux-gnu.tar.gz` | `92ca3277e886fb88bb0cf6ce21ccb93b3be6d8805f0e763412c870ac64a5257c` |
| `isolyn-0.1.0-aarch64-unknown-linux-gnu.tar.gz` | `da3e60f15c4b7588d42e595e1e9bea9e8901b5dc2a4293222ec1e9cd9fc12852` |
| `isolyn-0.1.0-x86_64-unknown-linux-gnu.cdx.json` | `115bbc3792db1665ed3896ecf98194b053d82cc95ec457880d6738e362d5936c` |
| `isolyn-0.1.0-aarch64-unknown-linux-gnu.cdx.json` | `a05cb713ed09f3537a5eea612db3bfd5ce9a5ed6b6d3014605a3972a1a2d15d2` |
| `THIRD_PARTY_LICENSES.txt` | `d4d00780559cb26bf3a6d08de950e687353f47267fa35413b9c4a95063271bd4` |
| `SHA256SUMS` | `7d38e401cc2300e775db57584fce8b556df666b41f40b41556553b8466fc5b29` |

- **Checksums:** all five files verified against `SHA256SUMS`:
  - in the release run;
  - after a local download of the workflow artifacts;
  - after an anonymous download from the public release URLs;
  - on each of the four install-matrix runners.
- **Release assets:** the digests GitHub reports for the release's assets match the table.
- **SBOMs:** CycloneDX 1.5, 192 components (AMD64) and 190 (ARM64), with `isolyn 0.1.0` as the root component.
- **Build provenance:** GitHub artifact attestation for the two archives ([attestation 79961956](https://github.com/aamirabid-org/isolyn/attestations/79961956), [Rekor log index 4350585641](https://search.sigstore.dev?logIndex=4350585641)).
  - `gh attestation verify` passes for both archives downloaded from the public release.
  - The verified certificate names source digest `e58625d`, ref `refs/tags/v0.1.0` and `release.yml`.
  - The SBOMs, notices and `SHA256SUMS` are covered by the checksums, not by their own attestation. The release notes say so.
- **Archive contents:** nine entries per archive, owned by 0/0:
  - the binary, mode 0755;
  - `CHANGELOG.md`, `LICENSE`, `README.md`, `THIRD_PARTY_LICENSES.txt`, `examples/echo.wasm` and `examples/isolyn.toml`, mode 0644;
  - two directories.
  - Nothing unintended is included.
- **Binaries:** dynamically linked against glibc, requiring at most `GLIBC_2.34`.

## 4. Installation and distribution verification

| Channel | Run | Result |
|---|---|---|
| Install matrix on the tag:<br>• README quick start on Ubuntu 22.04, 24.04 and 24.04 ARM64 with Rust 1.95.0;<br>• packaged crate;<br>• release archives from run 48845756933 on Ubuntu 22.04 and 24.04, AMD64 and ARM64 | [48846694220](https://github.com/aamirabid-org/isolyn/actions/runs/48846694220) | 8 of 8 passed ([evidence](../../benchmarks/m6-install-verification-48846694220.log)) |
| Published channels only:<br>• `cargo install isolyn --version 0.1.0 --locked --features cli` from crates.io on Ubuntu 22.04, 24.04 and 24.04 ARM64, with the downloaded `.crate` checked against the expected SHA-256 and the packaged CLI, curl, Python and Node.js examples run against `isolyn serve`;<br>• a new project depending on `isolyn = "=0.1.0"` running the packaged embedding example;<br>• archives downloaded from the public release URLs on four runners, with checksum and attestation verified | [48861601019](https://github.com/aamirabid-org/isolyn/actions/runs/48861601019) | 8 of 8 passed ([evidence](../../benchmarks/m6-published-verification-48861601019.log)) |

### The published crate

| Check | Result |
|---|---|
| Registry checksum (crates.io API) | `09e6b0d3cb66588346c5807ddee62ddc305029c678cffaffeb441d1650d9eb1f`, identical to the crate packaged from a clean clone of `v0.1.0` |
| Owner's independent check | On macOS ARM64 with Rust and Cargo 1.100.1, from a clean checkout of `e58625d`: `cargo publish --dry-run --locked` passed with 58 files and the same SHA-256. After publication, `cargo info isolyn@0.1.0 --registry crates-io` downloaded the 133.9 KiB package. |
| Metadata | Licence Apache-2.0, `rust-version` 1.95, homepage `https://isolyn.dev`, repository and description as committed; not yanked |
| README rendering | crates.io renders the `<picture>` header with the light and dark logos and the neutral tile fallback. All four images (three logo variants and the architecture diagram) load, and every other link resolves. crates.io resolves relative links against `HEAD` on GitHub, which is `main`, not the tag. M7 accounts for this when moving documents. |
| docs.rs | Build status `true`; <https://docs.rs/isolyn/0.1.0/isolyn/> returns 200 |

## 5. Website

- `https://isolyn.dev` serves the documentation site from GitHub Pages, with HTTPS enforced.
- **Certificate:** issued by Let's Encrypt on 2026-12-11, valid until 2027-03-11, covering `isolyn.dev` and `www.isolyn.dev`. It was issued about 75 minutes after the DNS records resolved, with no DNS changes or domain resets in between.
- **Redirects:** `http://` → `https://`; `www` → apex; `https://aamirabid-org.github.io/isolyn/` → `https://isolyn.dev/`.
- **Crawl over HTTPS:**
  - 44 pages and 204 URLs;
  - no `http://` subresources (no mixed content);
  - logos and favicons served with the right content types;
  - a missing page returns 404;
  - the mobile viewport is set.
- **Website DNS** (records added by the owner, DNS only):
  - four A records and four AAAA records for GitHub Pages;
  - `www` CNAME to `aamirabid-org.github.io`.
  - Email routing, SPF, DKIM, DMARC, DNSSEC and the GitHub verification TXT record were left unchanged.
- **Known issue, accepted for M7:** two folder links (`/adr` and `/api/examples`, from three source links) return 404 on the site, because GitHub Pages has no folder index pages. Installation, the quick start and security reporting are not affected.

## 6. Repository settings

Applied with `scripts/apply-public-settings.sh --apply --domain isolyn.dev` after the visibility change, and read back:

| Setting | State |
|---|---|
| Visibility | Public |
| Ruleset `main` (id 29304989) | Active on the default branch:<br>• blocks deletion and non-fast-forward pushes;<br>• requires linear history;<br>• requires the seven status checks in §2.<br>Administrators can bypass it. Post-release changes are not pushed past it: each lands through a pull request whose required checks pass on the exact commit before `main` is fast-forwarded to it (PR #1 for `c509096`). |
| Private vulnerability reporting | Enabled |
| Secret scanning and push protection | Enabled |
| Dependabot security updates | Enabled |
| Actions | Default token read-only; workflows cannot approve pull requests; approval required for first-time contributors' workflows |
| Pages | Built by workflow, custom domain `isolyn.dev`, HTTPS enforced |
| Description, topics, homepage | As approved; homepage `https://isolyn.dev/` |
| Social preview | Uploaded by the owner; byte-identical to `docs/assets/brand/social-preview.png` |

## 7. Acceptance criteria

| Criterion ([M6 plan §5](M6_PLAN.md#5-acceptance-criteria), G2 authorisation) | Result |
|---|---|
| Release checklist blocking items done or decided | Done; owner decisions recorded in the [G2 report](G2_RELEASE_CANDIDATE.md#25-final-consolidation) |
| Installation passes from source, packaged crate and release binaries | Done on the tag (§4), and again from the published channels |
| Quick start tested in CI | Done (§4) |
| Documentation site builds with no broken links | Built and link-checked in CI. Two folder links 404 on the live site; accepted for M7 (§5). |
| Evaluation guide passes against the release build | The maintained examples ran in CI on the release revision and, from the published crate, in §4 |
| `SECURITY.md`, limitations and changelog complete and consistent | Done; the release notes were qualified at owner review (runtime-specific limits, cleanup wording) |
| Full release verification on the release revision, run IDs recorded | Done (§2, §3) |
| Release published only after owner approval | Draft reviewed and approved; published as a pre-release after HTTPS verification |
| Checksums, SBOMs, provenance, install matrix | Done (§3, §4) |
| crates.io publication by the owner, verified afterwards | Done (§4) |
| Website on the custom domain with HTTPS | Done (§5) |
| Repository public with the approved settings | Done (§6) |
| No production-readiness or unsupported claims; announcements held | Release notes carry the experimental notice and qualified figures. Nothing has been announced. |

## 8. Costs and Actions usage

- **Actions:** private runs used 356 of the 700-minute M6 cap at $0. The account's December allowance was exhausted, so later private runs were refused before starting, at $0.
- **Public runners:** every run after the repository became public reported 0 billable minutes. Their runner time is recorded in the [ledger](../../project/actions-ledger.md) for traceability.
- **Infrastructure:** no paid service was added. The domain is the owner's existing registration.
- **Net cost of M6 to the project: $0.**

## 9. Limitations, deferred work and outstanding items

- **The release is experimental.** It has not been independently security reviewed and is not intended for hostile multi-tenant production use. The [limitations](../../guide/limitations.md) page still applies in full.
- **Name:** the name is retained with the documented trademark limitations ([name check](../m5/NAME_RESEARCH.md)).
- **Deferred engineering (ROADMAP):**
  - P1 persistent Wasmtime deadline timer;
  - P2 compilation cache;
  - macOS binaries.
- **Accepted for M7:**
  - the two folder links that return 404 on the site;
  - documentation restructuring that keeps every public URL working.
- **Historical failed checks:** the private push runs on `b9bc404` and `b1f08f9` show as failed, because GitHub billing refused them before any job started. Those commits are not release revisions; the history is kept as it is.
- **Provenance coverage:** attestations cover the two archives; the other release files are covered by `SHA256SUMS`.
- **The public-runner regression baseline** holds one run, so the gate records ratios only on that CPU model until more runs exist.

## 10. Verdict

All M6 acceptance criteria are met with recorded evidence. M6 is closed.

Next:
- **M7:** the plan (revision 2) was approved as the planning baseline on 2026-12-12. Implementation waits for the owner's final L0 authorisation.
- **Announcements:** remain on hold until gate L4.
- **M8:** needs its own authorisation.
