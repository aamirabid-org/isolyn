# Repository and maintainability review

Reviewed on December 11, 2026, at revision `2fb80da`, after M4 closed. The review covers source code, tests, benchmarks, scripts, CI, documentation, packaging and the hands-on evaluation in the [evaluation guide](../../guide/evaluation-guide.md). Each finding cites the file or measurement behind it. Nothing here has been changed yet. The recommendations are proposals for review.

## Summary

The codebase is small: about 6,200 lines of Rust in `src/` and 2,800 in `tests/`, plus two benchmark harnesses. Its boundaries follow the architecture:

- The runtime adapters sit behind a private backend trait.
- The managed engine owns selection, policy and admission.
- The binary layer translates JSON to and from engine calls without duplicating policy.

CI pins the toolchain, container image and actions by digest. Native evidence is kept with its run IDs.

No finding requires restructuring the crate, and the single crate remains the right shape. The weaknesses fall into four groups:

- Release hygiene: packaging contents, stale onboarding and security documents, and a tracked `.DS_Store`.
- Two library ergonomics gaps that the binary already works around.
- Configuration checks that let impossible ceilings through.
- CI that spends about 26 job-minutes on documentation-only pushes.

## Current tree

Tracked files, excluding `docs/benchmarks/`, which holds 48 raw evidence files:

```
isolyn/
├── .github/workflows/
│   ├── ci.yml                    Linux AMD64/ARM64 standard + adversarial, hosted benchmarks, API examples
│   └── gvisor-native.yml         manual: native gVisor suite, interface test and runsc benchmark
├── benches/
│   ├── echo.rs                   matched Wasmtime echo and managed-admission harness
│   ├── service.rs                library vs persistent vs fresh HTTP
│   ├── summarize.py
│   └── summarize_service.py
├── docs/
│   ├── adr/0001-foundation.md, 0002-runtime-backend.md
│   ├── api/
│   │   ├── isolyn-v1.schema.json
│   │   └── examples/ client.mjs, client.py, curl.sh, echo.wasm, isolyn.toml
│   ├── benchmarks/               raw CSV, logs and runner metadata (2.1 MB)
│   ├── API.md  ARCHITECTURE.md  BENCHMARKS.md  COMPETITIVE_ANALYSIS.md  EXECUTION_CONTRACT.md
│   ├── GVISOR.md  M1_SECURITY.md  M3_PLAN.md  M4_PLAN.md  M5_PLAN.md  PRD.md  ROADMAP.md  THREAT_MODEL.md
├── scripts/
│   ├── verify-gvisor-host.sh     runs on the native runner as root
│   └── verify-linux.sh           builds and runs Dockerfile.test
├── src/
│   ├── lib.rs                    Executor (Wasmtime), limits, outcomes, public re-exports
│   ├── backend.rs, backend/tests.rs     private RuntimeBackend trait, capabilities, requirements
│   ├── wasmtime_backend.rs, profile.rs, deadline.rs, output.rs
│   ├── gvisor.rs, gvisor/artifact.rs, gvisor/launcher.rs, gvisor/launcher/{checks,diagnostics,process,tests}.rs
│   ├── engine.rs, engine/admission.rs, engine/tests.rs
│   ├── main.rs                   isolyn binary (cli feature)
│   ├── cli.rs, cli/{config,http,wire}.rs
├── tests/
│   ├── engine.rs                 Wasmtime executor, adversarial tests gated
│   ├── gvisor.rs, gvisor/native_verification.rs   native, gated
│   ├── interfaces.rs             library/CLI/HTTP conformance and service negative paths (1,572 lines)
│   └── fixtures/ cgroup-pressure.c, denied.wat, echo.wat, native-echo.S, write-then-spin.wat
├── .DS_Store  .dockerignore  .gitignore  Dockerfile.test
├── AGENTS.md  CLAUDE.md  CONTRIBUTING.md  LICENSE  README.md  SECURITY.md  START_HERE.md
└── Cargo.toml  Cargo.lock
```

## Findings

### Module boundaries and public API

