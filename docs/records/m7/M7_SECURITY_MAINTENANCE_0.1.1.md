# M7 security maintenance: Isolyn 0.1.1 (Wasmtime 48.0.12)

<!-- description: Corrective security maintenance in M7: three Wasmtime 48.0.11 advisories, their applicability to Isolyn, the update to 48.0.12, verification, the 0.1.1 release plan and its limits. -->

**Status (2026-12-21).** 0.1.1 is published:
- the annotated tag `v0.1.1` on `73255cd`;
- the GitHub pre-release with the six verified assets;
- the crate on crates.io, published by the owner.

The published release passed verification from its public endpoints
(§11). Its provenance is bound to the tagged commit rather than the tag
(§12), and releases from 0.1.2 build from their tag (§13).

**History.** Prepared on 2026-12-21 (UTC) on branch
`m7-security-wasmtime-48.0.12`. The owner approved this work on
2026-12-21 as corrective maintenance within M7. Merging, tagging and
publication each need the owner's final approval. M8 remains unauthorized.

## 1. Trigger

On 2026-12-17 Wasmtime published three security advisories against
48.0.11, the version Isolyn 0.1.0 pins with `wasmtime = "=48.0.11"`.
RustSec added them the same day. On 2026-12-21 the `cargo-deny` and
`cargo-audit` job of the Required checks failed on PR #31 (run
50796433684), a website-only change. Until the dependency changes, every
pull request and every push to `main` fails that job.

## 2. Advisories and applicability

Each advisory's stated conditions were checked against Isolyn's source and
configuration on `main` at `d5ab965`, whose engine source is identical to
v0.1.0. No exploit was attempted, so applicability rests on that reading,
not on a test.

| Advisory | Upstream severity | Condition stated upstream | Isolyn | Basis |
|---|---|---|---|---|
| [GHSA-gcf4-4grr-pjg8](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-gcf4-4grr-pjg8), RUSTSEC-2026-0691: nested Wasm entry on an async fiber gets a fresh stack limit; a guest can abort the host | Medium | Untrusted components run on async fibers, for example with `call_async`, with `max_wasm_stack` above about half of `async_stack_size`. "Embedders using core WebAssembly only are not affected" | Not affected under the stated conditions | `src/profile.rs`: `wasm_component_model(false)`, core modules only, synchronous calls and WASI linked with `add_to_linker_sync`. Stack sizes are left at their defaults, which upstream says are not affected |
| [GHSA-pjcp-54pf-p75p](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-pjcp-54pf-p75p), RUSTSEC-2026-0692: Winch `table.copy`, `table.fill` and `table.init` desynchronise the native stack pointer; sandbox escape | High | Only the Winch compiler. "Cranelift and Pulley are not affected" | Not affected | `Cargo.toml` enables only the `cranelift` compiler feature of `wasmtime`, and `src/profile.rs` sets no compilation strategy, so Winch is not compiled in |
| [GHSA-2fwf-9c8x-wc25](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-2fwf-9c8x-wc25), RUSTSEC-2026-0693: GC on another thread misses Wasm stack roots; GC heap corruption and host panic | Low | A host function that passes its `Caller` or `Store` to another thread while the call is on the stack | Not affected under the stated conditions | The only host functions are the WASI Preview 1 synchronous bindings. The deadline thread in `src/deadline.rs` holds an `Engine` clone and calls `increment_epoch`, never a `Store`. The call hook in `src/profile.rs` runs on the executing thread. The engine also sets `wasm_gc(false)` |

The release updates anyway:
- the advisories are public and audit tools report 0.1.0 as vulnerable;
- 0.1.0's exact pin means no user can move to the fixed version with a
  lockfile change;
- the assessment above is a reading of the source, not a proof.

## 3. Change

| File | Change |
|---|---|
| `Cargo.toml` | `version` 0.1.0 to 0.1.1; `wasmtime` and `wasmtime-wasi` `=48.0.11` to `=48.0.12`. Features unchanged |
| `Cargo.lock` | 33 packages moved, all in the Wasmtime family: `wasmtime*`, `wiggle*` and `pulley*` 48.0.11 to 48.0.12, `cranelift-*` 0.135.11 to 0.135.12, and `isolyn` itself. The package count is unchanged, and no package outside that family changed |
| `.github/workflows/ci.yml` | The packaged-crate test extracts `isolyn-0.1.1.crate` |
| `CHANGELOG.md` | The 0.1.1 entry: the advisories, applicability, and the documentation changes since 0.1.0 |
| `README.md` | Installation names 0.1.1. A project-status paragraph tells users to move from 0.1.0. The README is packaged into the crate, so the 0.1.1 crate must name 0.1.1 |

