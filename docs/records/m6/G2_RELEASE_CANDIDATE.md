# G2 report: Isolyn 0.1.0 release candidate

Prepared on 2026-12-11 for the owner's G2 decision. Nothing in this report has been published:
- the repository is private;
- no tag, GitHub release, crate, domain or announcement exists.

Every required check passed on the release candidate `46f25c5` (§4).

## 1. Release commit and tag

| Item | Proposal |
|---|---|
| Release commit | `46f25c59b1c86d749f0e577c63e3a3155b2bed65` (`46f25c5`) |
| Tag | `v0.1.0`, annotated, with the message `Isolyn 0.1.0`, on `46f25c5` |
| Version | `0.1.0` in `Cargo.toml`, `isolyn --version`, the changelog and the archive names |
| Later commits | Documentation only. They record the verification results and do not change anything the tag ships (§18). |

The candidate differs from the G1 state in these ways:
- `publish = false` is removed from `Cargo.toml`, because `cargo publish --dry-run` refuses to run while it is set. The tag must point at the commit that will be published.
  - Nothing can publish by accident (§19).
- CI runs `cargo publish --dry-run --locked` in the packaged-crate job.
- The changelog entry becomes `## 0.1.0` and summarises M1–M5.
- The README names the release archives and `cargo install`.

An earlier candidate, `9e050d2`, failed its site link check because of one wrong anchor in the evidence index. It was replaced by `46f25c5`, which changes only that anchor and one line of this report. The runs started on `9e050d2` were cancelled.

## 2. Repository visibility and settings

