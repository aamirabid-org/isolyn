# Dependencies and supply chain

This records what Isolyn depends on, the policy those dependencies are checked
against, and the review behind each exception. The policy itself is
[`deny.toml`](../../deny.toml); [`.github/workflows/deps.yml`](../../.github/workflows/deps.yml)
enforces it.

## Checks

`deps.yml` runs whenever `Cargo.toml`, `Cargo.lock`, `deny.toml` or the workflow
changes, every Monday at 06:17 UTC, and on demand. It installs two pinned tools,
verifies them by SHA-256 before running them, and records the advisory-database
commit each one used in the `dependency-policy-<run>` artifact.

| Tool | Version | Release asset SHA-256 |
| --- | --- | --- |
| cargo-deny | 0.22.3, `x86_64-unknown-linux-musl` | `f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c` |
| cargo-audit | 0.23.0, `x86_64-unknown-linux-musl` | `4f01c74ed84b2dffd0b1d37012a62cdf2a92c96e25bdf8eec7fcc0d4d3eb7811` |

`cargo deny --locked check` fails on:

- any RustSec advisory, including unmaintained and yanked crates;
- a license outside the allow list;
- a wildcard version requirement;
- a source other than crates.io.

`cargo audit --deny warnings` checks the same lock file against the RustSec
database independently. No advisory is ignored. Ignoring one requires a
reachability analysis recorded below and a named entry in `deny.toml`.

Duplicate versions are reported but do not fail the check, for the reasons
below.

## Resolved graph

The figures are from `Cargo.lock` at the commit that added this file, with
every feature enabled. There are 206 third-party packages, all from crates.io,
and no git or path dependencies.

Isolyn's direct dependencies:

| Crate | Purpose | Features |
| --- | --- | --- |
| wasmtime 48.0.11, wasmtime-wasi 48.0.11 | WebAssembly runtime, pinned exactly | always |
| sha2 | artifact digests | always |
| tokio | cancellation and deadlines; the service runtime with `cli` | always, more features with `cli` |
| libc, tempfile 3.27.0 (exact), serde_json | gVisor launcher and bundle | Unix targets |
| hyper, hyper-util | loopback HTTP service | `cli` |
| serde, serde_json, toml, base64 | configuration and wire format | `cli` |
| wat | test fixtures | dev only |

### Licenses

Every license expression in the graph is satisfiable from the allow list:
Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-3-Clause, MIT, Unicode-3.0 and
Zlib. Packages whose license is not plain MIT or Apache-2.0:

| Package | License | Resolution |
| --- | --- | --- |
| encoding_rs 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | BSD-3-Clause allowed; attribution required on redistribution |
| foldhash 0.2.0 | Zlib | allowed |
| 18 ICU4X and unicode packages | Unicode-3.0 | allowed |
| memchr, termcolor, winapi-util | Unlicense OR MIT | MIT chosen |
| mach2 0.6.0 | BSD-2-Clause OR MIT OR Apache-2.0 | MIT or Apache-2.0 chosen |
| r-efi 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | MIT or Apache-2.0 chosen; LGPL is not allowed |

A binary distribution must carry the notices required by BSD-3-Clause, Zlib
and Unicode-3.0. Generating them is on the release checklist.

<a id="compatibility-with-isolyns-licence"></a>

### Compatibility with Isolyn's license

Reviewed on 2026-12-11 at `373b6ee` for M6:
- **Isolyn's license.** Isolyn is licensed under Apache-2.0. `LICENSE` matches the text published at
  apache.org once whitespace is normalized.
- **The graph.** It is unchanged since the table above: 206 crates.io packages, all of
  them licensed permissively.
- **Compatibility.** Every license on the allow list can be combined with Apache-2.0
  in source or binary form:
  - none is copyleft;
  - the only copyleft option in the graph, LGPL-2.1-or-later for r-efi, is one
    alternative of a disjunction and is not chosen.
- **Obligations.**
  - The source crate ships no third-party code, so it carries only Isolyn's own license.
  - Release binaries statically link the dependencies. They must ship the
    third-party license texts and copyright notices, and the release workflow generates
    them (BSD-3-Clause for encoding_rs, Zlib for foldhash, Unicode-3.0 for the
    ICU4X packages, MIT and Apache-2.0 for the rest).
- **runsc.** gVisor is Apache-2.0, but Isolyn never redistributes runsc: operators install
  the pinned release themselves.

cargo-deny enforces the allow list on every dependency change and weekly, so a
new license fails CI until it is reviewed.

The first release candidate ([run 48802212076](../benchmarks/m6-release-candidate-48802212076.log)) generated the notices with cargo-about 0.9.3 and `--fail`, so every crate's license was resolved. Two points from that run:
- **The LLVM exception.** cargo-about lists the Wasmtime crates' `Apache-2.0 WITH LLVM-exception` under the Apache-2.0 text. The exception only relaxes Apache-2.0, so that text meets the obligations.
- **Build-time crates.** The SBOM and the notices also list crates used only at compile time through procedural macros, such as `wast` 35 via `wiggle-macro`. Listing them is conservative.

### Duplicate versions

| Crate | Versions | Cause |
| --- | --- | --- |
| cpufeatures | 0.2.17, 0.3.2 | sha2 0.10 (Isolyn and Cranelift) versus chacha20 under wasmtime-wasi's rand |
| hashbrown | 0.16.1, 0.17.2 | gimli 0.33 pins the older version; the rest of Wasmtime uses the newer |
| io-lifetimes | 2.0.4, 3.0.2 | fs-set-times versus cap-primitives in the WASI stack |
| syn | 2.0.119, 3.0.10 | Wasmtime's and tracing's proc macros versus serde, displaydoc and ICU4X |
| thiserror, thiserror-impl | 1.0.69, 2.0.21 | witx (WASI p1 bindings) versus Wasmtime |
| wasm-encoder | 0.254.2, 0.264.0 | Wasmtime versus the `wat` dev-dependency |
| wast | 35.0.2, 264.0.0 | witx versus the `wat` dev-dependency |
| winnow | 0.7.15, 1.0.5 | toml versus toml_parser |

cargo-deny reports seven of these for the checked targets; the `wasm-encoder` and `wast` pairs come only from the `wat` dev-dependency. None can be removed without patching Wasmtime or toml. They raise build time
and binary size, not exposure: each copy is checked against the advisory
database like any other package. Revisit them at each Wasmtime upgrade.

## gVisor

runsc is not a Cargo dependency. The native workflow downloads release
`20261207.3`, verifies the archive by SHA-512 before extracting it, and the
launcher refuses binaries whose SHA-256 does not match the values in
`src/gvisor/launcher/checks.rs`. The review of `20261207.2` and `20261207.3`
that led to the current pin is in [GVISOR.md](../reference/gvisor.md#operator-boundary).

## Advisory results

| Date | Run | cargo-deny | cargo-audit | Advisory DB |
| --- | --- | --- | --- | --- |
| 2026-12-11 | [48691120523](https://github.com/aamirabid-org/isolyn/actions/runs/48691120523) on `f8e45ec` ([artifact](https://github.com/aamirabid-org/isolyn/actions/runs/48691120523/artifacts/16476681077)) | advisories, bans, licenses and sources ok; 7 duplicate warnings | no findings in 207 crates, 1,640 advisories loaded | `b6bd079d7ce4` |