**Unchanged:** the engine source, the contract and the results. Also the
v0.1.0 tag and its release assets, historical benchmarks and evidence, the
documentation pages, the website, the examples (which still run against the
published 0.1.0 until 0.1.1 is published), and every research record.

## 4. Verification

**Local (macOS ARM64, Rust 1.100.1):**
- `cargo fmt --all -- --check`: passed.
- `cargo clippy --locked --all-targets -- -D warnings`, with and without
  `--features cli`: passed.
- `cargo test --locked --features cli`: passed. On the first run, straight
  after a full rebuild, `gvisor::launcher::tests::failed_control_command_reports_bounded_stderr`
  failed once. It gives `/bin/sh` a 2-second deadline. Three further runs on
  the branch and three on unchanged `main` passed. The test does not touch
  Wasmtime, so this is recorded as an intermittent local timing failure, not
  fixed here.

**In CI on the pull request:** the Required checks, full scope:
- the standard and adversarial suites on AMD64 and ARM64;
- `cargo-deny` and `cargo-audit`;
- the minimum Rust version, the packaged-crate test and a publication dry
  run;
- the matched-echo benchmark regression.

The results are recorded in §6.

**Native gVisor verification** (`gvisor-native.yml`) runs only from `main`
by design, so it cannot run on the branch. It runs after the merge and before
any tag. The gVisor runtime does not use Wasmtime, but the binary links both,
so the run checks that the 0.1.1 binary still passes the native suite.

## 5. Release plan (each step needs the owner's approval)

1. Merge this pull request by fast-forward, after the owner reviews the
   Required checks.
2. Run the native gVisor verification on `main`.
3. Run the release artefacts workflow on `main` for the candidate binaries,
   SBOMs, notices and checksums.
4. Tag `v0.1.1`. Publish the GitHub pre-release with the notes below, and
   publish the crate. The owner publishes the crate, as for 0.1.0.
5. Verify from the public endpoints with `published.yml`, version 0.1.1.
6. A follow-up documentation pull request updates the getting-started guide,
   the examples' `isolyn = "=0.1.1"` pins and lockfiles, the website install
   commands and the README-commands job, then reruns the published
   verification.

Between steps 1 and 4 the README on `main` names a version that is not yet
on crates.io. Keep that window short.

## 6. Pull request results