Applied on 2026-12-11 and read back ([M6_PLAN §8.1](M6_PLAN.md#81-applied-settings)):
- description and topics;
- Issues on; Discussions, Projects and Wiki off;
- squash and rebase merging only, with branches deleted after merge;
- the `GITHUB_TOKEN` is read-only by default;
- Dependabot alerts and security updates on.

Prepared for the moment the repository is public, in [`scripts/apply-public-settings.sh`](../../../scripts/apply-public-settings.sh):
- the `main` ruleset with seven required checks, no deletion, no force pushes, linear history and an owner bypass;
- private vulnerability reporting;
- secret scanning with push protection;
- approval of workflow runs from first-time contributors;
- GitHub Pages with Actions as the source;
- the homepage URL.

The script prints its plan by default and refuses `--apply` while the repository is private. Its dry run was tested on 2026-12-11.

Recommended, not approved:
- **A tag ruleset** blocking update and deletion of `v*` tags, so a published tag cannot be moved.
- **Required SHA pinning** for actions. The workflows already comply.

## 3. Package metadata and publication commands

`Cargo.toml` declares:
- name `isolyn`, version `0.1.0`, edition 2024;
- `rust-version = "1.95"` and the Apache-2.0 licence;
- the description, repository, readme, keywords and categories.

The `include` list ships:
- the code and its tests;
- the published API schema and examples;
- `CHANGELOG.md`, `LICENSE` and `README.md`.

The listing has 58 files. CI checks that no evidence, CI or agent files are included.

Local `cargo publish --dry-run --locked` on 2026-12-11 packaged, verified and built the crate, then stopped at "aborting upload due to dry run".

The publication commands are in §15.

- **crates.io:** the owner runs them from their own machine with their own crates.io token. The token is never given to CI or to an agent.
- **GitHub release:** created with `gh` from the verified workflow artefacts, never rebuilt locally.

## 4. Release verification on the candidate commit

Every run below is on `46f25c5`.

| Check | Run | Result |
|---|---|---|
| Linux CI, full scope (manual dispatch):<br>• standard and adversarial suites on AMD64 and ARM64;<br>• minimum Rust 1.95.0;<br>• the packaged crate built and tested, and `cargo publish --dry-run`;<br>• matched-echo regression gate;<br>• HTTP client examples and workload examples;<br>• documentation site build and link check | [48819523840](https://github.com/aamirabid-org/isolyn/actions/runs/48819523840) | Every job passed |
| Linux CI on the push (documentation scope, including the site link check) | [48819514297](https://github.com/aamirabid-org/isolyn/actions/runs/48819514297) | Passed |
| Native gVisor suite | [48819530941](https://github.com/aamirabid-org/isolyn/actions/runs/48819530941) | 17 native and 4 native service tests passed, with the cleanup and disconnect cases |
| Dependency policy: licences, advisories and sources | [48819328447](https://github.com/aamirabid-org/isolyn/actions/runs/48819328447) | Passed. It ran on `9e050d2`, whose `Cargo.toml` and `Cargo.lock` are identical to `46f25c5`. |
| Release artefacts | [48819539037](https://github.com/aamirabid-org/isolyn/actions/runs/48819539037) | Passed ([evidence](../../benchmarks/m6-release-candidate-48819539037.log)) |
| Clean-environment installation | [48821718316](https://github.com/aamirabid-org/isolyn/actions/runs/48821718316) | All 8 jobs passed ([evidence](../../benchmarks/m6-install-verification-48821718316.log)) |

The matched-echo gate compared four ratios with the M5 baseline. Every ratio was within −2.5% to +6.0% of the baseline:
- warm execution 0.993;
- cold first run 1.049;
- persistent HTTP 1.667;
- fresh HTTP 1.976.

The baseline has a single run, so the gate records these ratios and does not enforce a band, as designed in M5.

## 5. Release binaries and checksums

`release.yml` builds `x86_64-unknown-linux-gnu` and `aarch64-unknown-linux-gnu` with Rust 1.100.1, with symbols stripped. For each target it:
- checks `--version` and `--help`;
- records the glibc floor, 2.34;
- runs the bundled example from the staged archive;
- writes a reproducibly ordered archive, with fixed owners and an mtime taken from the commit.

The checksums job writes and verifies `SHA256SUMS`. For run [48819539037](https://github.com/aamirabid-org/isolyn/actions/runs/48819539037) on `46f25c5`:

```text
d4d00780559cb26bf3a6d08de950e687353f47267fa35413b9c4a95063271bd4  THIRD_PARTY_LICENSES.txt
6fc10c9d60b717b869b1d96e96f17bac0e3fa03602d4fa770669d312a33dc6e0  isolyn-0.1.0-aarch64-unknown-linux-gnu.cdx.json
5b43a2a5affb24d96b0db29cd3e46164d14f9fda86cf3a0b452ca1ba63d2364e  isolyn-0.1.0-aarch64-unknown-linux-gnu.tar.gz
e4fbd700c33b41f2a5fe06c5046d4f8615096ec19af134a607512136fc5d8517  isolyn-0.1.0-x86_64-unknown-linux-gnu.cdx.json
5d5b276a99d9cb7e86764e81066a10c55bff830b753d63de6a8082c8bcc3c999  isolyn-0.1.0-x86_64-unknown-linux-gnu.tar.gz
```

The workflow artefacts expire after 30 days. The release itself is built again from the tag in step 7 of §15, because the provenance job runs only once the repository is public.
- Those archives may have different checksums from the ones above. Their tar mtime comes from the commit, which is the same, but bit-for-bit reproducibility of the binaries between runs has not been verified.
- The checksums published with the release are the ones from the step 7 run, verified again by `install.yml` in that step.

## 6. SBOMs and third-party notices

Both are generated in `release.yml` by pinned tools:
- `cargo-about` 0.9.3;
- `cargo-cyclonedx` 0.5.10.

Each tool's SHA-256 is checked before it runs. The output is:
- one CycloneDX 1.5 SBOM per target, with the `cli` feature (192 and 190 components in the second candidate);
- one `THIRD_PARTY_LICENSES.txt`, which is also included in each archive.

Every dependency licence is compatible with Apache-2.0 distribution ([DEPENDENCIES](../../security/dependencies.md#compatibility-with-isolyns-licence)).

## 7. Build provenance

GitHub artifact attestations are not available for private repositories on the current plan. While the repository is private:
- the `provenance` job is skipped;
- the release candidate carries checksums and SBOMs only.

Once the repository is public, `release.yml` runs the provenance job on the tag. It uses `actions/attest-build-provenance` v4.2.2, pinned by commit, which attests each archive. The job alone holds `id-token: write` and `attestations: write`.

Verification after publication, by anyone:

```sh
gh attestation verify isolyn-0.1.0-x86_64-unknown-linux-gnu.tar.gz --repo aamirabid-org/isolyn
gh attestation verify isolyn-0.1.0-aarch64-unknown-linux-gnu.tar.gz --repo aamirabid-org/isolyn
```

The provenance step itself has not yet run, because it cannot run while the repository is private. Step 7 of the publication sequence runs and verifies it before the release is published.

## 8. Clean-environment installation

Run [48821718316](https://github.com/aamirabid-org/isolyn/actions/runs/48821718316) on `46f25c5` passed all 8 jobs ([evidence](../../benchmarks/m6-install-verification-48821718316.log)).

| Path | Environment | Result |
|---|---|---|
| README quick start from source, Rust 1.95.0, from clone to first result | Ubuntu 22.04 AMD64, 2 vCPU | 380 s |
| | Ubuntu 24.04 AMD64, 2 vCPU | 392 s |
| | Ubuntu 24.04 ARM64, 2 vCPU | 167 s |
| Packaged crate | Ubuntu 24.04 AMD64 | Installed and ran the example |
| Release archives from run 48819539037 | Ubuntu 22.04 and 24.04, AMD64 and ARM64 (glibc 2.35 and 2.39) | `SHA256SUMS` verified (5 files) on each runner; `isolyn 0.1.0` ran the bundled example |

The archives come from the candidate revision:
- release run 48819539037 and install run 48821718316 both report head commit `46f25c5`;
- each archive's `CHANGELOG.md`, `README.md`, `LICENSE` and example files have the same byte sizes as at `46f25c5`;
- the bundled module's digest, `66d22027…`, matches `46f25c5:docs/api/examples/echo.wasm`.

`install.yml` does not itself check that a release run comes from the same commit; that was checked as described above.

`cargo install isolyn` from crates.io can only be tested after publication. Step 11 of §15 runs it.

## 9. Documentation website

Every CI run builds the site from `docs/SUMMARY.md` with the pinned mdBook v0.5.4, and checks its links with the pinned lychee v0.24.2.

[`pages.yml`](../../../.github/workflows/pages.yml) deploys it to `https://aamirabid-org.github.io/isolyn/`:
- on pushes to `main` and on manual dispatch;
- only when the repository is public, since Pages is not available for private repositories on this plan.

Its deploy job alone holds `pages: write` and `id-token: write`. It has not run yet; step 6 of §15 runs it.

## 10. README and release notes

- **README:** final for 0.1.0. It covers:
  - the experimental status and its links;
  - who Isolyn is for, and what it is not;
  - a quick start tested in CI;
  - the install options;
  - its guarantees, each linked to the verification matrix;
  - the competitive summary, with its caveats;
  - the platform matrix.
- **Release notes:** [RELEASE_NOTES_v0.1.0.md](RELEASE_NOTES_v0.1.0.md) is the draft release body. Its evidence section is filled with the §4 run IDs.
- **Announcement text:** not written; it is a G3 item.

## 11. Practical examples

The examples in [`examples/`](../../../examples/README.md) are maintained versions of the [evaluation guide](../../guide/evaluation-guide.md):
- a CSV-to-JSON transformation that rejects malformed input;
- a prime sieve that exercises memory and time limits;
- an order-event router that decides follow-up actions;
- `embed.rs`, which embeds the library: parallel runs, cancellation, a policy rejection and capacity reporting.

They were run on the release-candidate tree on 2026-12-11 ([evidence](../../benchmarks/m6-examples-macos-arm64-c6653d9.log)), and every result matched the documentation:
- the malformed CSV failed with `row 2: expected 2 fields, found 1`;
- the cancelled run stopped after about 55 ms;
- capacity returned to 2 idle workers.

CI builds and runs them on Linux. CI also runs the HTTP clients in `docs/api/examples` (curl, Python and Node.js) against a running service.

## 12. Security disclosures and known limitations

- [SECURITY.md](../../../SECURITY.md) covers:
  - private vulnerability reporting, once the repository is public;
  - supported versions: 0.1.x;
  - best-effort targets of 7 days to acknowledge, 14 days to assess and 90 days to disclosure;
  - the security model.
- [LIMITATIONS.md](../../guide/limitations.md) has the full list. The most important limitations:
  - **No independent security review.**
  - **Wasmtime shares the host process.** Interruption is cooperative, and there is no hard limit on host memory.
  - **gVisor runs only on Linux AMD64.** It needs a prepared root worker and the pinned runsc.
  - **No interactive sessions, uploads, networking or file APIs.**

## 13. Remaining risks and deferred items

| ID | Risk or item | Status |
|---|---|---|
| K1 | **Name.** Two small projects use the name for sandboxing tools. | Owner decision A4 |
| K6 | **Intermittent ARM64 test timing.** Three races were fixed in the tests; none was in the service. | Watched in the §4 runs |
| K7 | **No provenance until the repository is public.** | Step 7 |
| K9 | **Single maintainer.** | Accepted; the targets are best effort |
| – | **No independent security review.** | Stated in the README, the release notes and `SECURITY.md` |
| – | **Dependabot security-update pull requests run the full CI** while the repository is private. | Counted in the ledger; free once the repository is public |
| P1 | **Per-execution deadline thread.** It adds about 24 µs to the median and widens the tail. | Deferred to after 0.1.0. Needs dedicated security and concurrency regression verification ([roadmap](../../project/roadmap.md#after-v010)). |
| P2 | **Compilation cache.** | After 0.1.0 |
| – | **macOS binaries and Apple signing.** | Deferred (G1) |
| – | **Discussions.** | Reconsider in M7 |

## 14. Owner decisions for G2

| ID | Decision | Recommendation |
|---|---|---|
| A1 | The initial commit's author email becomes public with the history. | Confirm, or keep the repository private |
| A2 | The commit email for future commits | GitHub noreply address |
| A3 | The Code of Conduct contact | A free, dedicated, monitored mailbox |
| A4 | Keep the name for 0.1.0 | Keep, or obtain formal clearance first |
| A5 | Authorise the sequence in §15, all of it or only part | The whole sequence, in order |
| A6 | Which commit becomes `v0.1.0` | **Decided 2026-12-11.** Neither `46f25c5` nor `b9bc404`. A final candidate is frozen after the branding assets and contacts arrive, then fully verified (§24). |
| A7 | The repository description and topics | **Decided and applied 2026-12-11** (§24) |

Details are in [M6_PLAN §9](M6_PLAN.md#9-g1-decisions-and-g2-approval-items) and [NAME_RESEARCH](../m5/NAME_RESEARCH.md#refresh-before-g2-m6-2026-12-11).

## 15. Publication sequence

Each step starts only after the previous one is verified. Steps 3, 8 and 10 cannot be fully undone (§16).

1. **Confirm the decisions.** The owner confirms A1 to A5. If A3 is approved, `CODE_OF_CONDUCT.md` gets the new contact in a documentation-only commit.
2. **Re-check the release commit.**
   - The §18 diff command prints nothing for the chosen commit (A6), and that commit's verification is green: §4 for `46f25c5`, §22 for a presentation candidate.
   - `gh api repos/aamirabid-org/isolyn/dependabot/alerts --jq 'map(select(.state=="open"))|length'` returns `0`.
3. **Make the repository public.**
   ```sh
   gh repo edit aamirabid-org/isolyn --visibility public --accept-visibility-change-consequences
   ```
4. **Apply the public settings.**
   ```sh
   scripts/apply-public-settings.sh          # review the plan
   scripts/apply-public-settings.sh --apply --domain isolyn.dev  # then read back the settings
   ```
5. **Tag the release commit.**
   ```sh
   git tag -a v0.1.0 <release-commit> -m "Isolyn 0.1.0"
   git push origin v0.1.0
   ```
6. **Deploy the documentation site** and check that `https://aamirabid-org.github.io/isolyn/` loads.
   ```sh
   gh workflow run pages.yml --ref main
   ```
7. **Build the release from the tag.** Provenance now runs.
   ```sh
   gh workflow run release.yml --ref v0.1.0
   gh run download <run> --name release-candidate-0.1.0 --dir dist
   (cd dist && sha256sum -c SHA256SUMS)
   gh attestation verify dist/isolyn-0.1.0-x86_64-unknown-linux-gnu.tar.gz --repo aamirabid-org/isolyn
   gh attestation verify dist/isolyn-0.1.0-aarch64-unknown-linux-gnu.tar.gz --repo aamirabid-org/isolyn
   gh workflow run install.yml --ref v0.1.0 -f release_run=<run>
   ```
   Every check must pass before step 8.
8. **Publish the GitHub release.** Create it as a draft, review it, then publish.
   ```sh
   gh release create v0.1.0 --verify-tag --draft --title "Isolyn 0.1.0" \
     --notes-file <final release notes> dist/*
   gh release edit v0.1.0 --draft=false
   ```
9. **Owner review.** The owner reviews the published release page and the site.
10. **Publish the crate.** The owner runs this on their own machine, from a clean checkout of the tag:
    ```sh
    git checkout v0.1.0
    cargo publish --dry-run --locked
    cargo publish --locked
    ```
11. **Verify the published crate** on a clean hosted runner with `cargo install isolyn --version 0.1.0 --locked --features cli`. The crate page must show the right README and metadata.
12. **Stop at G3.** No announcement is made.

The order runs from the most recoverable step to the least. Visibility comes first, because provenance, private vulnerability reporting and Pages all need it. The crate is published last, because it cannot be withdrawn.

## 16. Recovery and corrective releases

| Step | Can it be undone? | Recovery |
|---|---|---|
| Visibility (3) | Only partly | The repository can be made private again. Clones, forks, caches and archives made while it was public remain. Exposure of the history, including A1, is permanent. Stars and watchers are lost on the way back. |
| Settings (4) | Yes | Edit or remove them through the API |
| Tag (5) | Yes, until the release is published | Before step 8, a wrong tag is deleted (`git push origin :refs/tags/v0.1.0`) and recreated. After step 8 a tag is never moved; the fix is a new version. |
| Pages (6) | Yes | Disable Pages or redeploy. Search engines may keep cached copies. |
| GitHub release (8) | Partly | The release can be edited or deleted. Archives already downloaded remain. A wrong release is corrected with a new one, and the faulty release is marked in its notes. |
| crates.io (10) | No | crates.io keeps a published version permanently. `cargo yank --version 0.1.0` stops new projects from resolving to it, but existing lockfiles still download it, and the version number can never be reused. Deletion is possible only under crates.io's narrow conditions; check its policy at the time, and never rely on it. |

**Corrective release (0.1.1):**
1. Fix on `main` through a pull request with all required checks.
2. Bump the version to `0.1.1` and add a changelog entry.
3. Run the full §4 verification on the new commit.
4. Repeat steps 5 to 11 with the new version.

A security problem is handled through `SECURITY.md`:
- a private GitHub security advisory and the fix;
- yank the affected version once the fix is available;
- a RustSec advisory where it applies.

## 17. Actions ledger

| | Minutes |
|---|---:|
| Through G1 | 258 |
| G2 preparation and verification (11 runs, including the replaced `9e050d2` candidate) | 98 |
| **Total** | **356 of 700** (281 x64, 75 ARM64) |

Every run is in the [ledger](../../project/actions-ledger.md#m6-runs).

**The account's included minutes for December are used up.** The organisation's billing usage for December 2026, read on 2026-12-11, shows:
- 1,619 Linux minutes and 451 Linux ARM64 minutes, 2,070 in total, above the 2,000 minutes included with GitHub Free;
- a net cost of $0.

The allowance covers every repository and milestone in the month, including the M5 runs. Run [48823488041](https://github.com/aamirabid-org/isolyn/actions/runs/48823488041), on the report commit `4e31f45`, was not started. GitHub gave the reason "recent account payments have failed or your spending limit needs to be increased". The $0 budget is working as intended, and no charge was made. Consequences:
- **No private runs until the allowance resets.** It resets at the start of the next billing month, on 2027-01-01 at 00:00 UTC, and the budget stays at $0.
- **Documentation commits after `46f25c5` have no CI link check.** The site build passed locally. Their link check runs on the first push after the reset, or after the visibility change.
- **The workflow steps of §15 need runners.** These are steps 6, 7 and 11, and the step 2 check. Standard runners for public repositories are free and are expected to run after step 3. Whether GitHub still blocks them on the exhausted account has not been verified. If they are blocked, §15 waits for the reset. No spending is raised. Commits that only record this report run the documentation scope, about 1 minute each.

Standard hosted runners on public repositories do not count against the allowance, so the steps after visibility should add nothing to the cap. Billing is to be confirmed on the billing page at that time. No charges were incurred, and none are authorised.

## 18. Differences after the candidate

The commits after `46f25c5` only record verification:
- this report;
- the ledger;
- the evidence index and the two evidence logs;
- the release checklist;
- the M6 plan;
- the repository review.

They change no file the crate or the archives ship, and no workflow, script, source or test file. Before tagging, step 2 of §15 checks this with:

```sh
git diff --stat 46f25c5 main -- . ':!docs/*.md' ':!docs/benchmarks/*' ':!CODE_OF_CONDUCT.md'
```

The command must print nothing. `CODE_OF_CONDUCT.md` is excluded for the A3 contact change in step 1; it is in neither the crate nor the archives.

## 19. No accidental publication

Checked on 2026-12-11:
- **No workflow publishes anything:**
  - none runs `cargo publish` without `--dry-run`;
  - none runs `gh release` or `git tag`;
  - none pushes, or requests `contents: write` or `packages: write`.
- **No credentials.** The repository has no Actions secrets, so no crates.io token exists.
- **Read-only default token.** The default `GITHUB_TOKEN` is read-only, and workflows cannot approve pull requests.
- **Release builds only.** `release.yml` runs only on manual dispatch and uploads private workflow artefacts. Its provenance job runs only for a public repository.
- **Pages is gated.** Both jobs in `pages.yml` run only for a public repository. Once public, any push to `main` deploys the site. That is intended from step 6 onward.
- **Remote refs.** The remote holds only `main` and `evidence/d8-regression-gate-demo`. There are no releases.

## 20. Public history exposure

The [history review](../m5/REPOSITORY_REVIEW.md#addendum-for-g2-2026-12-11-at-46f25c5) covers every ref that becomes public. It includes:
- the evidence tag, which exposes demonstration commit `615a227`: 10 lines of injected sleeps, authored as `aamirabid`, with no trailer;
- the 11 commits since the G1 review.

Accepted exposures:
- the two AI co-author trailers (accepted at G1);
- the personal email on `1652c4f`, which still needs the owner's confirmation (A1).

## 21. Code of Conduct contact

Not yet confirmed. `CODE_OF_CONDUCT.md` still points to the maintainer's GitHub profile.
- The G1 condition calls for a dedicated, monitored private contact. Creating one is an external account that only the owner can set up and approve, so it is decision A3.
- The recommendation is a free, dedicated mailbox now, or forwarding addresses if the owner registers a project domain ([M6_PLAN §9](M6_PLAN.md#9-g1-decisions-and-g2-approval-items)).
- Once the owner names the address, a documentation-only commit puts it in `CODE_OF_CONDUCT.md`. That is step 1 of §15. The file is not in the crate's `include` list, so the release commit is unchanged.

## 22. Presentation phase (2026-12-11)

The core engine is frozen. `46f25c5` stays the verified candidate, and no source, test, workflow, script or `Cargo.toml` change was made.

The presentation changes on `main`:
- **README:**
  - the tagline "One interface. Multiple runtimes.";
  - a shorter introduction and a prominent experimental and security notice;
  - an architecture diagram ([`docs/assets/architecture.svg`](../../assets/architecture.svg));
  - a use-case table;
  - an install table: binaries, crates.io, source;
  - the unchanged quick start and verified comparison;
  - security limitations next to the guarantees;
  - documentation and community links.
  - The quick-start commands are exactly those that `install.yml` runs.
- **Documentation site navigation:** six groups:
  - Getting Started;
  - API and Configuration;
  - Architecture;
  - Security;
  - Performance and Benchmarks;
  - Development and Roadmap.
  - Plans, reviews, the ledger and raw evidence sit under a nested "Development records" entry. No file was moved.
- **Website plan:** [WEBSITE_PLAN.md](../../project/website-plan.md) recommends:
  - for v0.1.0, the existing mdBook site on GitHub Pages;
  - optionally in M7, a few Astro landing pages.
- **Brand assets:** [locations and specifications](../../assets/brand/README.md) for the logo, favicon and social preview. No artwork exists yet.
- **Identity:** [product identity review](../m5/NAME_RESEARCH.md#product-identity-review-2026-12-11-before-g2). It covers the similarly named sandbox projects, rechecked domains and the contact arrangements.

### Effect on the release candidate

`README.md` ships in the crate and in both archives. It is the only shipped file that changed: the packaged file list is identical, and the diff of `46f25c5` against `main`, outside documentation, is `README.md` alone. The diagram is not in the crate. On crates.io, a relative image resolves through the repository URL, so it appears once the repository is public.

| Option | What ships | Verification needed | Trade-off |
|---|---|---|---|
| **Tag `46f25c5`** | The previous README in the crate and archives; GitHub shows the new one | None beyond §4 | The crates.io page for 0.1.0 permanently shows the plainer README |
| **Tag a presentation candidate** (recommended) | The new README everywhere | Full CI, native suite, release build and install verification on that commit | Same code as `46f25c5`. It needs runners: either after the allowance resets on 2027-01-01, or on public runners after step 3 and before step 5. |

Recommended sequence for the second option:
1. Step 3 (visibility).
2. Dispatch `ci.yml`, `gvisor-native.yml`, `release.yml` and `install.yml` on the presentation commit.
3. Check that its diff from `46f25c5`, outside documentation, is only `README.md`.
4. Tag it at step 5.

**Superseded on 2026-12-11** (§24). If verification of the final candidate fails, the work stops and the blocker is reported. `46f25c5` is never published in its place without the owner's explicit decision.

### Local validation (Actions unavailable)

Run on 2026-12-11 against the presentation changes:
- `scripts/build-docs-site.py` prepared the site source.
- An offline Python check confirmed that every relative link resolves:
  - it covered all 41 chapters;
  - every link reaches a file in the summary, or a static file such as the diagram;
  - every `#fragment` matches a heading ID under mdBook's rules;
  - it found 0 errors.
  - The checker caught three deliberately broken links, including the anchor that failed `9e050d2`.
- The SVG parses as XML, and it was rendered and inspected.
- `cargo package --list` is unchanged.

The mdBook HTML build and lychee were not run on this host, because downloaded tool binaries are not run here. They run in CI on the next push once runners are available.

### Proposed repository description and topics (A7)

| | Current (applied at G1) | Proposed |
|---|---|---|
| Description | Run operator-registered workloads with explicit limits: WASI modules on Wasmtime, or static Linux binaries in a fresh gVisor sandbox per execution. Experimental. | One interface. Multiple runtimes. Run operator-pinned workloads with explicit limits: WASI modules on Wasmtime, or static Linux binaries in a fresh gVisor sandbox per execution. Rust library, CLI and HTTP service. Experimental. |
| Topics | `sandbox`, `webassembly`, `wasi`, `wasmtime`, `gvisor`, `isolation`, `rust`, `execution-engine` | Add `rust-library`, `cli` and `wasm`; keep the rest |
| Website | Not set | The Pages URL, or `https://isolyn.dev` if registered |

The `Cargo.toml` description is unchanged, because it is part of the candidate.

## 23. Final G2 checklist

| # | Item | State |
|---|---|---|
| 1 | Candidate verified: CI, native, dependency policy, release and installation | Done for `46f25c5` (§4) |
| 2 | Choice of tag commit | Owner decision A6 |
| 3 | No accidental publication paths | Done (§19) |
| 4 | Public history exposure reviewed, including the evidence tag | Done (§20); A1 open |
| 5 | Name, package and domain findings | Done (§22, NAME_RESEARCH); A4 open |
| 6 | Code of Conduct private contact | Open: A3. The address must exist and be tested before it goes into `CODE_OF_CONDUCT.md`. |
| 7 | Commit email for future commits | Open: A2 |
| 8 | Repository description and topics | Open: A7 |
| 9 | Actions runners available for steps 6, 7 and 11 | Blocked while private until 2027-01-01; expected after step 3 (§17) |
| 10 | Public settings script ready | Done (§2) |
| 11 | Release notes | Draft ready; final run IDs are added at step 7 |
| 12 | Announcement | Not prepared; G3 |

## 24. Path to the final release candidate

### Decisions recorded on 2026-12-11 (presentation acceptance)

- **Presentation.** `b9bc404` is approved. It is not the release revision.
- **Website.** mdBook on GitHub Pages for v0.1.0. No Astro, separate repository, frontend dependencies or new hosting. A product landing site is deferred to M7. The custom domain is prepared ([WEBSITE_PLAN](../../project/website-plan.md#custom-domain-isolyndev)), pending the owner's registration.
- **Name.** Isolyn is retained provisionally. The direct database searches are recorded in [NAME_RESEARCH](../m5/NAME_RESEARCH.md#direct-trademark-database-searches-2026-12-11):
  - the US ISOLYN registration (supplements) was cancelled in 2019;
  - ISOLYNX is a live class 9 registration (data-acquisition hardware);
  - EU, UK and Madrid could not be queried from here.
- **Description and topics,** applied and read back on 2026-12-11:
  - description: "A lightweight, policy-driven execution engine for short-lived WebAssembly and isolated Linux workloads.";
  - topics: `cli`, `execution-engine`, `gvisor`, `isolation`, `rust`, `rust-library`, `sandbox`, `wasi`, `wasm`, `wasmtime`, `webassembly`.
- **Tagline.** "One interface. Multiple runtimes."
- **Commit email (A2).** Set to `25232763+aamirabid@users.noreply.github.com` in this repository's Git configuration. The global configuration is unchanged. Commits from here on use it.
- **Engine.** No further engine development.

### Owner inputs still needed

| Input | Owner decision | Where it goes |
|---|---|---|
| Logo (light and dark), favicon, social preview | Owner supplies | [Brand assets](../../assets/brand/README.md) |
| Code of Conduct contact; optional security fallback address | A3 | `CODE_OF_CONDUCT.md`, `SECURITY.md` |
| Domain registration (optional) | Owner | `apply-public-settings.sh --domain` |
| Personal email exposure in history | A1 | Confirmation only |
| Name acceptance after the direct searches | A4 | Confirmation only |
| Repository visibility | A5 | Step 3 of §15 |

### Freezing the final candidate

1. **Consolidate on `main`, in one documentation-only commit:**
   - the brand assets;
   - the README logo header;
   - the favicon;
   - the contacts.

   Optionally, align the `Cargo.toml` description with the new repository description. That is package metadata, not engine code, and it is the only non-documentation change allowed.
2. **Check the scope against `46f25c5`:**
   ```sh
   git diff --stat 46f25c5 <final> -- . ':!docs/*' ':!README.md' ':!CODE_OF_CONDUCT.md' ':!SECURITY.md' ':!SUPPORT.md' ':!BRAND_LICENSE.md' ':!Cargo.toml' ':!scripts/build-docs-site.py' ':!scripts/apply-public-settings.sh'
   git diff 46f25c5 <final> -- Cargo.toml Cargo.lock
   ```
   - The first command must print nothing.
   - The second may show only the `description` and `homepage` lines of `Cargo.toml`.
   - `scripts/build-docs-site.py` may only gain the rewriting of HTML `src` and `srcset` paths (§25).
   - `scripts/apply-public-settings.sh` may only carry its `--domain` option, from `b1f08f9`.
3. **Record the final commit** as the release candidate in this report.
4. **Verify it fully once runners are available,** on public runners after step 3 of §15 or after the 2027-01-01 reset:
   - Linux CI on AMD64 and ARM64;
   - the native gVisor suite;
   - the dependency policy;
   - the release build;
   - clean-environment installation;
   - the documentation site build and link check.
5. **If any check fails, stop.** Report the blocker. Do not publish `46f25c5`, `b9bc404` or any other earlier commit in its place.
6. **Present the results to the owner.** Publication then follows §15, from step 4, with the verified final commit as the tag target, and only with the owner's explicit G2 publication authorisation.

Until then:
- the repository stays private;
- there are no tags, releases, packages, Pages deployment, domains or announcements.

## 25. Final consolidation

Prepared from the owner's branding package. After the owner's G2 authorisation on 2026-12-11, it was committed as the single final consolidation commit, and that commit is the frozen release candidate. Its SHA, and the verification on it, are recorded in the [M6 acceptance record](M6_PLAN.md). `b1f08f9` and `46f25c5` are unchanged.

### Asset audit

| Check | Result |
|---|---|
| Inventory | Logo light and dark (SVG, and 1000 × 320 PNG). Icon light and dark (SVG, and 512 × 512 PNG). Favicon (64 × 64 SVG and PNG; ICO with 16, 32, 48 and 64 px images). Social preview (1280 × 640 SVG, and an opaque RGB PNG of 46 KB). |
| SVG safety | Each SVG was read in full. None has a script, external reference, embedded raster, `<metadata>` or comment. They use only paths, rectangles and groups, and the text is converted to outlines. |
| Raster metadata | No `tEXt`, `iTXt`, `zTXt`, `eXIf`, `tIME` or `iCCP` chunks, so no generator attribution. Each PNG has only a `bKGD` background hint, which is harmless. |
| Transparency | Logos and icons have transparent backgrounds and corners. The favicon is a navy tile with rounded, transparent corners. The social preview is opaque. |
| Rendering | All SVGs were rendered on white and on GitHub's dark background (`#0D1117`): logos at 160, 80 and 40 px high, icons at 160, 48 and 24 px, and the favicon at 64, 32 and 16 px. Each variant is clear on its intended background. A variant on the wrong background nearly disappears, so switching between light and dark is required. |
| Favicon readability | Recognisable at 16 px as a layered hexagon on navy. The `</>` detail shows from 32 px. On a dark tab the navy tile has little contrast (1.06:1), but the teal and white mark inside it stays visible. |
| Contrast | The wordmark is 17.9:1 on white and 18.1:1 on GitHub's dark background. Teal on navy is 7.2:1. The decorative teal frame on white is 2.5:1. |
| Social preview | The logo, the tagline "One interface. Multiple runtimes." and `isolyn.dev` sit inside the central 1200 × 600 px safe area. The file is under 1 MB. |
| Third-party terms | The wordmark letterforms come from Inter (SIL Open Font License 1.1), as outlines. No font software is included, so the licence imposes no notice requirement; a courtesy acknowledgement is in `BRAND_LICENSE.md`. No other third-party material was found. |

### File changes

| File | Change |
|---|---|
| `docs/assets/brand/` | Added the logos, icons, `favicon.ico` and the social preview, byte-identical to the supplied files. The README becomes the brand guide: palette, files, usage, provenance. |
| `docs/theme/favicon.svg`, `favicon.png` | Added. mdBook serves them as the site favicon. |
| `BRAND_LICENSE.md` (new) | Brand licence, revised on 2026-12-11. It covers:<ul><li>explicitly, no limit on Apache-2.0 rights, on required notices, or on accurate "based on Isolyn" attribution by forks;</li><li>permissive use of the unmodified assets to refer to the project;</li><li>protection against confusing branding and false endorsement;</li><li>rights reserved only to the extent legally held, with no claim of trademark registration, legal clearance or exclusive authorship;</li><li>the Inter notice.</li></ul> |
| `docs/assets/brand/logo-tile.svg` (new) | A neutral fallback: the unchanged light logo on an approved off-white (`#F8FAFC`) rounded tile. Rendered and legible on white and on GitHub's dark background. |
| `README.md` | The logo header: `<picture>` with a dark source and a light source, and the tile as the `<img>` fallback for renderers that ignore `<source>`; the tagline; links to isolyn.dev, releases, crates.io and security; the licence line names the brand licence. |
| `SECURITY.md` | `security@isolyn.dev` as the fallback, with private vulnerability reporting still primary. The pre-release "no release yet" sentence is replaced. |
| `CODE_OF_CONDUCT.md` | The enforcement contact becomes `conduct@isolyn.dev`. |
| `SUPPORT.md` | GitHub Issues first, then `support@isolyn.dev`. Security and conduct link to their policy files and give no address in `SUPPORT.md`. `hello@` covers general and brand questions, and `aamir@` the maintainer. |
| `Cargo.toml` | `description` aligned with the approved repository description; `homepage = "https://isolyn.dev"`. No dependency change, and `Cargo.lock` is unchanged. |
| `scripts/build-docs-site.py` | Also rewrites relative `src` and `srcset` paths in HTML, so the README logo resolves on the site. |
| Documentation records | This section, the website plan and the M6 plan. |

`isolyn-brand/`, the owner's source copy of the package, stays untracked and is not part of the commit.

### Local validation

- **Site links:** the site source built, and the offline link check passed for all 41 chapters. The check now also covers HTML `src` and `srcset` attributes. It flagged an injected, unrewritten logo path.
- **Package:** `cargo publish --dry-run --locked` packaged and verified the crate with the new metadata.
- **Brand assets:** none is in the crate, whose `include` list is unchanged. On crates.io the README logo loads from the repository once it is public.
- **Not run on this host:** the mdBook HTML build and lychee. They run in CI on the final candidate.

### Third-party notices

- **Dependency notices.** None of the 193 crates in the shipped dependency graph (`cli` feature, Linux) has a `NOTICE` file, so Apache-2.0 §4(d) adds nothing to reproduce. `release.yml` generates `THIRD_PARTY_LICENSES.txt`, which carries every dependency's licence text, and puts it in each archive.
- **The Inter acknowledgement** stays in `BRAND_LICENSE.md`.
- **Nothing is removed.** No existing notice is removed or changed.

### Final scope review against `46f25c5`

| Paths | Files | Nature |
|---|---:|---|
| `docs/*.md`, `docs/benchmarks/*` | 11 | Records, evidence and plans, from `4e31f45` to `b1f08f9` and this batch |
| `docs/assets/*`, `docs/theme/*` | 16 | The architecture diagram, the brand assets with their guide, and the favicons |
| `README.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, `SUPPORT.md`, `BRAND_LICENSE.md` | 5 | Presentation, contacts and the brand licence. `README.md` is the only one shipped in the crate and the archives. |
| `Cargo.toml` | 1 | **Package metadata only:** `description` changed and `homepage = "https://isolyn.dev"` added. No dependency, feature, version or `include` change; `Cargo.lock` is unchanged. This changes the crates.io page. |
| `scripts/build-docs-site.py` | 1 | **Documentation tooling only:** also rewrites relative HTML `src` and `srcset` paths, so the README logo resolves on the site. It does not run in the engine or in its tests. |
| `scripts/apply-public-settings.sh` | 1 | **Repository settings tooling only,** from `b1f08f9`: the `--domain` option for the Pages custom domain. |
| `src/`, `tests/`, `benches/`, `examples/`, `.github/`, `Cargo.lock`, `deny.toml` | 0 | Unchanged |

In total 35 paths differ from `46f25c5`. The untracked source folder `isolyn-brand/` is excluded. The release verification on the final candidate re-runs the packaged-crate checks for the metadata change, and the documentation site build and link check for the script change.

### Owner decisions (resolved at G2 authorisation)

| # | Item | Resolution on 2026-12-11 |
|---|---|---|
| 1 | Delivery tests for the five addresses | Confirmed by the owner. The owner monitors security and conduct reports. Cloudflare Email Routing forwards inbound mail only; no authenticated outbound mail from the domain is configured. |
| 2 | `BRAND_LICENSE.md` terms | Approved. The assets are distributed under the brand licence without asserting unverified ownership or exclusive authorship. |
| 3 | A1: exposure of the personal email in the history | Accepted by the owner |
| 4 | Final authorisation | G2 authorised: consolidation, freeze, public visibility, verification and a draft release |
| 5 | Runners for verification | Public runners after the visibility change |

### Known presentation limits

- **Logo switching** follows the operating system's colour scheme, not mdBook's theme picker. A reader who sets a dark mdBook theme on a light system sees the light logo on a dark page.
- **Renderers without `<source>` support,** possibly including crates.io, show the neutral tile. It is legible on light and dark pages. How crates.io actually renders it can only be checked after publication.
- **The Pages domain** (§15, step 4) is set with `scripts/apply-public-settings.sh --apply --domain isolyn.dev`. The website DNS records are added DNS-only at that time.