| Area | Evidence | Assessment |
|---|---|---|
| Runtime adapters | `RuntimeBackend` is private (`src/backend.rs`). Wasmtime and gVisor implement it in `wasmtime_backend.rs` and `gvisor/launcher.rs`. | Sound. Adding a runtime does not touch callers, apart from the fixed two-slot arrays below. |
| Policy and admission | `engine.rs` resolves policy and `engine/admission.rs` owns the bounded queue. The binary calls only `Engine::select` and `Engine::execute` (`src/cli/wire.rs`). | Sound. M4 kept a single source of policy. |
| Asymmetric executors | The Wasmtime `Executor`, `Execution` and `ExecutionError` sit at the crate root (`src/lib.rs`). gVisor's equivalents are in `isolyn::gvisor`. | This is a naming inconsistency from M1. Changing it before v0.1.0 is cheap. Afterwards it is a breaking change. |
| Dependency type in public API | `Execution::infrastructure_error` is `Option<wasmtime::Error>` (`src/lib.rs:152`). | Each Wasmtime major release, which is monthly, becomes a potential breaking change for Isolyn users. |
| Per-runtime results | `CompletedExecution` has a variant per runtime with distinct types. The binary re-implements the unification in `report_outcome` and `report_json` (`src/cli/wire.rs:564-600`). The embedding example needed a `let … else` on the runtime. | Shared accessors (outcome, exit code, streams, digest, elapsed) belong in the library. |
| Fixed runtime count | `Decision::candidates: [Candidate; 2]`, `Engine.profiles: [_; 2]`, and `Policy::new` rejects more than 2 (`src/engine.rs`). | Acceptable for two runtimes. Document that adding a runtime changes the public `Decision` shape. |
| Digests | Embedders must add `sha2` to compute `Sha256Digest` (see the [guide](../../guide/evaluation-guide.md#9-embed-the-rust-library)). | A small `isolyn::sha256(&[u8])` helper would remove a dependency from every embedder. |

### Configuration, errors and observability

| Area | Evidence | Assessment |
|---|---|---|
| Ceilings above the runtime maximum | `[limits] timeout_ms = 5000` passed `isolyn check`, which printed `max_timeout_ms: 3000` for Wasmtime. Requests between 3001 and 5000 ms are then refused with `invalid_limits`. | Fails closed but confuses operators. `check` should reject the configuration, or at least report it. |
| `invalid_limits` detail | The rejection names the candidate status only, not which limit or the maximum. | Error clarity gap seen in the evaluation. |
| `resource_exhausted` detail | A memory-limit failure returns no diagnostic. A Rust guest aborts on allocation failure with empty stderr. | Add the exhausted resource to the result as an optional field. Its absence must not imply success. |
| `isolyn run` startup | Startup prepares every artifact in every configured worker: 0.34 s with 2 workers and 0.17 s with 1, for three modules totalling 250 KB. | Measure in M5 before changing. One worker per runtime would suffice for `run`. |
| Observability | The service writes one `key=value` line per request to stderr. The library emits nothing. There are no metrics. | Adequate for an experimental release. Structured logs or metrics are post-v0.1.0. |
| Panics | Non-test `expect` calls guard mutex poisoning and invariants checked at construction (`engine.rs:382`, `admission.rs:88`, `config.rs:448`). | Acceptable. No request-driven panic path was found. |

### Tests, fixtures and benchmarks

| Area | Evidence | Assessment |
|---|---|---|
| Test layout | `tests/interfaces.rs` is 1,572 lines and holds helpers, the schema validator, a raw HTTP client and 11 tests. `tests/gvisor/` already uses a directory module. | Split into `tests/interfaces/{main,support,http,conformance}.rs`. This is mechanical, but every M5 test added makes it larger. |
| Fixtures | Four WAT fixtures and two native sources. `docs/api/examples/echo.wasm` must equal `tests/fixtures/echo.wat`, and `published_examples_match_the_fixture_and_configuration_rules` enforces it. | Good. Realistic workloads exist only in the guide. |
| Benchmark scripts | `benches/summarize.py` and `summarize_service.py` repeat the nearest-rank percentile logic. | Minor. Leave until M5 adds a third summary, then share one module. |
| Evidence storage | Files from M1–M3 use unsuffixed names, such as `m3-native-linux-amd64.csv`, next to run-ID files. There is no index from file to run, revision and document. | Add `docs/benchmarks/README.md` as an index. Do not rename existing files, since documents link to them. |

### Repository hygiene, packaging and CI

| Area | Evidence | Assessment |
|---|---|---|
| `.DS_Store` tracked | `git ls-files` lists `.DS_Store`. `.gitignore` contains only `/target/`. | Remove it and ignore OS and editor files. |
| Crate contents | `cargo package --list` gives 126 files. These include `.DS_Store`, `AGENTS.md`, `CLAUDE.md`, `START_HERE.md` and all 48 benchmark files (2.1 MB). | Add an `include` list before any crate publication. |
| Cargo metadata | `publish = false`. There is no `rust-version`, `repository`, `readme`, `keywords` or `categories`. | Needed for v0.1.0 packaging. Declare `rust-version` from a tested minimum, not a guess. |
| Stale onboarding | `START_HERE.md` gives first-time repository setup for `aamirabid/isolyn` and a Codex prompt. `CONTRIBUTING.md` says "once the Rust workspace exists". | Replace with real contributor onboarding: build, test tiers, where native tests run, evidence rules. |
| Stale security policy | `SECURITY.md` says "design stage", "once a repository exists". | A release blocker for a public release. It needs a reporting channel, supported versions and response expectations. |
| Docs-only pushes | `ci.yml` runs on every push to `main`. A full run takes about 26 job-minutes (run 48683721810). This month has used 354 Linux and 146 ARM minutes in a private repository. | Add `paths-ignore` for documentation. Keep `docs/api/**` covered, because `src/cli/wire.rs` includes the schema in a test. |
| Dependency policy | No `deny.toml`. The last advisory review was in M1 (`docs/M1_SECURITY.md`) and did not cover the `cli` feature. | Covered by the M5 plan. |
| Pinned gVisor | The workflow pins `20261207.1`. Upstream published `20261207.3` on December 10, 2026. | Review its changes during the M5 dependency review. Do not upgrade unreviewed. |

### Documentation hierarchy

The `docs/` folder mixes four kinds of document:

- Product: PRD, ROADMAP.
- Contract and reference: EXECUTION_CONTRACT, API, GVISOR, THREAT_MODEL.
- Records: BENCHMARKS, M1_SECURITY, ADRs.
- Plans: M3–M5.

The documents link to each other heavily, and moving them would break links in evidence and history. Plans and records overlap: acceptance tables appear in both `ROADMAP.md` and the plans. That is acceptable while a single maintainer keeps them aligned. `ARCHITECTURE.md` does not yet show the gVisor launcher internals. There is no reader-facing index, so a newcomer starts at a 13-line README.

## Proposed structure

These are additions only. No existing file moves, so links, evidence paths and history stay intact.

```
isolyn/
├── .github/
│   ├── ISSUE_TEMPLATE/ bug_report.md, feature_request.md, config.yml (security reports go private)
│   ├── PULL_REQUEST_TEMPLATE.md   tests run, evidence links, contract/security impact
│   └── workflows/ ci.yml (+ paths-ignore), gvisor-native.yml, deps.yml (cargo-deny + cargo-audit, M5)
├── examples/
│   ├── embed.rs                   `cargo run --example embed`: the guide's library example, self-contained
│   └── workloads/                 the guide's three guest programs as a standalone package, not a workspace member
├── docs/
│   ├── README.md                  index: start here, reference, records, plans
│   ├── EVALUATION_GUIDE.md        new
│   ├── REPOSITORY_REVIEW.md       new
│   ├── SECURITY_VERIFICATION.md   threat-to-test matrix (M5)
│   └── benchmarks/README.md       evidence index: file → run → revision → document
├── deny.toml                      advisories, licenses, bans, sources (M5)
├── CHANGELOG.md                   from v0.1.0; earlier milestones summarized in one entry
└── CONTRIBUTING.md, SECURITY.md   rewritten; START_HERE.md removed after approval
```

The single crate stays. A workspace would separate the binary's dependencies, but the `cli` feature already does that, and CI checks it. The guest workload package under `examples/workloads/` is built for `wasm32-wasip1` and is not part of the crate. The root has no `[workspace]`, so it builds independently and must be excluded from the crate package.

## Prioritized recommendations

P0 items block correctness, security or release. P1 items are meaningful maintainability and developer-experience improvements. P2 items can wait. The "When" column proposes the milestone.

| ID | Priority | Recommendation | Reason | Risk | When |
|---|---|---|---|---|---|
| R1 | P0 | Rewrite `SECURITY.md` with a private reporting channel, supported versions and response targets. Enable private vulnerability reporting when the repository becomes public. | A public release needs a disclosure path. | None | M6 |
| R2 | P0 | Add a crate `include` list and check `cargo package --list` in CI. | The package currently ships agent instructions, `.DS_Store` and 2.1 MB of evidence. | Low. A missing include breaks the build, which CI catches. | M6 |
| R3 | P0 | Run the M5 dependency review on both builds, including the `20261207.3` gVisor patch release. | The last advisory review predates the service dependencies. | None | M5 |
| R4 | P1 | Reject ceilings above the runtime profile maximum in configuration checks. Report the offending runtime and value. | Operators could configure limits no request can use. | Low. It may reject an existing configuration that only worked by accident. | M5 |
| R5 | P1 | Add shared accessors on `CompletedExecution`, and use them in `wire.rs`. | Removes duplicated unification in the binary and every embedder. | Low. Additive API. | M5 |
| R6 | P1 | Replace `wasmtime::Error` in the public `Execution` with an Isolyn error type that keeps the message and source. | Decouples Isolyn's semver from Wasmtime's monthly majors. | Medium. A breaking change, but cheapest before v0.1.0. | M5 |
| R7 | P1 | Add `isolyn::sha256`, and name the limit and maximum in `invalid_limits`. Report the exhausted resource where the backend knows it. | Error clarity and embedding effort observed in the evaluation. | Low. Additive JSON fields, with a schema update. | M5 |
| R8 | P1 | Add `paths-ignore` for documentation-only changes, keeping `docs/api/**`. | Saves about 26 job-minutes per docs push in a private repository. | Low. A docs change that affects a test must not be ignored. | M5 |
| R9 | P1 | Split `tests/interfaces.rs` into a directory module. | M5 adds HTTP and randomized tests to an already large file. | Low. Test names stay the same. | M5 |
| R10 | P1 | Add `examples/embed.rs` and `examples/workloads/`, and have CI build both. | Turns the guide's verified examples into maintained code, and gives M5 a realistic mixed-runtime workload set. | Low | M5 |
| R11 | P1 | Remove `.DS_Store`, extend `.gitignore`, add `docs/README.md` and `docs/benchmarks/README.md`. | Hygiene and navigation, without moving any file. | None | M5 |
| R12 | P1 | Replace `START_HERE.md` and `CONTRIBUTING.md` with contributor onboarding. Add issue and PR templates. | The current files describe pre-repository setup. | None | M6 |
| R13 | P1 | Add `CHANGELOG.md` and Cargo metadata, including a tested `rust-version`. | Release packaging. | None | M6 |
| R14 | P2 | Have `isolyn run` prepare one worker per runtime. | Startup cost grows with worker count. Measured at 0.17 s per worker for three modules. | Low | After M5 measurement |
| R15 | P2 | Add an optional decoded-output mode for `isolyn run`. | Base64 makes the CLI hard to read without a helper. | It must not change the JSON contract. | Post-v0.1.0 |
| R16 | P2 | Rename the Wasmtime `Executor` types into a `wasmtime` module, symmetric with `gvisor`. | API symmetry. | Breaking. Pair it with R6 or skip it. | Decide before v0.1.0 |
| R17 | P2 | Share percentile code between the benchmark summaries. | Duplication. | None | When a third summary appears |
| R18 | P2 | Add a `rust-toolchain.toml` matching CI's 1.100.1. | Local and CI parity. | It forces a toolchain download for contributors. | Optional |

R4–R11 are proposed as M5 work items in the [M5 plan](M5_PLAN.md#4-maintainability-and-developer-experience). R1, R2, R12 and R13 belong to the [release checklist](../../project/release-checklist.md).

## M6 history and content review

Reviewed on 2026-12-11 at `373b6ee`, for O7 and requirement 9 of the [M6 plan](../m6/M6_PLAN.md). The review covered all 102 commits on `main` and `demo/d8-injected-slowdown`: every committed file version, commit metadata and messages. History is not rewritten (O7). Each finding below is either fixed in the current tree or recorded as accepted exposure.

| Check | Method | Result |
|---|---|---|
| Credentials and keys | `git grep` over every revision for GitHub, AWS, OpenAI and Slack token prefixes, private-key headers and `password=` or `secret=` assignments | None found |
| Local paths and addresses | The same scan for `/Users/`, `/home/<user>/` and private IPv4 ranges | Only GitHub runner paths (`/home/runner/work/_temp/...`) in CI evidence. The `192.0.2.2` listener in the gVisor docs is a documentation-range address. |
| Email addresses in content | Every address-shaped string in every revision | Only `git@github.com` |
| Commit authors | `git log --all` author and committer fields | 101 commits as `aamirabid`. The GitHub-generated `Initial commit` (`1652c4f`) carries the owner's personal email address in its author field. Accepted exposure. |
| Agent attribution | Commit messages scanned for co-author trailers and generator lines | Two M3 commits (`f902694`, `8d7d9fc`) carry a `Co-Authored-By` trailer naming an AI model. Later commits have none. Accepted exposure. |
| Agent instruction files | `AGENTS.md`, `CLAUDE.md` and `START_HERE.md` across history | Present from `130bdf7` and `8d7d9fc`. They contain development instructions and a first-setup prompt, and no credentials. Untracked in M6 and ignored. CI refuses them in the tree and the crate. |
| Development artefacts | Every path ever added | A root `.DS_Store` was added in `130bdf7` and removed in `926b5a9`; it holds only Finder layout records. Build outputs, `__pycache__` and competitor `target/` directories were never committed. |
| Large files | Blobs over 300 KB in any revision | None |
| Branches and tags | `git ls-remote` | At review: `main`, and `demo/d8-injected-slowdown`, kept as evidence for the regression gate. No tags. The branch was deleted after G1 (see below). |

### Addendum for G2 (2026-12-11, at `46f25c5`)

The remote then held exactly two refs: `main` and the annotated tag `evidence/d8-regression-gate-demo` (tag object `71eb30f`).

The tag keeps commit `615a227` reachable, so a public repository exposes it. The commit:
- adds 10 lines to `src/cli/http.rs` and `src/lib.rs`, injected sleeps marked `THROWAWAY: injected slowdown`;
- has `aamirabid` as author and committer, and no co-author trailer;
- is never an ancestor of `main`, and CI refuses it.

The same commit is in the repository as a [patch](../../benchmarks/m5-d8-regression-gate-demo-615a227.patch). If the owner prefers not to expose it, the tag can be deleted before visibility changes without losing the evidence, but the run references in BENCHMARKS would then point at an unreachable commit.

The 11 commits after the review (`373b6ee..46f25c5`) were scanned the same way:
- every commit is authored and committed as `aamirabid`;
- no message has a co-author or generator trailer; one message names the `CLAUDE.md` file it untracks;
- no added line matches a credential, key, personal address or local path pattern. The only matches are this review's own description of the patterns.

### Decisions put to the owner at G1

Two decisions were put to the owner at G1, and both were decided (see [M6_PLAN §9](../m6/M6_PLAN.md#9-g1-decisions-and-g2-approval-items)):
- Whether the demonstration branch stays when the repository becomes public.
- Whether the accepted exposures above are acceptable for a public history. If not, the alternative is to publish a fresh repository, which would break the run and commit references in the evidence.
