# M7 pre-launch content review: corrections, README, website and SEO

<!-- description: The pre-launch review of Isolyn's public content: statistical and security corrections, the README rewrite, website and SEO changes, and the content inventory. -->

**Scope.** On 2026-12-15 (UTC) the owner authorized a final pre-launch review
of the public content, after formally accepting L2. The review covers:
- technical accuracy;
- the root README;
- the writing style of the website and the documentation;
- search metadata;
- consistency across GitHub, the website and the documentation.

It is not an engineering milestone. No engine source, manifest, lockfile,
workflow, setting, release or DNS changed.

**State: closed.** The owner accepted the pre-launch content on 2026-12-15
(UTC). It was merged and deployed the same day (§9). The original state line
read: "the pull request is open at the pre-merge gate. It is not merged and not
deployed." The owner performs the final editorial acceptance. The editing
was AI-assisted, and this record is not an independent human editorial review.

## 1. L2 closure

The owner accepted L2 on 2026-12-15 (UTC) ([L2 acceptance §16](M7_L2_ACCEPTANCE.md#16-owner-final-acceptance-2026-12-15-utc)).
- The acceptance note, ledger reconciliation and status updates landed as PR
  #21, fast-forwarded to `main` at `6a04c21` (rule suite 5833750654, pass).
- The 31 production screenshots of deployment 8552781513 are preserved outside
  the repository, with their original names and bytes. All 31 match the
  SHA-256 values in the deployment evidence log.

## 2. Benchmark correction advisory

The R1 research track's product-facing advisory lists 11 statements. It was
consulted read-only, and its findings were not taken as verified. Each finding
was checked against the published pages and recomputed from the samples
preserved under `docs/benchmarks/`, with
[`scripts/m5-round-tests.py`](https://github.com/aamirabid-org/isolyn/blob/main/scripts/m5-round-tests.py). The script
reads only the committed samples and runs no benchmark. Its results:
- **Extism.** Round-level tests on the 12 workload and session cells give an
  exact Wilcoxon p of 0.0020 in 10 cells and 0.0039 for csv-to-json in
  session 1. For csv-to-json in session 2 it is 0.0840: 9 of 10 rounds favored
  Isolyn, but one round went the other way by 229.9 µs.
- **nsjail and OpenSandbox.** Every session has five rounds. All 15 rounds per
  workload went the same way, and the smallest possible two-sided p is 0.0625.
- **Matched runsc runs.** The six runs that keep their paired samples have
  medians at 0.978 to 1.011 times direct runsc, with every Wilcoxon p above 0.4
  over 12 pairs. The M6 run, without paired samples, is 1.018.
  *Corrected 2026-12-15: this count was incomplete. There are 17 completed
  matched runs, and the range is 2.69% below to 5.81% above direct runsc; see
  [§10](#10-correction-matched-runsc-run-count-2026-12-15).*

The research reanalysis is not public and R1 is still open, so the pages cite
the preserved data and the script, not the reanalysis. No revised confidence
interval was published.

| # | Original statement and location | Issue | Evidence | Revised statement | Remaining uncertainty | Result |
|---|---|---|---|---|---|---|
| 1 | "The medians' intervals are narrow (typically ±1–3 µs)" (`m5-competitive.md` §1.1; isolyn.dev/docs/performance/m5-competitive.html) | Overstates precision: the 2,000 samples per session are treated as independent | Samples share a round's process and warm-up; between-session spread is 29–93% | The intervals treat samples as independent and understate the uncertainty; original wording quoted in place, dated 2026-12-15 | How much wider round-level intervals are (not published while R1 is open) | Corrected |
| 2 | §1.2 table, csv-to-json session 2: "Isolyn faster at the median" | Missing qualification | Exact Wilcoxon p = 0.084 over 10 rounds | Cell marked "s2 weak"; §1.2 and §4.9 say 11 of 12 cells are decisive | None beyond the test itself | Qualified |
| 3 | Isolyn's median "lower than Extism's in every session" (`README.md`, `m5-competitive.md` §4.5, website performance page) | True only for the three sessions measured | 10 of 12 cells unanimous over 10 rounds | "In the three sessions measured … not a general claim" | Behavior on other CPUs and Wasmtime versions | Qualified |
| 4 | "95% bootstrap intervals, none including zero" (`m5-competitive.md` §2.1 nsjail, §3.1 OpenSandbox) | Five rounds cannot support a 95% claim | Smallest attainable two-sided p is 0.0625 | "All 15 rounds per workload went the same way"; the intervals are described as the range of the rounds; original quoted | None for the direction; magnitudes unchanged | Corrected |
| 5 | Isolyn "within a few percent of direct runsc" (`README.md`, `m5-competitive.md` §2.1 and §4.9, `benchmarks.md`) | Reads as equivalence | Ratios 0.978–1.018; Wilcoxon p > 0.4 at n = 12 | Median within a few percent in each matched run; no difference statistically detectable; equivalence not tested | The true overhead at this sample size | Qualified (README, website, M5 page); run count and range corrected 2026-12-15 (§10) |
| 6 | Engine throughput "2.9% … 3.1% below" the direct launcher (`benchmarks.md`) | None: already labeled indicative | Three batches per configuration | Unchanged | As stated on the page | No change |
| 7 | "Verified cleanup and capacity accounting under disconnects, soaks and contention" (`m5-competitive.md` §4.5) | Missing scope | Accounting fields are in memory (`src/engine.rs`, `src/gvisor/launcher.rs`); nothing persists or inspects the host at start | "… within a running engine … after a crash or restart the operator must confirm that the host is clean" | None | Qualified |
| 8 | Website architecture §5: "its slot stays charged until the engine restarts" | A restart releases the charge without inspecting the host | As #7 | "… while that engine runs. This accounting lives in the running engine's memory. A restarted engine starts with no charged slots and does not inspect the host" | None | Qualified |
| 9 | README "Confirmed cleanup" | Same boundary as #7; the README also still said "the result is `cleanup_failed`" | `report_json` in `src/cli/wire.rs`; schema `original_outcome` | README states outcome `infrastructure_error`, error code `cleanup_failed`, `original_outcome`, retirement, charged slot and the in-memory boundary | None | Corrected |
| 10 | M5 cleanup fault verification (`gvisor.md`) | None: deterministic injected faults, no rate | No failure-rate statement anywhere in public content (searched) | Unchanged; the writing guide forbids unmeasured failure rates | None | No change |
| 11 | nsjail "about 20 times faster"; OpenSandbox "5–9 times faster" | None for magnitude | Per-session medians in the summaries | Unchanged; "in all 15 rounds" added on the website | None | No change |

**More occurrences of the same claims, also corrected:**
- `m5-competitive.md` §1.2, "Every interval excludes zero …": now gives the round-level result.
- `m5-competitive.md` §4.9 table, Extism row: "every interval excludes zero" replaced.
- The website performance page:
  - the Extism row ("all three sessions");
  - the OpenSandbox row ("in every session");
  - the runsc row.
- The website home, architecture and security pages: the same restart wording as #8.
- `limitations.md`, `troubleshooting.md`, `threat-model.md` (its "no automatic recovery across process restarts" was ambiguous) and the security verification matrix, row T7: the in-memory boundary.

Historical records under `docs/records/` and `docs/benchmarks/` keep their
wording.

## 3. Other technical corrections

- **Network and filesystem policy.** The README, home page and security page
  said network, host filesystem and environment access are denied "unless
  policy allows it". The execution contract says host filesystem access is
  always denied, Wasmtime never has sockets, and the only network an operator
  can enable is gVisor's sandbox-local loopback. All three now say that.
- **Toolchain.** CONTRIBUTING said "You need Rust 1.100.1". CI develops with
  1.100.1 and checks the minimum supported version, 1.95. It now says both.
- **Support channels.** SUPPORT.md did not mention GitHub Discussions, which
  is enabled. Questions and integration feedback now go there, and the
  issue-template contact link points to it.

## 4. README

**Before.** The old README was accurate in most places and had working
commands, but:
- it repeated the cleanup wording that L2 corrected on the website;
- it overstated the policy and runsc statements (§2, §3);
- it did not feature the three verified examples;
- its quick start built from source, which needs a clone and a long build of
  `main`, not 0.1.0;
- it had no status or roadmap section, no badges, and a performance section
  without the measured table.

**Structure now:**
1. Introduction.
2. Why Isolyn.
3. How it works: the diagram and four steps.
4. Runtimes, as a table.
5. Examples, E1 to E3.
6. Install.
7. Quick start.
8. Performance.
9. Security model and limitations.
10. Platform support.
11. Documentation.
12. Project status.
13. Contributing and community.
14. License.

**Changes:**
- **Badges.** Four, each checked on 2026-12-15:
  - CI status from GitHub ("Linux verification - passing");
  - crates.io version (v0.1.0);
  - docs.rs build (passing);
  - license (Apache-2.0).

  No tracking, counts or invented status.
- **Quick start.** Uses the crates.io commands from getting started §2b, which
  `published.yml` runs against the published crate, and the refusal example
  that the same workflow checks (exit status 3).
- **Diagram.** `docs/assets/architecture.svg` is now the website's
  brand-aligned diagram, with navy and teal colors and a dark-mode style
  inside the SVG. The path is unchanged, so old links keep working. It uses no
  scripts or remote resources.
- **Performance.** A two-row table from the release revision, with
  conditions, the runsc qualification, compilation cost and the comparisons
  with their limits.
- **Kept:** the logo markup, the tagline, the product description, the
  experimental notice and every installation method.

## 5. Website and search

**Page titles.** Each title was "Page — Isolyn", with an em dash, and the home
page title was in title case.

| Page | Primary search intent | New title |
|---|---|---|
| `/` | What Isolyn is: policy-driven WebAssembly and Linux workload execution | Isolyn: policy-driven execution for WebAssembly and Linux workloads |
| `/architecture/` | How runtime selection, admission and cleanup work | Isolyn architecture: runtime selection, admission and cleanup |
| `/examples/` | How to use it from the CLI, HTTP and Rust; agent tools, plugins, jobs | Isolyn examples: CLI, HTTP API, Rust library and integrations |
| `/performance/` | What it costs over Wasmtime and runsc | Isolyn performance: measured overhead and comparisons |
| `/security/` | Its isolation boundaries and limits | Isolyn security model and limitations |
| `/docs/` | The documentation entry point | Isolyn documentation (was "Isolyn - Isolyn") |

**Documentation descriptions.** mdBook pages take their description from the
first paragraph. Ten pages had a poor one, for example:
- `/docs/` used the README's link row ("Website · Documentation · Releases …");
- examples and the security matrix ended in a colon;
- the M5 comparison started with "Method, pinned versions and limits".

`build-site.py` now accepts a `<!-- description: … -->` comment in a page. The
ten pages carry one, and `/docs/` gets the product description from the new
README.

**Structured data.** The JSON-LD description now matches the official product
description. It has no ratings, reviews, organizations or authors.

**Topics.** The topics come from what the product does, not from keyword
tools, and each one is covered by the page that owns it:
- WebAssembly and WASI execution, Wasmtime, and policy-driven runtime
  selection: the home page and the architecture page;
- the gVisor sandbox and isolated Linux workloads: the security page and the
  gVisor guide;
- registered AI agent tool execution and sandboxed plugins: the examples page,
  E1 and E2;
- admission control, resource limits and cleanup verification: the
  architecture page and the execution contract;
- measured overhead: the performance page.

No page was added. The developer questions in the authorization are answered
where they belong. For example, the home page's runtime cards say that
container images are not supported, and E1 states that model-written code is
not run.

**Indexing.** Unknown. A domain-restricted web search on 2026-12-15 returned
no isolyn.dev pages. That does not prove the pages are absent, and nothing was
submitted to any search engine.

**Recommendations for the owner, not done.** These need separate
authorization:
- Google Search Console and Bing Webmaster Tools would confirm crawling and
  indexing. Both need accounts and a DNS or file verification.
- The GitHub repository description already matches the product description.
  The topics could add `policy-engine` or `sandboxing` if the owner wants.

## 6. Editorial review

**Inventory and classification.** "Technical" means a technical correction,
"editorial" an editorial improvement, "SEO" a search improvement, "OK" already
satisfactory, and "Protected" historical or protected content that stays
unchanged.

| Content | Class | Action |
|---|---|---|
| `README.md` | Technical, editorial, SEO | Rewritten (§4) |
| Website `/`, `/architecture/`, `/security/`, `/performance/` | Technical, SEO | Corrections (§2, §3), titles, structured data |
| Website `/examples/`, `/404.html`, header and footer | Editorial, SEO | Titles, placeholder dashes, spelling |
| `docs/guide/getting-started.md`, `compatibility.md`, `evaluation-guide.md` | OK; editorial | Dash placeholder and spelling only |
| `docs/guide/limitations.md`, `troubleshooting.md` | Technical | In-memory accounting |
| `docs/guide/examples.md` | Editorial, SEO | Spelling, description |
| `docs/reference/api.md`, `execution-contract.md`, `gvisor.md`, `api-examples.md` | OK; SEO | Descriptions; empty-cell dashes in `api.md` |
| `docs/architecture/*`, ADRs | OK | None |
| `docs/security/threat-model.md`, `security-verification.md` | Technical | In-memory accounting |
| `docs/security/dependencies.md`, `m1-security.md` | OK; editorial | Spelling, with the old anchor kept for historical links |
| `docs/performance/m5-competitive.md` | Technical | Dated corrections (§2) |
| `docs/performance/benchmarks.md`, `reproduce.md` | OK; SEO | Description |
| `docs/project/roadmap.md` | Editorial, SEO | Spelling, description, empty-cell dash |
| `CONTRIBUTING.md`, `SUPPORT.md`, `SECURITY.md` | Technical (first two) | §3; `SECURITY.md` unchanged |
| `examples/*/README.md`, `examples/README.md` | OK; editorial | Spelling only |
| `CHANGELOG.md` | Editorial | An "Unreleased" entry; the 0.1.0 entry kept |
| `docs/records/**`, `docs/benchmarks/**`, `actions-ledger.md`, `release-checklist.md`, `website-plan.md` | Protected | None |
| `LICENSE`, `BRAND_LICENSE.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant), JSON schema | Protected | None |

Every file in the table was read or scanned. The automated scans count em and
en dashes outside code, double hyphens, bold, British spellings and a list of
marketing words. They found:
- no marketing vocabulary;
- no double hyphens used as punctuation;
- 20 em dashes, all titles or empty table cells, now replaced;
- en dashes only in numeric ranges, which the writing guide allows.

**Representative changes:**

| Before | After |
|---|---|
| "If cleanup fails, the result is `cleanup_failed`, which keeps the original outcome" (README) | "the result reports outcome `infrastructure_error` with error code `cleanup_failed`, and `original_outcome` keeps what the execution did … This accounting is held in memory" |
| "Policy denies network, host filesystem and environment access unless the operator allows it" | "Guests get no host filesystem, no inherited environment and no external network. The only network an operator can allow is gVisor's sandbox-local loopback." |
| "within a few percent of calling runsc directly" | "Isolyn's median ranged from 2.2% below to 1.8% above direct runsc … no difference was statistically detectable. Equivalence was not tested." (superseded 2026-12-15, §10) |
| "New to Isolyn? Start with getting started …" (docs index) | "To try Isolyn, start with getting started …" |
| `<title>Architecture — Isolyn</title>` | `<title>Isolyn architecture: runtime selection, admission and cleanup</title>` |
| "Apache-2.0 licence", "behaviour", "authorised" | "Apache-2.0 license", "behavior", "authorized" |

**Writing guide.** [docs/project/writing-guide.md](../../project/writing-guide.md)
records the description, the voice, the punctuation, the terms, and the
security, performance and search wording, with examples of acceptable and
unacceptable claims. CONTRIBUTING and the documentation index link it.

**For the owner's review:**
- The home page `<h1>` remains the tagline. The product name appears in the
  eyebrow and the title. Changing the `<h1>` would change the accepted design.
- Most bold in the guides and examples is list lead-ins, which the guide
  allows. It was not reduced further.
- `cancelled` stays in prose wherever it names the outcome.

## 7. Verification

**Frozen release.** Checked before the first change and again at `289a30f`.
The tag `v0.1.0` (`a53fdd4`) still points to `e58625d`. The six release assets
have the digests recorded in the M6 acceptance and release notes. The
crates.io checksum is `09e6b0d3…` and the version is not yanked. `src/`,
`Cargo.toml` and `Cargo.lock` are identical to `e58625d`. No file under
`.github/workflows/` changed.

**Local checks.**

- `python3 scripts/url-migration.py --check`: 297 URLs, manifest up to date.
- `scripts/check-benchmark-index.py`: 152 files listed.
- `scripts/test-ci-scope.sh`: passed.
- `python3 -m py_compile` on the changed scripts: no errors.
- Prose scan of every changed file: no em dashes; en dashes only in numeric ranges.

**Website and documentation preview.** Run
[49527698783](https://github.com/aamirabid-org/isolyn/actions/runs/49527698783)
at `289a30f`, with the same build and preview jobs as L2
([evidence](../../benchmarks/m7-prelaunch-preview-49527698783.log)):

- lychee: 6,196 links, 0 errors;
- 215 of the 216 old URLs served, the four exemptions answer 404;
- 61 indexable pages, all in the sitemap;
- no horizontal overflow at 360, 768, 1280 or 1920 px;
- 5 of 5 documentation searches found results;
- axe-core 4.14.1: only the eight minor `aria-allowed-role` findings accepted at L2;
- rollback rehearsal: reverting the 16 commits since L2 began gives the
  pre-L2 tree, with all 296 files equal.

The earlier preview,
[49527236559](https://github.com/aamirabid-org/isolyn/actions/runs/49527236559)
at `e2d70ab`, found two more minor `empty-table-header` findings: the README
table rendered at `/docs/` and the guide's examples table had a blank first
header. `289a30f` names those columns.

**README on GitHub.** The branch README was rendered by GitHub itself, at
`github.com/aamirabid-org/isolyn/blob/m7-prelaunch-content/README.md`. It was
captured in local headless Chrome, signed out, in light and dark color schemes,
at 1280 px and at 500 px. 500 px is the narrowest viewport headless Chrome
allows; no phone was used. In those captures:

- the logo, badges and tables render;
- the architecture diagram follows the color scheme;
- the tables wrap at 500 px, and wide code blocks scroll horizontally.

The captures are kept locally and are not committed.

**Required checks.** Run
[49527701839](https://github.com/aamirabid-org/isolyn/actions/runs/49527701839)
at `289a30f` passed every job and the gate. Because the README is part of the
packaged crate, the change scope was full:

- standard and adversarial suites on AMD64 and ARM64;
- minimum Rust and the packaged crate;
- matched echo;
- the dependency policy.

**Runner use.** Previews used 4 minutes and the Required checks 32: 36 minutes
in all (27 x64, 9 ARM64), billed $0. See the
[ledger](../../project/actions-ledger.md).

**Final wording check (owner condition, 2026-12-15).** The filesystem,
network and cleanup statements were checked against the execution contract,
`gvisor.md` and `src/gvisor/launcher.rs`.

- *Files.* Wasmtime gets no preopened directories. gVisor gets a read-only job
  root that Isolyn generates, and `mounts` is empty. The README and the home
  page described both runtimes as having "no host filesystem", as if the
  mechanism were the same. They now name each runtime's mechanism; the gVisor
  guest does see a filesystem, but only the generated read-only root.
- *Network.* The loopback sentence now also says that loopback inside a gVisor
  sandbox cannot reach the host or any other network. In the native run,
  guest connections to listeners at 127.0.0.1 and at an address assigned only
  inside the worker's namespace both failed.
- *Cleanup.* The cleanup wording already separated the in-memory accounting of
  a running engine from recovery after a restart everywhere. It was not
  changed.

These statements describe configured denials. They are not a certified
guarantee against runtime defects, which the security section and the
limitations already say.

**Not verified.**

- No screen reader was used.
- Search indexing is unknown (§5).
- GitHub's rendering was captured only in Chrome.

## 8. State

Closed. The owner accepted the pre-launch content on 2026-12-15 (UTC), and it
was merged and deployed the same day (§9).

Out of scope, and not started:
- L4, L5, M8 and R2;
- releases, announcements, outreach and search engine submissions;
- repository topic changes.

The R1 research track and its files were not changed by this work. Starting L4
needs the owner's explicit authorization.

## 9. Merge, deployment and owner acceptance

**Owner acceptance, 2026-12-15 (UTC).** The owner accepted the pre-merge
report and authorized the merge, the deployment and this closure. Two
conditions came with it, both met before the merge:
- the README screenshots were archived;
- the wording was checked again (§7, final wording check, commit `88eed3c`).

**Merge.**
- [Pull request #22](https://github.com/aamirabid-org/isolyn/pull/22) was
  fast-forwarded to main at `88eed3c` on 2026-12-15T11:54:00Z.
- Rule suite 5834915163 (`6a04c21` → `88eed3c`) passed. The ruleset is
  unchanged since 2026-12-12. It requires the Required checks, linear history
  and no force push or deletion, and it has no bypass actors.
- No bypass, force push or history rewrite was used.

**Checks at the final head `88eed3c`.**
- Required checks: run
  [49532024692](https://github.com/aamirabid-org/isolyn/actions/runs/49532024692),
  full scope, every job and the gate.
- Preview: run
  [49532014382](https://github.com/aamirabid-org/isolyn/actions/runs/49532014382).
  - 6,230 links, 0 errors.
  - No overflow.
  - 5 of 5 searches found results.
  - Only the eight accepted axe-core findings.
  - Rollback rehearsal of 18 commits, with all 296 files equal.
- Post-merge CI: run
  [49533944210](https://github.com/aamirabid-org/isolyn/actions/runs/49533944210),
  every job passed.

**Deployment.** Run
[49533944142](https://github.com/aamirabid-org/isolyn/actions/runs/49533944142)
produced Pages deployment 8566280100 of `88eed3c`, created
2026-12-15T11:54:23Z. Its artifact has the same 572 files as the final
preview's.

**Production verification, 2026-12-15 (UTC)**
([evidence](../../benchmarks/m7-prelaunch-deployed-49533944142.log)).

| Check | Result |
|---|---|
| Served bytes | All 572 deployed files answer 200 with the artifact's exact bytes |
| Pages and metadata | 61 sitemap URLs, each with its own canonical URL, title, description and Open Graph data. The new titles are live. |
| Structured data | `SoftwareSourceCode`, Isolyn 0.1.0, Apache-2.0. Every URL it names answers 200. |
| robots.txt, sitemap.xml, favicon | Served; robots.txt names the sitemap |
| Not found | Missing paths and the four exempt addresses answer 404 with the website's not-found page |
| HTTPS and domain | http, www and github.io all answer 301 to `https://isolyn.dev/`. TLS 1.3 with a valid certificate. No HSTS header, an accepted L2 limitation. |
| Old addresses | 203 served directly and 90 redirect pages, so 215 of the 216 L1 URLs; 4 exemptions answer 404 |
| Crawl | 255 same-origin URLs from the home page, all 200 |
| Links and anchors | lychee at build: 0 errors, fragments included |
| Layout and search | On production, through a pass-through proxy: no overflow at 40 page widths; 5 of 5 documentation searches found results |
| Content | The home page Wasmtime card, the README-derived diagram and this record's final wording check are live |
| v0.1.0 README links | All 30 links from the release README resolve |
| Release and crates.io links | The GitHub release, the README at `v0.1.0`, docs.rs and the crates.io API answer 200. The crates.io web page answers 404 to a non-browser client, as at L2. |

**README on GitHub after the merge.** GitHub's rendering of `README.md` on
main was captured in light and dark at 1280 px. The text, tables and diagram
render as they did on the branch.

**Screenshots, kept outside the repository** under
`isolyn-evidence/m7-prelaunch/`, each folder with `SHA256SUMS` and
`README.txt`:
- `github-readme-rendering-pr22-289a30f/`: 7 files from the branch. The
  README is byte-identical at `88eed3c`.
- `github-readme-rendering-main-88eed3c/`: 2 files from main.

The 31 L2 production screenshots are unchanged, and all 31 checksums verify.

**Frozen release, rechecked after the merge.**
- Tag `v0.1.0` → `e58625d`.
- The six asset digests are unchanged.
- The crates.io checksum is `09e6b0d3…` and the version is not yanked.
- No new tag, release or package.
- `src/`, `Cargo.toml` and `Cargo.lock` are identical to `e58625d`.

**Runner use.** Pre-launch work used 138 minutes (106 x64, 32 ARM64): 8 for
previews, 97 for Required checks on the pull request, and 33 for merge CI and
deployment. That brings M7 to 1,139 minutes, including the scheduled run.
Billed usage is 0 ms and $0. See the [ledger](../../project/actions-ledger.md).

**Limitations that remain.**
- The L2 limitations accepted on 2026-12-15 still apply.
- Search indexing is unknown.
- No screen reader was used, and full WCAG 2.2 AA compliance is not claimed.
- No physical mobile device was used. The narrowest capture is 500 px in
  headless Chrome.
- The R1 advisory's interpretations are AI-generated and not independently
  human-verified.

## 10. Correction: matched runsc run count, 2026-12-15

The benchmark correction in §2 and the README and website wording that came
from it described the matched runsc benchmark incompletely. The statements
were:

1. **Published at `88eed3c` (§2, §3):** "Across seven matched runs, Isolyn's
   median ranged from 2.2% below to 1.8% above direct runsc. In the six runs
   whose paired samples are kept, no difference was statistically
   detectable." The website said the same of "six earlier matched runs", with
   the release run at "1.7% above" (1.76%, now rounded to 1.8%).
2. **Provisional, never published:** an eight-run version (2.6% below to 1.8%
   above), drafted in the local L4 planning package after the first
   omission was found.
3. **Recorded evidence only:** nine runs, 2.7% below to 1.8% above.
4. **Final:** all 17 completed runs, 2.69% below to 5.81% above.

**Two causes.**
- `scripts/m5-round-tests.py` found the matched datasets by a filename pattern,
  `m*-native-linux-amd64-*-matched.csv`. The two datasets without a run ID in their names,
  `m2-native-linux-amd64.csv` (run 48644320868) and
  `m3-native-linux-amd64.csv` (run 48663732481), predate the run-ID naming
  rule and did not match. Both were committed and cited, but were left out of
  the count without any error.
- Nine completed runs had their matched samples only in GitHub Actions
  artifacts. Their datasets had not been committed or summarized in the
  benchmark documentation. That includes the v0.1.0 run 48844182966, whose
  medians were recorded but whose pairs were not. The records do not explain
  why the other eight were not written up.

**Effect.** The published statement understated the observed range. One of
the unrecorded runs, 48681678003 on M4 development revision `1696e45`,
measured Isolyn's median 5.81% above direct runsc, with an unadjusted exact
Wilcoxon p of 0.034. The other 16 within-run tests did not reach nominal
significance at 0.05.

**Correction.**
- The nine datasets are committed byte for byte from their artifacts, with
  runner metadata. Each matches the SHA-256 of a copy taken on 2026-12-15.
- `docs/benchmarks/m7-native-matched-runsc-inventory.csv` lists the 17 runs
  with provenance. `docs/benchmarks/m7-native-workflow-runs.csv` accounts for
  all 48 native workflow runs.
- The script now names each dataset and its digest. It fails on a missing,
  changed, malformed or unlisted dataset, and CI runs that check and its
  tests.
- The README, the website performance page, `benchmarks.md` (new section
  "All matched runs, M2 to M6") and `m5-competitive.md` now give the 17-run
  range.
- No measurement value was changed. The v0.1.0 release figures (88.8 ms
  against 87.3 ms) are unchanged.

This correction was prepared in the L4 G-R0 step. It has not been
independently reviewed.

## 11. G-R0 merge, deployment and closure, 2026-12-15

**Owner approval, 2026-12-15 (UTC).** The owner approved the G-R0 pre-merge
report for scope A, which reports all 17 completed runs and keeps the v0.1.0
run as the headline. The owner authorized the merge, the deployment and this
closure.

**Final evidence.**
- 48 native workflow runs, each with a recorded reason:
  - 17 completed the matched test;
  - in 11, the native test step failed before it;
  - 5 were comparison runs whose native test step was skipped and that then
    failed;
  - 5 were cancelled during checkout or the build;
  - 10 succeeded with other suites.
- Of the 21 failed or cancelled runs, only the 11 native failures selected
  the matched test.
- 204 matched pairs, 12 per run. Nine datasets were recovered from Actions
  artifacts.
- Range: 2.69% below to 5.81% above direct runsc.
- 16 within-run tests did not reach nominal significance at 0.05. One
  unadjusted p is below 0.05: run 48681678003 at 0.034.
- No pooled estimate and no equivalence claim.

**Validation.**
- `scripts/m5-round-tests.py --check` verifies the 17 listed datasets and 9
  competitor sessions by SHA-256, along with their structure and
  completeness. It also finds any unlisted matched dataset by its content.
- `scripts/test_m5_round_tests.py` has 18 tests. One reproduces the
  original omission.
- Both run in the Change scope job of every CI run.
- An independent mid-rank implementation reproduced every p-value. No
  dataset has ties or zero differences.

**Merge.**
- [Pull request #24](https://github.com/aamirabid-org/isolyn/pull/24) was
  fast-forwarded to main at `14b66ff` on 2026-12-15T15:27:13Z.
- Rule suite 5840431771 (`93ec7f3` → `14b66ff`) passed. Ruleset 29304989 is
  unchanged since 2026-12-12 and has no bypass actors.
- No bypass, force push or history rewrite was used.

**Checks at `14b66ff`.**
- Pull request Required checks: run
  [49572628884](https://github.com/aamirabid-org/isolyn/actions/runs/49572628884),
  full scope (the README is in the crate), every job and the gate.
- Preview: run
  [49572598613](https://github.com/aamirabid-org/isolyn/actions/runs/49572598613).
  - 6,437 links, 0 errors.
  - No overflow.
  - 5 of 5 searches found results.
  - Only the eight accepted axe-core findings.
  - Rollback rehearsal of 20 commits, with all 296 files equal.
- Post-merge CI: run
  [49576041384](https://github.com/aamirabid-org/isolyn/actions/runs/49576041384),
  every job passed.

**Deployment.** Run
[49576040915](https://github.com/aamirabid-org/isolyn/actions/runs/49576040915)
produced Pages deployment 8571975900 of `14b66ff`, created
2026-12-15T15:27:35Z. Its 593 files are identical to the preview's.

**Production verification, 2026-12-15 (UTC)**
([evidence](../../benchmarks/m7-gr0-deployed-49576040915.log)).
- Every one of the 593 files answers 200 with the artifact's bytes. The
  sitemap, canonical links and metadata pass, and genuine 404s and the
  HTTPS redirects behave as before. The live site check found 0 failures.
- All 297 old URLs behave as the manifest says, including the four exempt
  addresses that answer 404.
- All 30 v0.1.0 README links into `docs/` resolve.
- Search, layout and the corrected wording all check out on production:
  - 5 of 5 searches found results;
  - no horizontal overflow at 40 page widths;
  - the 17-run wording appears on the performance page (with the release
    run at 1.8%), in the benchmarks section with all 17 rows and the M4
    note, in `m5-competitive.md`, in this record, and in the README on
    GitHub;
  - both inventories and the recovered datasets are served.

**Release.**
- v0.1.0 is still at `e58625d`.
- All six release assets and the crate checksum (`09e6b0d3`) are unchanged.
  The crate is not yanked, and 0.1.0 is the only version.
- `src`, `Cargo.toml` and `Cargo.lock` are unchanged.
- The README inside v0.1.0 keeps its historical wording.

**Remaining limitations.**
- The cause of the M4 difference is unknown.
- 12 pairs per run gives low power.
- The p-values are unadjusted and retrospective.
- The runs differ in runner, runsc release and revision.
- Full verification logs and the original artifact zips are kept outside
  the repository. They have checksums and their Actions artifact digests
  were verified. The Actions copies expire from 2027-03-10.
- axe-core was run on the preview, not on production; the bytes are
  identical.
- Search engine indexing was not checked.

G-R0 is closed. This correction was prepared and verified in the L4 G-R0
step and has not been independently reviewed.
