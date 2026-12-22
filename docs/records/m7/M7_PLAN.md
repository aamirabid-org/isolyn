# M7 plan: public launch and adoption (revision 2)

Status: **approved; L3, L2, the pre-launch content review and L4 closed; L5 open.** The owner approved revision 2 as the final planning baseline on 2026-12-12 and authorised L0 the same day. Priority 0, CI and repository governance, closed on 2026-12-12 ([M7 CI governance](M7_CI_GOVERNANCE.md)). L1 closed on 2026-12-12, and development is paused ([L1 acceptance and pause record](M7_L1_ACCEPTANCE.md)). The owner resumed development and authorised L3 on 2026-12-14 ([L3 acceptance](M7_L3_ACCEPTANCE.md)). Stage A was accepted and merged, and stage B passed natively on 2026-12-14. The owner gave L3 final acceptance and authorised L2, implementation and pre-deployment verification only, on 2026-12-14 (UTC) ([L2 acceptance](M7_L2_ACCEPTANCE.md)). The owner authorised the L2 merge and production deployment on 2026-12-14 (UTC); L2 was merged and deployed on 2026-12-15 (UTC) and verified live. The owner gave L2 final acceptance on 2026-12-15 (UTC). The pre-launch content review was accepted, merged and deployed on 2026-12-15 (UTC) ([record](M7_PRELAUNCH_CONTENT.md)). L4 planning began on 2026-12-15 (UTC) and its plan is held outside the repository. Its first step, G-R0, the matched runsc evidence correction, was merged, deployed and closed on 2026-12-15 (UTC) ([record, §10 and §11](M7_PRELAUNCH_CONTENT.md#11-g-r0-merge-deployment-and-closure-2026-12-15)). L4, the public launch, was executed from 2026-12-15 (UTC) and closed on 2026-12-22 (UTC) ([L4 acceptance](M7_L4_ACCEPTANCE.md)). L5, the initial evaluation period, is open until the thirty-day checkpoint on 2027-01-14 ([adoption record](ADOPTION.md)). M8 is not authorized. Revision 2 was committed unchanged in `4eb2b0b`; only this status block and the title have changed since.

Gates L1, L3, L2, L4 and L5 remain owner approval gates, in that order. The owner's clarifications for implementation are part of the plan:
- preserve legacy URL fragments and anchors;
- preserve appropriate HTTP 404 behaviour;
- avoid double-counting overlapping traffic windows;
- avoid duplicate adoption counts when integrations progress to repeat usage;
- keep Wasmtime and gVisor guarantees explicitly distinct.

The release revision `e58625d`, the `v0.1.0` tag and the published artefacts are never modified. No announcement before L4, no new engine features or runtimes, no M8 implementation, and no new spending.

## 1. Scope

M7 turns a verified experimental release into something people can find, understand, try and report back on. It is mostly documentation, examples, a website and launch content. It adds no runtime capability.

**Priority order:** developer experience and practical examples come first. The website is deliberately minimal (amendment 15). Where time is short, W3 is protected and W2 polish is cut.

| # | Objective | Output |
|---|---|---|
| O1 | Repository and documentation reorganisation | User guides separated from engineering records. Every record, benchmark, ADR and piece of security evidence kept, with history, a path manifest and preserved public URLs |
| O2 | Product website | A minimal landing site at `isolyn.dev`, with the documentation under `isolyn.dev/docs/` (option A, approved) |
| O3 | Developer experience and integration examples | Three examples verified in development CI and against the published 0.1.0 crate and binaries |
| O4 | Launch strategy | Staggered posts, each approved by the owner before publication, for GitHub, Hacker News, Rust, WebAssembly, infrastructure communities and LinkedIn |
| O5 | Articles and demonstrations | Four technical articles and recorded demonstrations, each tied to evidence in the repository |
| O6 | Independent adoption, feedback and reproduction | A benchmark reproduction kit, feedback channels, weekly traffic capture and a monthly adoption record |
| O7 | M8 and v0.2.0 prioritisation | An evidence-based M8 proposal at the end of the initial evaluation period, for separate owner approval |

### Explicit exclusions

- Firecracker, microVMs, distributed execution, schedulers.
- Full SDKs in any language. Examples may contain small clients using only standard libraries.
- Enterprise capabilities: authentication, TLS, multi-tenant hosting, SSO, audit logging.
- New runtimes, WASI Preview 2 or component model, network allowlists, secret injection, ARM64 gVisor.
- Engine changes, including the deferred P1 timer thread and P2 compilation cache. These are M8 candidates.
  - Exception: a security or correctness fix found during M7 may ship as a 0.1.x patch, with full verification and owner approval.
- Paid infrastructure, paid promotion, analytics or tracking scripts, Node.js or any frontend framework.
- Container images, Homebrew formulas and other package channels, unless separately approved.
- Asking for votes or stars, posting against a channel's rules, testimonials, or adoption figures that cannot be checked.

## 2. Standards carried over (amendment 13)

- **Commits** are made as `aamirabid <25232763+aamirabid@users.noreply.github.com>`, with no co-author trailers and no generated-by lines, in commits or pull requests. History is never rewritten and `main` is never force-pushed.
- **Security verification:** the full CI and native suites run on any change classified as code. The security-matrix check stays mandatory.
- **Reproducibility:** every published number names its runner, method and run ID. Evidence files go in `docs/benchmarks/` with the run ID in the filename.
- **Usage:** every Actions run is recorded in the ledger, including public runs at 0 billable minutes.
- **No fabricated results,** no unsupported claims, and the experimental-status and not-independently-reviewed notices stay in every user-facing summary.

## 3. Gates and their relation to M6 (amendment 11)

### M6 closes independently of announcements

M6 is accepted when all of these are done:
- the release is published as a GitHub pre-release;
- the crate is on crates.io;
- HTTPS is verified on `isolyn.dev`;
- the external installation check is complete;
- the M6 acceptance report is committed.

G3 in M6 meant "stop and wait for announcement authorisation". It is **not** an M6 acceptance criterion. M6 closes with announcements still on hold, and the G3 decision moves into M7 as gate **L4**, which stays the only route to any public announcement. Approval of L0 does not approve L4.

```
M6 accepted (no announcements) ──► L0 final authorisation ──► L1 ──► L3 ──► L2 ──► L4 (= G3) ──► launch ──► L5
                                                     (examples before website: amendment 15)
```

### Gates, deliverables and rollback (amendment 12)

| Gate | Entry condition | Deliverables reviewed | Owner approves | Rollback if it goes wrong |
|---|---|---|---|---|
| **L0** | M6 acceptance report committed | This plan as `docs/M7_PLAN.md` (first M7 commit); Discussions enabled | Final L0 authorisation | Disable Discussions; the plan commit stays as a record |
| **L1** | Docs reorganisation pull request with green CI | Path manifest; relocation commits; link-correction commits; legacy URL list with test results; content-integrity report | Structure, manifest and redirect list, before merge | Revert commits (no force-push); old paths and URLs keep working throughout, because stubs and redirects are added before files move |
| **L3** | Examples pass development CI and the published-release job | Three examples, their "why Isolyn" and limitation sections, the published-release verification run | Example wording, especially E1 | Revert the examples; nothing public links to them before L2 |
| **L2** | Website preview artifact built in CI, with all §5.4 checks passing | Preview artifact, legacy URL test, the §5.4 accessibility and SEO checks, rollback rehearsal | Design and copy, before the first deploy | Redeploy the previous site: revert the website commit, which triggers a deploy of the previous content; rehearsed once before L2 |
| **L4 (= M6 G3)** | Website live; examples merged; launch kit drafted | Every post's final text, the FAQ, a dated schedule | Each publication individually (§7) | Posts cannot be reliably withdrawn. Rollback is a correction or follow-up from the owner, so approval comes first |
| **L5** | End of the initial evaluation period | Adoption record, feedback summary, M8 proposal | M7 closure; M8 is a separate decision (§10) | — |

Without approval at the relevant gate: no merge that changes public URLs, no website deploy, no post or announcement, no new account, service or spending, and no M8 work.

## 4. W1 – Repository and documentation reorganisation

### 4.1 Current state

- 37 entries in `docs/`: 32 Markdown files in one flat folder, plus `adr/`, `api/`, `assets/`, `benchmarks/` and `theme/`.
- 137 evidence files in `docs/benchmarks/`, plus its index.
- 458 relative Markdown links across 48 files.
- 10 references to `docs/` paths in code, workflows and scripts. Two of them matter most:
  - `scripts/ci-scope.sh` classifies `docs/SECURITY_VERIFICATION.md`, `docs/THREAT_MODEL.md` and `docs/api/*` as code, so changes to them run full CI.
  - `scripts/check-security-matrix.py` reads the threat model and matrix by path.
- The site at `isolyn.dev` serves every documentation page at the root, for example `/LIMITATIONS.html` and `/project/SECURITY.html`. These are the URLs used in M6 and possibly bookmarked or indexed.

### 4.2 Constraints

1. **`docs/benchmarks/` does not move.** Evidence filenames carry run IDs and are cited in commits, reports, CI artifacts and the release notes.
2. **The 0.1.0 crates.io README probably resolves relative links against `main`.** This is checked on the published page during M6 §12. Every path the 0.1.0 README links to keeps working on `main`: unmoved, or with a stub at the old path.
3. **CI path rules move with the files,** and are tested (§4.5).

### 4.3 Proposed structure

```
README.md, SECURITY.md, SUPPORT.md, CONTRIBUTING.md, CODE_OF_CONDUCT.md,
CHANGELOG.md, LICENSE, BRAND_LICENSE.md          (unchanged)
docs/
  SUMMARY.md, README.md                         (site navigation and index)
  guide/          getting started, evaluation guide, compatibility, limitations,
                  examples walkthrough (new), troubleshooting (new)
  reference/      execution contract, CLI/HTTP/configuration (API.md),
                  gVisor operator setup, api/ (schema, client examples)
  architecture/   architecture, PRD, adr/
  security/       threat model, security verification matrix, M1 security review,
                  dependencies and supply chain
  performance/    benchmarks, competitive comparison, reproduction guide (new)
  project/        roadmap, release checklist, website plan, brand README pointer
  records/        engineering history, content unchanged:
    m3/ m4/ m5/ m6/ m7/
  benchmarks/     unchanged path and filenames
  assets/ theme/  unchanged
```

### 4.4 Historical evidence integrity (amendment 2)

- **A path manifest,** `docs/records/PATH_MANIFEST.tsv`, lists every moved file: old path, new path, blob SHA at `v0.1.0`, the relocation commit, and every link-correction commit that touched it.
- **Relocation commits contain renames only:** `git mv`, one commit per group. Each commit is checked to be 100% similarity (`git diff -M100% --name-status` reports only `R100`). History stays reachable with `git log --follow`.
- **Link corrections are separate commits** that change only link targets, never the wording. A script compares each file before and after with every Markdown link target masked out, and must report zero differences in the remaining text. Its output is attached to the L1 review.
- **Records are never edited** beyond those link targets. `records/README.md` explains that records are historical, may mention old paths, and that the manifest maps them.
- **The CI-scope and security-matrix scripts** are updated in their own commit, reviewed separately because it changes how CI classifies files.

### 4.5 Legacy public URLs (amendment 3)

**Every URL served under `isolyn.dev` before the move is preserved.** The full list comes from a crawl of the live site, taken before W1 starts and committed as `docs/records/m7/LEGACY_URLS.txt`: today, 44 pages plus static assets.

mdBook's own redirect setting (`[output.html.redirect]`) only creates redirect pages inside the book's output. Once the book is built into `/docs/`, those pages would sit under `/docs/` and could not answer the old root URLs. So:
- The site build script writes a small redirect page at **each old root path** (for example `/LIMITATIONS.html` → `/docs/guide/limitations.html`). Each page carries an `http-equiv="refresh"` tag, a canonical link and a plain link for clients that ignore refresh. GitHub Pages cannot send server-side 301 redirects; this is the standard alternative.
- Inside `/docs/`, mdBook redirects cover pages that change name in W1.
- **Two old paths conflict with the new site:** the root `index.html`, which becomes the landing page, and `404.html`. Both are handled explicitly and listed in the manifest.
- Old asset URLs, for example `/assets/brand/*.svg` and `/favicon-*.svg`, keep being served at their old paths.
- The `www` and `github.io` redirects are provided by GitHub and are tested, not reimplemented.

**Tests, run in CI and against the deployed site:**
- every URL in `LEGACY_URLS.txt` returns 200 and resolves to the intended page;
- every Markdown path in the 0.1.0 README resolves on `main`;
- the three folder links that return 404 today, accepted in M6, are fixed by linking to index pages.

### 4.6 Acceptance

- The manifest is complete: every file in `git ls-tree -r v0.1.0` under `docs/` is unchanged, moved, or stubbed.
- Relocation commits are rename-only, and the masked-content comparison reports zero differences.
- Offline link check, lychee and a crawl of the deployed site are clean. Every legacy URL test passes.
- CI scope and security-matrix behaviour are unchanged, with a test per rule. For example, a change to the moved threat model still triggers full CI.
- Evidence index check passes with 137 files.

Active effort: 3–4 days, including manifest and URL tooling.

## 5. W2 – Website (option A, minimal)

### 5.1 Decisions

- Landing pages at `isolyn.dev/`, documentation at `isolyn.dev/docs/` (approved).
- Hand-written static HTML and CSS, copied in by the existing Python build script. No Node.js, no framework, no analytics, no cookies, no JavaScript needed (approved).
- A minimal first version. Polish waits for feedback (amendment 15).

### 5.2 Pages

| Page | Content | Source of truth |
|---|---|---|
| Home | Tagline, short description, architecture diagram, three use cases linking the examples, install commands, experimental notice | README, LIMITATIONS |
| Capabilities | Guarantees per runtime, the runtime table, what is refused | Execution contract, compatibility |
| Security | Threat model summary, what has not been reviewed, how to report | THREAT_MODEL, SECURITY_VERIFICATION, SECURITY.md |
| Performance | Qualified numbers, each linked to its run | BENCHMARKS, M5 comparison |
| Docs | mdBook under `/docs/` | — |

### 5.3 Content rules

- Every number links to its run or evidence file.
- The experimental notice appears on the home page and the security page.

### 5.4 Acceptance (amendment 7)

| Area | Criterion | How it is checked |
|---|---|---|
| SEO metadata | Each page has a unique `<title>`, `<meta name="description">`, `lang` attribute and one `<h1>` | Script in CI |
| Canonical URLs | Each page and each docs page has `<link rel="canonical">` with its `https://isolyn.dev/...` URL; legacy redirect pages point canonical to the new URL | Script in CI |
| Sitemap | `sitemap.xml` lists every landing and docs page with the HTTPS URL, and no redirect pages | Script in CI; validated against the sitemap schema |
| robots.txt | Allows all, references the sitemap | Script in CI |
| Open Graph and Twitter cards | `og:title`, `og:description`, `og:url`, `og:image` (the approved social preview, absolute HTTPS URL), `twitter:card=summary_large_image` | Script in CI; one manual check with a card validator after deploy |
| Keyboard accessibility | Every link and control is reachable by Tab, has a visible focus style and logical order; a skip link | Manual check, recorded; automated check of focus styles in CSS |
| Accessibility basics | Text alternatives on images, contrast at WCAG AA (palette already measured), semantic landmarks | Script in CI with a pinned, hash-verified checker run in CI only |
| Responsive layout | Readable without horizontal scrolling at 360, 768 and 1280 px widths; tested in light and dark modes | Screenshots taken in CI with a pinned headless browser, attached to the L2 review |
| Legacy URLs | Every URL in `LEGACY_URLS.txt` resolves (§4.5) | CI against the build; crawl against the deployment |
| Links and mixed content | Offline link check, lychee and the crawl are clean; no `http://` resources | CI and crawl |
| HTTPS | Served over HTTPS with enforcement on; `www` redirects to the apex | Crawl after deploy |
| Rollback | Reverting the website commit redeploys the previous site, rehearsed once on a preview before L2 | Recorded rehearsal |

Active effort: 3–4 days, kept minimal. Cost: $0.

## 6. W3 – Developer experience and integration examples

Shared rules for all three examples:
- **Only capabilities that exist in 0.1.0.** Callers choose among operator-registered, digest-pinned artifacts. No example runs code generated or uploaded at request time.
- **Verified twice (amendment 4):**
  - development CI, on every change to the example;
  - a separate published-release job, run on dispatch and before L3, that uses **only published artifacts**. It installs the crate from crates.io (`cargo install isolyn --version 0.1.0 --locked --features cli`; for E2, a standalone project depending on `isolyn = "=0.1.0"` with its own lockfile). It also downloads the v0.1.0 release archive, verifies it against `SHA256SUMS` and its attestation, and runs the examples against those binaries.
  - An example that needs anything newer than 0.1.0 is not published until a release contains it.
- **A "Why Isolyn here" section (amendment 5).** It compares the example with integrating the runtime directly, covering:
  - what Isolyn adds: digest pinning, policy refusal with stable codes, one result shape across runtimes and interfaces, bounded admission, cleanup confirmation and quarantine;
  - what it costs, with measured numbers and run links, for example the HTTP path adding about 113 µs at p50 over the library on the public-runner baseline;
  - remaining limitations and operational trade-offs, for example in-process Wasmtime memory limits, the root worker gVisor needs, no warm instances, per-process recompilation, and loopback-only HTTP with no authentication.
- **Real and simulated failures labelled (amendment 6):**
  - Outcomes the example actually produces, such as timeouts, truncation, denied network and `queue_full`, are shown as real output.
  - Failures the example cannot safely produce, such as `cleanup_failed`, are shown as **simulated responses**, clearly labelled. They link to the real fault-injection evidence (GVISOR.md, M5 cleanup-fault records, native run IDs).
  - No simulated output is presented as measured runtime behaviour.
- **"What this example does not show"** ends each example.

### E1 – Tool execution for AI agents

- **Scenario:** an agent framework lets a model call tools. Some tools process untrusted input and must not reach the network, files or the host environment.
- **Shape:**
  - two or three WASI tools in Rust, registered by digest;
  - a stdlib-only Python tool runner that takes a tool call as JSON, calls `POST /v1/executions` and maps each outcome to what the agent loop should do.
- **Real behaviour shown:**
  - deadline expiry on a runaway input;
  - truncated output;
  - denied network;
  - a refusal when a tool asks for a capability the policy does not grant.
- **No LLM dependency;** tool calls come from fixtures. One section shows where a model's tool-call loop plugs in, without depending on any provider.
- **Wording:** "isolates the execution of registered tools on untrusted input". Never "runs untrusted AI-generated code".

### E2 – Controlled plugins in a Rust application

- **Scenario:** an application accepts operator-approved plugins written in any language that compiles to WASI Preview 1.
- **Shape:**
  - a Rust host using the library, extending `examples/embed.rs`;
  - a plugin manifest pinning SHA-256 digests;
  - untrusted input through stdin.
- **Real behaviour shown:**
  - a tampered plugin rejected;
  - per-call limits;
  - isolation between plugins and from the host;
  - cancellation;
  - bounded concurrency with the managed engine.

### E3 – Backend workload execution

- **Scenario:** a job queue runs short conversion or validation jobs. Some are WASI modules, some are static Linux binaries that need a separate kernel boundary.
- **Shape:**
  - one WASI workload and one static Linux AMD64 binary, each registered by digest;
  - a stdlib-only worker that submits jobs to the HTTP service.
- **Real behaviour shown:**
  - runtime selection;
  - refusal when gVisor is required but unavailable;
  - `queue_full` backpressure.
- **`cleanup_failed`** is described as a simulated response with links to the real fault-injection runs. Optionally, the native workflow on a disposable runner can reproduce the real fault, labelled as a CI fault-injection run.
- **The gVisor half** runs in the native workflow. The example documents the full operator setup from GVISOR.md and does not simplify it.

### Other developer experience work (documentation only)

- A timed quick-start review from a fresh environment on each documented platform, with problems recorded.
- A troubleshooting page built from real errors in the install matrix and the first issues.
- A "what to do" line for each error code in API.md.
- Changes to CLI messages or behaviour are engine changes and go to the M8 backlog.

### Acceptance

- Each example passes development CI and the published-release job.
- Each README is followed verbatim on a clean runner.
- Each has its "Why Isolyn here", real-versus-simulated labelling, and limitations sections.
- No dependency outside the Rust standard library, the Python standard library and the published crate.

Active effort: E1 2–3 days, E2 2 days, E3 3 days, other developer experience work 1–2 days.

## 7. W4 – Launch content and distribution

### 7.1 Principles

- **Every external publication is approved individually by the owner before it goes out (amendment 14).** This covers each post, article, cross-post and reply that announces something. Approval of one post does not cover the next. The owner publishes under their own accounts.
- **Every claim appears on the website or in the repository with evidence.** Long-form posts carry the experimental notice and the not-independently-reviewed line.
- **Comparisons are quoted only with their limits,** including unfavourable ones: Wasm tails against Extism; nsjail being about 20 times faster than a gVisor sandbox.
- **Each community's rules are read on the day and followed.** No vote or star requests, no identical cross-posts, at most one launch post per venue.

### 7.2 Staggered schedule (proposal; dates set at L4)

| Step | Channel | Content | Spacing |
|---|---|---|---|
| 1 | GitHub | Release already public; Discussions "Start here" post; 3–5 real good-first-issue documentation tasks | Day 0 |
| 2 | Hacker News, Show HN | Title naming what it is; first comment on motivation, design, limits and a two-minute trial | Day 1–3 (weekday, owner available for several hours) |
| 3 | users.rust-lang.org Announcements | Technical summary, library API focus | At least 3 days after step 2 |
| 4 | r/rust | Different text from step 3, following the subreddit's self-promotion rules | At least 2 days after step 3 |
| 5 | This Week in Rust | Pull request with a one-line entry | Next issue after step 3 |
| 6 | WebAssembly: r/WebAssembly; Bytecode Alliance Zulip only if its etiquette allows announcements | WASI p1 embedding, fail-closed policy; no component-model claims | At least 1 week after step 2 |
| 7 | Infrastructure venues where on-topic (e.g. lobste.rs by invitation only) | gVisor per-execution sandboxing and its costs | At least 1 week after step 6 |
| 8 | LinkedIn | Owner's own narrative | Owner's choice, after step 2 |

The schedule pauses if a security report or a serious defect arrives. It resumes only with owner approval.

### 7.3 Launch kit (drafted in W4, approved at L4)

- Descriptions in three lengths.
- A text for each venue.
- An FAQ with evidence-linked answers:
  - Why not Docker, Firecracker or nsjail?
  - Is it safe for untrusted AI-generated code?
  - Has it been audited?
  - Why only AMD64 for gVisor?
  - What does a sandbox per execution cost?
- A response guide:
  - security reports go to private vulnerability reporting, never public threads;
  - criticism is answered with evidence or acknowledged;
  - nothing is promised beyond the roadmap.

Active effort: 2–3 days.

## 8. W5 – Articles and demonstrations

| # | Working title | Evidence |
|---|---|---|
| A1 | Failing closed: refusing to run rather than running with less isolation | Execution contract, selection tests, security matrix |
| A2 | What a fresh gVisor sandbox per execution costs, measured | Native benchmarks, matched runsc baseline, public-runner baseline |
| A3 | Cleanup is part of the result | GVISOR.md fault-injection records, M5 cleanup faults |
| A4 | Running agent tools under deadlines and denied capabilities | Example E1 |

- Published on `isolyn.dev/blog/` after individual owner approval. Each names its runners and run IDs and states what was not measured.
- **Demonstrations:** terminal transcripts recorded in CI (reproducible, diffable), plus optional screen recordings by the owner. No tooling installed on the developer's host.

Active effort: 1–2 days per article.

## 9. W6 – Independent adoption, feedback and benchmark reproduction

### 9.1 Reproduction kit

- `performance/REPRODUCE.md` and one script that runs the matched echo and service benchmarks and writes the same environment file as CI.
- A "Benchmark reproduction report" issue template asking for the environment file, raw CSV and command.
- Accepted reports go to `docs/benchmarks/community/` with the contributor's consent and the issue link. They are presented as reproductions by others, including contradicting ones.

### 9.2 Feedback channels

- Issues: existing templates plus a "usage report" template.
- Discussions (approved, enabled at L0) for questions.
- support@ and hello@ as published.

### 9.3 Traffic capture (amendment 8)

- GitHub's traffic API keeps only 14 days.
- **Every week,** views, unique visitors, clones, unique cloners, referrers and popular paths are captured and appended to `docs/records/m7/traffic/YYYY-Www.json`, with the capture time. Gaps are recorded as gaps, never interpolated.
- Capture is run with `gh` from the maintainer's session. A scheduled workflow is used only if `GITHUB_TOKEN` proves able to read traffic without a stored personal token; otherwise no secret is added.
- crates.io downloads per version and release asset download counts are captured the same week.

### 9.4 Adoption classification (amendment 9)

External activity is classified. Only the last two classes count as adoption.

| Class | Definition | Counted as adoption |
|---|---|---|
| Question | An external person asks how something works or reports a documentation problem | No |
| Reported trial | An external person reports running Isolyn: an install, a quick start, a benchmark reproduction or an issue with environment details | No; recorded as a trial |
| Confirmed integration | An external person or organisation states, in public or with permission to record it, that Isolyn is integrated into their own project or workflow, with a link or description | Yes |
| Repeat usage | The same external party reports use again at least two weeks later, or on a later version | Yes |

- Maintainer activity, bots, CI downloads and launch-venue numbers (upvotes, impressions) are never counted.
- Stars, forks, downloads and traffic are reported as reach, not adoption.

### 9.5 Monthly record

`docs/records/m7/ADOPTION.md` is updated monthly. It holds:
- weekly traffic totals;
- reach figures;
- counts per class, each entry linking to its source;
- reproductions received;
- notable feedback themes.

Every figure has a date and source.

Active effort: 1–2 days to set up, then about 1 hour a week.

## 10. W7 – Initial evaluation and M8 proposal (amendment 10)

- The 3–4 weeks after the first public announcement are an **initial evaluation period**. It produces evidence and a proposal, and **does not authorise any M8 work.** It can be extended if feedback is still arriving.
- At its end, candidates are scored on four things:
  - demand: linked issues, trials, integrations, reproduction findings;
  - risk to the security model;
  - effort;
  - fit with the product's scope.

| Candidate | Origin |
|---|---|
| P1 persistent Wasmtime deadline timer | ROADMAP, measured about 40% of median echo latency |
| P2 compilation cache | ROADMAP, 49–113 ms per module on hosted runners |
| macOS binaries | Deferred at G1 (signing cost) |
| Network allowlists, secret injection | PRD deferrals |
| WASI Preview 2 or component model | Likely request |
| gVisor on ARM64 | Compatibility gap |
| Fixes from feedback | Issues |

- The output is an M8 proposal with a ranked backlog, the evidence for each rank and a proposed v0.2.0 scope.
- M8 starts only after its own explicit owner authorisation.
- Firecracker, distributed execution, SDKs and enterprise features stay excluded unless the owner explicitly opens them.

## 11. Effort and elapsed duration (amendment 1)

### Active engineering effort

| Work | Active effort |
|---|---|
| W1 docs reorganisation, manifest, legacy URLs | 3–4 days |
| W3 examples, published-release verification, developer experience | 8–10 days |
| W2 minimal website and its checks | 3–4 days |
| W4 launch kit | 2–3 days |
| W5 articles (4) | 4–8 days |
| W6 reproduction kit, templates, traffic capture | 1–2 days, then about 1 hour a week |
| W7 M8 proposal | 1–2 days |
| **Total** | **about 22–33 days**. The accepted 19–31 day estimate rises by about 3 days, for the manifest, legacy URL handling, the published-release job and the extra website checks |

### Elapsed duration (estimate, not a commitment)

| Phase | Elapsed | Includes |
|---|---|---|
| L0 to L1 | 1–2 weeks | W1, owner review of the manifest and URLs |
| L1 to L3 | 2–3 weeks | W3, owner review of the examples |
| L3 to L2 | 1–2 weeks | W2, preview review, rollback rehearsal |
| L2 to L4 | about 1 week | Launch kit, owner approval of each text |
| Staggered launch | 2–3 weeks | Steps 1–8, articles A1 and A2 |
| Initial evaluation period | 3–4 weeks, overlapping the launch | Feedback, weekly capture, A3 and A4 |
| L5 | about 1 week | Adoption record, M8 proposal, owner review |
| **Total** | **about 10–15 weeks** | Owner review time is the main variable |

### Cost

| Item | Cost |
|---|---|
| GitHub Actions on public runners | $0. Every M6 run after the repository went public billed 0 minutes; recorded in the ledger |
| GitHub Pages, Discussions | $0 |
| Domain `isolyn.dev` | Already registered until 2027-12-11 |
| DNS | No change needed for option A |
| **New spending** | **$0** |

## 12. Risks

| Risk | Effect | Mitigation |
|---|---|---|
| Moving docs breaks links on the crates.io page, in the release notes or on the website | Broken first impression | Stubs and redirects added before files move; legacy URL tests; README paths checked against `main` |
| Link corrections change historical wording | Evidence integrity | Separate commits; masked-content comparison; manifest |
| Reorganisation changes which CI suite a security file triggers | Security docs run docs-only CI | Test per path rule; separate reviewed commit |
| Readers assume Isolyn safely runs arbitrary untrusted or AI-generated code | Misuse, reputation | Wording in every example and post; FAQ; limitations linked first |
| Simulated failures read as measurements | Credibility | Labelling rule; links to real fault-injection runs |
| Launch attention brings security reports | Owner workload | Private vulnerability reporting primary; launch pauses on a report |
| Sceptical reception of comparisons | Credibility | Quote measured comparisons with limits, including unfavourable ones |
| Independent reproductions contradict numbers | Credibility | Publish them; investigate; correct documentation |
| Issue volume exceeds maintainer time | Slow responses | Templates; Discussions for questions; best-effort support stated |
| Website work crowds out examples | Lower developer value | Examples ordered before the website; website kept minimal |
| Weekly traffic capture missed | Gaps in 14-day data | Weekly reminder; gaps recorded honestly |
| Trademark proximity (live ISOLYNX registration, class 9) | Legal | Accepted in M6; no new marks; avoid wording close to that registrant's field |
| Free-tier terms change | Cost | Ledger kept; stop and ask before any paid usage |

## 13. Assumptions

- M6 closes with:
  - v0.1.0 published as a GitHub pre-release;
  - the crate on crates.io;
  - HTTPS working on `isolyn.dev`;
  - the external installation check done;
  - the acceptance report committed.
- The repository stays public, and public runners stay free.
- The owner approves and publishes each external post personally and is available on launch days.
- No engine changes are needed. A defect found in M7 is handled as a 0.1.x patch with full verification and owner approval.

## 14. L0 decisions already made (2026-12-12)

| Decision | Status |
|---|---|
| Website option A: `isolyn.dev` with documentation under `/docs/` | Approved |
| Hand-written static HTML and CSS; no Node.js framework; no analytics | Approved |
| GitHub Discussions | Approved, to be enabled after M6 closure and final L0 authorisation |
| Effort estimate | 19–31 days accepted; revised to 22–33 days by the amendments, for confirmation |
| Spending | $0 additional |
| Engine exclusions | Remain in effect |
| Final L0 authorisation | Pending: this revision is presented again after M6 closes |

## 15. M7 acceptance criteria

1. **W1:**
   - manifest complete;
   - relocation commits rename-only;
   - masked-content comparison clean;
   - every legacy URL and README path resolves;
   - link checks and crawl clean;
   - CI path rules unchanged in effect.
2. **W3:**
   - three examples pass development CI and the published-release job;
   - each has its "Why Isolyn here", real-versus-simulated and limitations sections.
3. **W2:** a minimal site live on `isolyn.dev` over HTTPS, with docs under `/docs/`, meeting every §5.4 criterion, with rollback rehearsed.
4. **W4 and W5:**
   - each publication individually approved and staggered as scheduled;
   - at least A1 and A2 published;
   - every claim traceable to evidence.
5. **W6:**
   - the reproduction kit and templates are live;
   - weekly traffic captures exist, with any gaps recorded;
   - the monthly adoption record uses the §9.4 classes.
6. **W7:** M8 proposal delivered, with evidence for each priority. M8 is not started.
7. **Throughout:**
   - standards in §2 kept;
   - no engine changes outside an approved 0.1.x patch;
   - $0 new spending;
   - Actions usage in the ledger.

Adoption numbers are reported, but they are not pass or fail criteria.
