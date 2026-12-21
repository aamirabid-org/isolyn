# M7 security maintenance: Isolyn 0.1.1 (Wasmtime 48.0.12)

<!-- description: Corrective security maintenance in M7: three Wasmtime 48.0.11 advisories, their applicability to Isolyn, the update to 48.0.12, verification, the 0.1.1 release plan and its limits. -->

**Status.** Prepared on 2026-12-21 (UTC) on branch
`m7-security-wasmtime-48.0.12`, not merged. The owner approved this work on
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