**PR #32 at `7ec8ca2`:**
- [Required checks run 50799774477](https://github.com/aamirabid-org/isolyn/actions/runs/50799774477):
  every job passed. That covers the standard and adversarial suites on AMD64
  and ARM64, the minimum Rust version, the packaged 0.1.1 crate test and the
  publication dry run. `cargo-deny` reported "advisories ok, bans ok,
  licenses ok, sources ok"; `cargo-audit` scanned 207 crate dependencies
  against 1,667 advisories. Runner use: 24 x64 and 9 ARM64 minutes, billed
  0 ms.
- [Pages preview run 50801405471](https://github.com/aamirabid-org/isolyn/actions/runs/50801405471):
  the full site build passed:
  - lychee found 0 errors;
  - `check-site` reported 62 indexable pages, all in the sitemap;
  - no horizontal overflow on 40 page widths;
  - only the 8 accepted axe-core findings.

  Runner use: 2 minutes, billed 0 ms.

**Benchmark regression (matched echo):** the run was on an Intel Xeon 6975P-C
runner, with one earlier baseline run on that CPU. The ratios to the
baseline:
- warm execution: +0.9%;
- cold first run: +5.3%;
- fresh HTTP: +5.5%;
- persistent HTTP: +13.0%, in the 10–25% "investigate" band. That band
  records a notice and does not gate.

The PR #31 run (50796433684), with the unchanged 48.0.11 dependencies, ran
on an AMD EPYC 9V45 and measured a persistent HTTP ratio of 1.695. The run
here measured 1.662. With one baseline run per CPU model, the change cannot
be attributed to Wasmtime 48.0.12, nor ruled out. The update touches no HTTP
code. The figure is recorded, not claimed as a regression or as no change.

**Native gVisor verification:** not run; it runs only from `main` (§4).

## 7. Draft release notes for v0.1.1

> **Isolyn 0.1.1: security maintenance.** This release updates Wasmtime
> from 48.0.11 to 48.0.12 for three upstream advisories published on
> 2026-12-17: GHSA-gcf4-4grr-pjg8 (RUSTSEC-2026-0691), GHSA-pjcp-54pf-p75p
> (RUSTSEC-2026-0692) and GHSA-2fwf-9c8x-wc25 (RUSTSEC-2026-0693). Reading
> Isolyn's source and configuration against each advisory's stated
> conditions, Isolyn 0.1.0 is not affected by any of them:
> - Winch is not compiled in;
> - the component model is disabled and calls are synchronous;
> - no host function moves a `Store` across threads.
>
> This was not tested with an exploit. Because 0.1.0 pins
> `wasmtime = "=48.0.11"`, audit tools report it as vulnerable and a
> lockfile update cannot fix it, so **upgrade to 0.1.1**. Nothing else
> changed in the engine, the execution contract or the result format.
>
> **Affected versions:** 0.1.0, through its Wasmtime 48.0.11 dependency.
> **Fixed in:** 0.1.1.
>
> **Install:** `cargo install isolyn --version 0.1.1 --locked --features cli`,
> or `isolyn = "=0.1.1"` for the library, or the Linux AMD64 and ARM64
> archives below, with SHA-256 checksums, SBOMs and build provenance.
>
> Isolyn is an experimental pre-release. It has not been independently
> security reviewed and is not intended for hostile multi-tenant production
> use.

## 8. Research (R2)

R2 measures v0.1.0 (`e58625d`) and direct Wasmtime 48.0.11, with
lockfiles seeded from v0.1.0. Its confirmatory stage R2.5 is in progress.
This change does not touch the research workspace. Moving R2 to 48.0.12
mid-run would mix versions inside one confirmatory dataset, so R2 keeps
48.0.11 for every condition.

The advisories' conditions do not apply to R2's local, owner-built workloads
either:
- core modules only;
- Cranelift only;
- synchronous calls.

R2's records should note the advisories as a known limitation of the
measured version. Any measurement of 0.1.1 would be a separate, new
condition after R2.5, decided by the owner.

## 9. Verification after the merge (2026-12-21)

All runs below are on `main` at `73255cd`.

| Run | Result |
|---|---|
| [50803811063](https://github.com/aamirabid-org/isolyn/actions/runs/50803811063), Linux verification (push) | Every job passed, including `cargo-deny`, `cargo-audit` and the packaged 0.1.1 crate |
| [50803811015](https://github.com/aamirabid-org/isolyn/actions/runs/50803811015), Pages deploy | Deployed. `scripts/verify-live-site.py` first reported one documentation font as HTTP 503, which then answered 200 three times. The full rerun found 595 of 595 files identical and 0 failures |
| [50803859477](https://github.com/aamirabid-org/isolyn/actions/runs/50803859477), native gVisor verification | 29 tests passed, 0 failed, the same count as the v0.1.0 run 48844182966. runsc `20261207.3`, Linux 7.0 on a 4-vCPU hosted runner |
| [50805916615](https://github.com/aamirabid-org/isolyn/actions/runs/50805916615), release artefacts | Success: the 0.1.1 release candidate with build provenance (below) |

The native run's matched check printed a median of 55.954 ms through Isolyn
and 56.357 ms through `runsc` directly, over 12 fresh sandboxes each. It is
a single run on one runner. It is not compared with any other run and claims
no change in overhead.

**Release candidate** (artifact `release-candidate-0.1.1` of run
50805916615), verified locally:
- All five files match `SHA256SUMS`:
  - `isolyn-0.1.1-x86_64-unknown-linux-gnu.tar.gz`, `a8e3aeb9…58ab1`;
  - `isolyn-0.1.1-aarch64-unknown-linux-gnu.tar.gz`, `3a40faaa…c96fb`;
  - the two CycloneDX 1.5 SBOMs;
  - `THIRD_PARTY_LICENSES.txt`.

  With `SHA256SUMS` itself, that is the same six-asset set as v0.1.0.
- Each archive holds `isolyn`, `LICENSE`, `README.md`, `CHANGELOG.md`,
  `THIRD_PARTY_LICENSES.txt` and the echo example, as in 0.1.0.
- The SBOMs name `isolyn` 0.1.1, `wasmtime` and `wasmtime-wasi` 48.0.12 and
  `cranelift-codegen` 0.135.12. No component is 48.0.11. There are 192
  (x86_64) and 190 (aarch64) components.
- The workflow checked that each binary reports `isolyn 0.1.1`. The newest
  glibc symbol version required is `GLIBC_2.34`.
- `gh attestation verify` succeeded for both archives. The provenance names
  `.github/workflows/release.yml` at `refs/heads/main` in this repository,
  run 50805916615.

**Kept as recorded:**
- the intermittent local failure of
  `gvisor::launcher::tests::failed_control_command_reports_bounded_stderr`
  (§4); it passed in every CI run;
- the persistent HTTP regression notice (§6).

**Unchanged:** the v0.1.0 tag, release and assets, historical benchmarks,
and the R1 records.

**R2:** the owner directed that R2 keep its pinned 48.0.11 environment, with
no mixing of versions. The advisory assessment is documented in the research
workspace, and confirmatory execution waits for a separate research
decision.

## 10. Publication checklist (owner's gate)

Each step needs the owner's approval. The release builds came from
`73255cd`, so the tag and the crate use that commit.

1. **Tag** (annotated, as for v0.1.0):
   `git tag -a v0.1.1 73255cd -m "Isolyn 0.1.1"`, then
   `git push origin v0.1.1`.
2. **GitHub pre-release:** create it with the six assets of run 50805916615
   and the release notes in §7.
3. **crates.io** (owner, with their token): from a clean checkout of
   `v0.1.1`, run `cargo publish --locked`, then record the `.crate` SHA-256
   that crates.io serves.
4. **Verify** with `published.yml`: `version=0.1.1` and that SHA-256. Its
   crates.io install jobs take any version. Its README-commands job still
   asserts 0.1.0 and runs examples pinned to `=0.1.0`, so it fails until
   the follow-up documentation pull request in §5 step 6 lands. That
   pull request also updates the website's install commands and its
   structured data `version`, which still say 0.1.0.


## 11. Publication (2026-12-21)

Each step below was approved by the owner.

- **Before tagging:** the release candidate of run 50805916615 was
  downloaded again. It is byte-identical to the verified copy. Its
  provenance names source digest `73255cd1732299df…`, `refs/heads/main`,
  `release.yml` and run 50805916615; a check with a wrong source digest
  fails.
- **Tag:** annotated `v0.1.1` (tag object `aba7154`) on `73255cd`, pushed.
  It started no workflow.
- **GitHub pre-release:**
  [Isolyn 0.1.1](https://github.com/aamirabid-org/isolyn/releases/tag/v0.1.1).
  - The six assets were uploaded unchanged.
  - GitHub's asset digests equal `SHA256SUMS`.
  - A download from the release passed `sha256sum -c`, and its
    attestations verified.
- **crates.io:** [isolyn 0.1.1](https://crates.io/crates/isolyn/0.1.1),
  published by the owner from a clean checkout of `v0.1.1`.
  - The first two attempts were refused with HTTP 403, because the token
    lacked the `publish-update` scope. Nothing was uploaded.
  - The served `.crate` SHA-256 is
    `449cc08f3d928b96fd56feaabf7fa65c863adf7fed91a5bce08b98522d66c517`.
    It equals the local `cargo publish --dry-run --locked` package and the
    E2 lockfile checksum.
- **docs.rs:** [0.1.1 built](https://docs.rs/isolyn/0.1.1)
  (`doc_status: true`).
- **v0.1.0:** its tag, release, six asset digests and crate are unchanged.

**Published-release verification:**
[run 50825109487](https://github.com/aamirabid-org/isolyn/actions/runs/50825109487),
`published.yml` with `version=0.1.1` and the crate SHA-256 above, on the
documentation branch. All 11 jobs succeeded:
- crates.io install on Ubuntu 22.04, 24.04 and 24.04 ARM64, with the crate
  checksum;
- the library and embedding example;
- the release download on Ubuntu 22.04 and 24.04, AMD64 and ARM64, with
  checksums and provenance (§12) and the bundled example;
- the getting-started guide and the E1–E3 README commands against the crate
  and both archives.

The first run of that workflow,
[50822410209](https://github.com/aamirabid-org/isolyn/actions/runs/50822410209),
failed in its six archive jobs. The crates.io jobs passed. The cause is in
§12.

## 12. Provenance: v0.1.0 tag build and v0.1.1 main build

| | v0.1.0 | v0.1.1 |
|---|---|---|
| Release workflow run | [48845756933](https://github.com/aamirabid-org/isolyn/actions/runs/48845756933), dispatched on the tag | [50805916615](https://github.com/aamirabid-org/isolyn/actions/runs/50805916615), dispatched on `main` before the tag existed |
| Provenance source ref | `refs/tags/v0.1.0` | `refs/heads/main` |
| Provenance source digest | `e58625db42ca70c1e32530b60c5d4aa2b1941790` | `73255cd1732299df46a967616b5be947778c73f9` |
| Tag resolves to (annotated) | tag object `a53fdd4`, commit `e58625d` | tag object `aba7154`, commit `73255cd` |

**Why the two differ:**
- For 0.1.1 the owner approved the release-candidate build first and the
  tag only after verification.
- The candidate was therefore built from `main` at the commit that was
  later tagged.
- `published.yml` required the provenance ref to be `refs/tags/v$VERSION`,
  so run 50822410209 refused both 0.1.1 archives. Their checksums were
  correct.
- The published assets were not rebuilt or replaced, and no tag was
  changed.

**The fix, approved by the owner (option 1).**
`scripts/verify-release-provenance.sh`, used by both archive checks in
`published.yml`:
- resolves `vVERSION` through the GitHub API to a commit, following
  annotated tags;
- accepts an archive only with a valid attestation for its SHA-256 whose
  certificate names:
  - that exact commit (`--source-digest`);
  - this repository;
  - `.github/workflows/release.yml` of this repository as the signer;
  - the GitHub Actions OIDC issuer;
  - a GitHub-hosted runner.

Each archive job also checks that a copy of the archive with one byte
appended is refused. A commit cannot be moved the way a ref can, so this is
no weaker than the ref check it replaces.

**Local validation.** Using the published archives and `gh` 2.106.1:
- v0.1.1 resolves to `73255cd` and v0.1.0 to `e58625d`; all four archives
  verify.
- Each case below is rejected:

| Case | Result |
|---|---|
| 0.1.1 archive checked as v0.1.0 (commit `e58625d`) | Rejected: expected SourceRepositoryDigest `e58625d…`, got `73255cd…` |
| Wrong commit digest passed directly | Rejected, as above |
| Wrong repository (bundle verified offline with `--repo aamirabid-org/other` and with `cli/cli`) | Rejected: certificate identity does not match |
| Wrong repository, attestations looked up in `cli/cli` | Rejected: no attestations found |
| Tag looked up in a nonexistent repository | Rejected: HTTP 404 |
| Wrong signing workflow (`ci.yml`, `published.yml`, or another repository's `release.yml`) | Rejected: certificate identity does not match |
| Wrong OIDC issuer | Rejected |
| Modified archive (one byte appended) | Rejected: no attestation for its digest; `sha256sum -c` also fails |

The full output is in the release evidence folder (`post-release/`).

## 13. Release procedure from 0.1.2

- **Tag before build:** `release.yml` refuses any ref other than the tag
  that names the `Cargo.toml` version, before anything is built.
  [Run 50825117354](https://github.com/aamirabid-org/isolyn/actions/runs/50825117354),
  dispatched on a branch as a negative test, stopped at that step. Nothing
  was built or attested.
- **Commit-based verification:** releases keep the commit-based provenance
  check of §12.
- **Checklist:** the full sequence is in the
  [release checklist](../../project/release-checklist.md#release-procedure-from-012-tag-before-build).
- **Not yet exercised:** the guard's success path runs at the next release.
