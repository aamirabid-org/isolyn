# M7 L2 acceptance: official website and documentation experience

The owner gave L3 final acceptance and authorised L2 on 2026-12-14 (UTC), under the approved [M7 plan](M7_PLAN.md) revision 2, §5 (W2). The authorisation covers implementation and pre-deployment verification only. Production deployment, L4, L5 and M8 are not authorised. L2 closes only after owner acceptance, deployment and live verification.

**State: implemented and verified before deployment; at the pre-merge acceptance gate.** Not merged and not deployed.

## 1. Checkpoint at the start of L2

Checked 2026-12-14 (UTC), before any change.

| Check | Result |
|---|---|
| `main`, local and remote | `4b3c47a`, the accepted L3 checkpoint; working tree clean |
| Branches, pull requests, runs | `main` only; no open pull requests; no run in progress |
| Ruleset | 29304989 "main", active, no bypass actors, `current_user_can_bypass: never`. Rules: deletion, non-fast-forward, linear history, and the "Required checks" status check. Matches [`.github/rulesets/main.json`](../../../.github/rulesets/main.json). |
| Repository settings | Public; merge commits off; Discussions on; homepage `https://isolyn.dev/`; secret scanning, push protection and Dependabot security updates on. Pages: custom domain `isolyn.dev`, HTTPS enforced, built by workflow. Actions: default workflow permissions read, cannot approve pull requests. No change since L3. |
| Alerts and advisories | 0 open Dependabot alerts; 0 repository security advisories |
| Frozen release | Tag `v0.1.0` → tag object `a53fdd4` → `e58625d`. crates.io `isolyn` 0.1.0, checksum `09e6b0d3…eb1f`, not yanked. GitHub pre-release, not draft, six assets with their M6 digests, uploaded 2026-12-11 18:29 UTC. `src/`, `Cargo.toml` and `Cargo.lock` identical to `e58625d`. |
| Brand assets | `docs/assets/brand/` identical to `e58625d` |
| Ledger | Reconciled to **782 runner minutes (579 x64, 203 ARM64), $0**, by adding runs 49362891422, 49365153943 and 49365153928 ([ledger](../../project/actions-ledger.md)) |

## 2. The weekly dependency schedule

Investigated, report only; nothing was changed.

| Question | Finding |
|---|---|
| Configuration | `deps.yml` has `schedule: cron "17 6 * * 1"` (Mondays 06:17 UTC), added on 2026-12-11 in `401b06a`. The file last changed on 2026-12-12 in `f3d93d0`, which replaced its push trigger with `workflow_call`. The cron expression is valid and the workflow is on the default branch. |
| Workflow state | `active` |
| Scheduled runs | The repository has never recorded a `schedule` event. Every `deps.yml` run since 2026-12-11 came from a push, a manual dispatch or a call from CI. |
| Occurrences due | One: Monday 2026-12-14 06:17 UTC. It did not run. |
| Repository restrictions | None found. Actions are enabled, the repository is public and active, and the workflow is not disabled. |
| Dependency security | Not a failure: `cargo deny` and `cargo audit` pass in every full CI run, the latest in 49365153943 on `main`. |

**Interpretation.** One missed occurrence is consistent with GitHub's documented best-effort scheduling, which can delay or drop scheduled runs, especially for a workflow whose schedule is new. From the repository alone this cannot be told apart from a GitHub-side restriction; only GitHub support could say. **Recommendation:** observe the next occurrence, Monday 2026-12-21 06:17 UTC, before changing anything. Dependency policy and the scheduled workflow are unchanged.

## 3. Architecture

Option A of the [M7 plan](M7_PLAN.md#5-w2--website-option-a-minimal) §5.1. One GitHub Pages deployment serves both parts:
- the website at `https://isolyn.dev/`;
- the documentation at `https://isolyn.dev/docs/`.

| Part | Source | Built by |
|---|---|---|
| Website, at `/` | Hand-written HTML and CSS in [`website/`](../../../website/), with a shared header, footer and head metadata in `website/_partials/` | [`scripts/build-site.py`](../../../scripts/build-site.py), Python standard library only |
| Documentation, at `/docs/` | `docs/` and the root community files, as before | [`scripts/build-docs-site.py`](../../../scripts/build-docs-site.py) and the pinned mdBook 0.5.4 (`site-url = "/docs/"`). [`docs/theme/isolyn.css`](../../theme/isolyn.css) adds the brand colours. |
| Old addresses | [`URL_MIGRATION.tsv`](URL_MIGRATION.tsv) | `build-site.py` writes redirect pages and copies |
| `sitemap.xml`, `robots.txt`, `favicon.ico` | Generated | `build-site.py` |

What the build does not add:
- JavaScript on the website;
- web fonts, a framework, Node.js or any new dependency;
- analytics, cookies or tracking;
- a new hosting provider or DNS change.

The domain, HTTPS enforcement, the `www` redirect and the apex canonical address are unchanged.

[`scripts/build-pages.sh`](../../../scripts/build-pages.sh) is the single build and check sequence. CI (`ci.yml`, scope job) and the Pages workflow (`pages.yml`) both run it, replacing two copies of the same commands. `keep-legacy-assets.py` is removed (§6).

### Pages workflow

| Job | When | Permissions | Purpose |
|---|---|---|---|
| Build the site | Every run | `contents: read`, `pages: read` | `build-pages.sh`, then upload the Pages artifact |
| Deploy to GitHub Pages | Only `refs/heads/main` (new explicit guard) and the `github-pages` environment, which already allowed only `main` | `pages: write`, `id-token: write` | Unchanged |
| Preview, accessibility scan and rollback rehearsal | Only when the ref is not `main`, by manual dispatch | `contents: read` | Screenshots, layout and accessibility checks, and the rollback rehearsal on the built artifact. Uploads the `site-preview` workflow artifact. Nothing is published. |

## 4. Design and content

**Design.** Minimal and technical:
- brand navy `#0F172A`, with teal `#0F766E` for text in light mode, `#2DD4BF` for text in dark mode, and the brand teal `#14B8A6` for decoration only, since it fails AA as text on white;
- the existing logo, favicon and social preview;
- system fonts; light and dark modes from the reader's setting;
- a skip link and visible focus styles; 44 px touch targets in the navigation;
- reduced-motion and print rules.

The website has no gradients, animation, stock images, testimonials or statistics that the documentation does not support. The architecture diagram is the documentation's `docs/assets/architecture.svg`, recoloured for both modes with the same 36 labels.

**Navigation:** Overview, Architecture, Documentation (`/docs/`), Examples, Performance, Security, GitHub.

| Page | Content | Sources |
|---|---|---|
| `/` | The specified title and tagline, and the experimental pre-release notice. Get started, Documentation and GitHub actions. The crate commands that CI runs, with their abridged result. Then: the problem; how it works, with the diagram; the two runtimes with their caveats; ten capabilities; E1–E3; measured overhead with conditions; the security notice; open-source links. Schema.org `SoftwareSourceCode` data, holding only facts in the repository. | README, architecture, gVisor reference, limitations, examples guide, benchmarks |
| `/architecture/` | Components, interfaces, the life of a request, the runtime boundaries table, out of scope | [Architecture](../../architecture/architecture.md), [execution contract](../../reference/execution-contract.md) |
| `/examples/` | CLI, HTTP and Rust snippets taken from the repository's examples; E1, E2 and E3; where each is verified: CI, by hand on macOS, or not verified (E2 on Linux ARM64) | [Integration examples](../../guide/examples.md), `examples/embed.rs`, `docs/api/examples/curl.sh` |
| `/performance/` | Overhead from the release-revision runs 48843753880 and 48844182966: 113 µs as the median of 300 paired differences; nsjail named as a different isolation model. The comparison with Extism, nsjail and OpenSandbox. How to read the numbers. Stage B durations are not used. No new benchmark was run. | [Benchmarks](../../performance/benchmarks.md), [competitive comparison](../../performance/m5-competitive.md) |
| `/security/` | The experimental notice; what is trusted; what is enforced; why the two boundaries are not equivalent; the local-only HTTP service; how cleanup failure was tested; dependencies and releases; how to report | [Threat model](../../security/threat-model.md), [verification matrix](../../security/security-verification.md), SECURITY.md |
| `/404.html` | Not-found page, `noindex` | — |

Each performance figure on the website links to its conditions, run or evidence page. The home and security pages state that Isolyn has not been independently reviewed.

**Documentation.** Changes to the README and [documentation index](../../README.md):
- the four L3 guides (getting started, integration examples, troubleshooting, reproducing the benchmarks) are now in the README's documentation table and at the top of the index;
- the README links the website and `/docs/` separately.

The [website plan](../../project/website-plan.md) has a dated clarification; its 2026-12-11 text is unchanged.

## 5. Information architecture and URL migration

| Inventory | Source | URLs |
|---|---|---|
| [`LEGACY_URLS.txt`](LEGACY_URLS.txt) | Crawl before L1 (2026-12-12) | 216 |
| [`L2_URL_INVENTORY.txt`](L2_URL_INVENTORY.txt) | Deployed artifact of run 49365153928 at `4b3c47a` (`artifact.tar` SHA-256 `e62117b2…8175`). Every file, plus `/`, with its SHA-256. A live crawl the same day reached 270 of them and nothing else. | 297, including those added in L1 and L3 |
| [`URL_MIGRATION.tsv`](URL_MIGRATION.tsv) | Both lists, with [`PATH_MANIFEST.tsv`](../PATH_MANIFEST.tsv) for pages L1 moved. Generated by [`url-migration.py`](../../../scripts/url-migration.py); CI checks it is current. | 297 |

| Action | URLs | Result |
|---|---:|---|
| `landing` | 3 | `/`, `/index.html` and `/404.html` are website pages. The documentation home is `/docs/`. |
| `redirect` | 90 | A redirect page at the old address points to the page under `/docs/`, through the L1 manifest for pages that moved. Each target is a real page, never another redirect: no chains, no loops. |
| `copy` | 171 | Every non-page file, such as schemas, example configurations, evidence, images and downloads. The same bytes stay at the old address and also appear under `/docs/`. |
| `kept` | 1 | `/searcher-09f2665d.js`: the rebuild changes it under the same name, so its pre-L2 bytes are kept in `website/_legacy/` (§6) |
| `hashed` | 26 | mdBook theme files named by a content hash. The old address serves the file only if its bytes equal those served before L2; the build fails otherwise. |
| `generated` | 2 | Fonts, under the same rule |
| `exempt` | 4 | The four owner-approved exemptions, each with its reason in the manifest. They answer a genuine 404 (§6). |

**Redirect pages.** GitHub Pages cannot send HTTP redirects, so these are HTML pages, not HTTP 301 or 302 responses. Each page has:
- `location.replace(target + location.hash)`, which keeps the fragment;
- a `meta refresh`, which loses the fragment;
- a canonical link to the target;
- `noindex`;
- a plain link for readers without JavaScript.

A path that never existed gets GitHub Pages' 404 status with the website's not-found page. There is no catch-all page.

**Conflicts resolved.**
- **Root `index.html`.** It was mdBook's copy of the first chapter and is now the website home. The book's own copy is `/docs/index.html`, the same as `/docs/introduction.html`; both name `/docs/` as canonical.
- **Root `404.html`.** It is now the website's not-found page. mdBook's own is at `/docs/404.html`, marked `noindex`.

**Anchors.** Redirect pages carry the fragment through with JavaScript. lychee checks every fragment of every page in the built site, including the website's links into `/docs/`.

**Unchanged.** Schema `$id` values are GitHub URLs and do not depend on the site. ADR, security and evidence pages keep their paths under `/docs/`, and their old addresses redirect.

## 6. Hashed assets

mdBook names a theme file by the first eight hex digits of its content's SHA-256. Two of its files are rewritten after naming, so for them the name does not match the content even in mdBook's own output: `searcher-*.js` and `fonts/fonts-*.css`. L2 therefore judges "original bytes" by the SHA-256 recorded for every pre-L2 file in `L2_URL_INVENTORY.txt`, not by the name.

**Finding, existing since L1.** In L1 to L3, `/toc-e35b3f83.js` served the bytes of `toc-7e539e4a.js` (SHA-256 `7e539e4a…`). That was other content under a historical content-hashed name, put there by `keep-legacy-assets.py`. The rollback rehearsal reproduces it: `keep-legacy-assets: /toc-e35b3f83.js now serves the current toc-7e539e4a.js`.

L2 stops it:
- an old content-hashed address is served only with its exact pre-L2 bytes, or not at all;
- `keep-legacy-assets.py` is removed;
- `check-legacy-urls.py` fails the build on any other outcome.

| Address | In `LEGACY_URLS.txt` | L2 |
|---|---|---|
| `/toc-e35b3f83.js` | Yes | **Exempt, 404.** The exemption approved at L1 ([L1 record §3.2](M7_L1_ACCEPTANCE.md#32-outstanding-limitations), [L3 record §12](M7_L3_ACCEPTANCE.md#12-closure)). Its original bytes were not kept, and nothing links to it once every old page is a redirect page. |
| `/searcher-09f2665d.js` | Yes | Kept with its pre-L2 bytes, SHA-256 `7ae0182e…7043`, from `website/_legacy/` |
| `/searchindex-449b4964.js`, `/toc-7e539e4a.js`, `/book.toml` | No: added to the site after the L1 crawl | **Exempt, 404; approved by the owner on 2026-12-14 (UTC)** for these three paths only. The rebuild changes their content: the search index and the navigation change, and `book.toml` now sets `site-url`. Keeping the old search index would add a 3.8 MB generated file to the repository. Only old pages referred to them, and those are now redirect pages. |

All 215 other legacy addresses are served.

**Enforcing the exemptions.** The manifest marks the four addresses `exempt`, each with its reason. The build and `check-legacy-urls.py` enforce the list:
- an exempt address must be absent from the site;
- no page in the site may refer to an exempt address, checked by resolving every `href` and `src`;
- any other old address that would change or disappear fails the build, so the list cannot grow silently.

The live check expects a 404 for each exempt address.

**Checked before merging:**
- **Release.** No file in the v0.1.0 tree refers to these names, apart from the old build script, which writes `book.toml`. The release notes' only isolyn.dev link is the home page.
- **Search and navigation.** On the artifact of run 49381849169, rendered in Chrome, five documentation searches each returned results (`gvisor`, `cleanup_failed`, `quarantine`, "getting started", "threat model"), and the sidebar held 62 links. The preview now repeats this check in `search.tsv`. The artifact's checksums for content-hashed names are in the [evidence log](../../benchmarks/m7-l2-preview-49381849169.log).

## 7. Verification

**Pre-deployment preview:** run [49381849169](https://github.com/aamirabid-org/isolyn/actions/runs/49381849169), at `d399236` on `m7-l2-website`, by manual dispatch. Evidence is in [`m7-l2-preview-49381849169.log`](../../benchmarks/m7-l2-preview-49381849169.log). The screenshots and full axe-core results are in the run's `site-preview` artifact, kept for 30 days.

| Check | Tool | Result |
|---|---|---|
| Build | mdBook 0.5.4 (SHA-256 pinned), `build-site.py` | 5 website pages; 54 documentation pages in the sitemap; 567 files (566 in the Pages artifact, which leaves out `.nojekyll`) |
| Links and anchors | lychee 0.24.2 (SHA-256 pinned), offline, fragments included | 5,788 links, 4,162 OK, **0 errors**; 1,626 external links excluded, not fetched |
| Old addresses | `check-legacy-urls.py` | 297 URLs checked against the manifest. **215 of the 216 legacy URLs are served;** `/toc-e35b3f83.js` is the approved exemption. Every redirect points to its manifest target: no chain, `noindex`, canonical correct, agreeing with the L1 manifest. Every copy is byte-identical to its source and to its `/docs/` copy. |
| v0.1.0 README | `check-legacy-urls.py --release v0.1.0` | 30 links to `docs/`, 22 distinct targets (with three section anchors), all resolve. Of its 191 files under `docs/`, 159 are at their path and 32 moved as the manifest records. The earlier count of 20 was distinct targets without the two `srcset` logo links. |
| SEO and metadata | `check-site.py` | 59 indexable pages, each with: `lang`, one `<h1>`, a unique title and description, a canonical URL, Open Graph title, description, URL and image, and `twitter:card` `summary_large_image`. 4 `noindex` pages. 90 redirect pages, all `noindex`. No `http://` resources. Skip link and `:focus-visible` outline present. Experimental notice on the home and security pages. |
| Sitemap and robots | `check-site.py` | `sitemap.xml` lists exactly the 59 canonical pages: no redirect, `noindex` or missing page. Its structure follows the sitemap protocol (`urlset`, `url`, `loc`, absolute HTTPS); it was not validated against the XSD. `robots.txt` allows everything and names the sitemap. |
| Layout | `site-preview.py`, Chrome for Testing 159.0.8154.59 headless shell (SHA-256 pinned, and Google's object MD5) | **No horizontal overflow** on any of 10 pages at 360, 768, 1280 and 1920 px (40 combinations) |
| Accessibility | axe-core 4.14.1 (npm integrity SHA-512 checked) in the same browser, 10 pages, light and dark | **8 violations, all minor and all one rule:** `aria-allowed-role` on mdBook's sidebar toggle (§9). None critical, serious or moderate. The first preview found 40; the fixes are in §9. |
| Rollback rehearsal | `rollback-rehearsal.sh` | Reverting the 9 L2 commits gives `4b3c47a`'s tree exactly. Building it as that revision's workflow did gives **all 296 files equal to the deployed site**, by SHA-256. |

Local checks on the macOS host, with Python and the installed Google Chrome (no downloaded binary was run):
- the website build and its checks against the deployed book;
- `url-migration.py --check`, `check-benchmark-index.py` and `test-ci-scope.sh`;
- fault injection into both checkers: a missing `noindex`, a missing `<h1>`, a broken root link, a removed target and a wrong redirect target were each reported.

## 8. Screenshots

31 captures, listed with their SHA-256 in the evidence log, in the `site-preview` artifact of run 49381849169:
- **homepage:** desktop light and dark (viewport and full page), wide 1920 px, tablet 768 px (viewport and full page), mobile 360 px (light viewport and full page, dark viewport);
- **pages:** keyboard focus on the skip link; the architecture diagram in light and dark; the security notice; full pages of architecture, examples, performance (also at 360 px) and security (dark); the examples code; the not-found page;
- **documentation:** the documentation landing page in light and dark; a documentation page in light, dark and at 360 px; mobile navigation with the sidebar open;
- **without JavaScript:** a documentation page, the home page at 360 px, and a legacy redirect page.

Narrow widths are rendered in an iframe of exact CSS width, because headless Chrome will not make a window narrower than about 500 px. Pages without JavaScript are rendered in a sandboxed iframe without `allow-scripts`. That capture shows the redirect page's fallback link; it does not show whether the meta refresh fires. Linux renders the system font stack with its own fonts, so text there looks different from macOS or Windows.

## 9. Accessibility

Target: WCAG 2.2 AA. **Full compliance is not claimed.** The checks are automated scans, layout measurement and screenshots. There was no screen-reader test and no manual keyboard walk-through by a person.

Fixed after the first preview, which found 40 violations:

| Finding | Where | Fix |
|---|---|---|
| Scrolling regions not focusable | Website code blocks and tables; docs code blocks and tables | `tabindex="0"`; website regions also have a label |
| Empty table header | `/architecture/`; the README's platform table | Header text added |
| `aria-expanded` and `aria-label` not allowed on a `<label>` (critical and serious) | mdBook's sidebar toggle, on every docs page | `role="button"`, added by `build-site.py` |
| Content outside landmarks | mdBook's menu bar | `role="banner"` |
| Links distinguished only by colour (dark) | Docs text | Underlined |
| Contrast 4.46:1 (dark) | highlight.js Tomorrow Night red `#cc6666` | `#e58c8c`, 6.66:1 |
| Duplicate landmark name | `/examples/` | Distinct label |

**Accepted finding** (owner, 2026-12-14 UTC, as documented technical debt):

| | |
|---|---|
| Rule | axe-core 4.14.1 `aria-allowed-role` |
| Severity | Minor |
| Element | `<label id="mdbook-sidebar-toggle" role="button" class="icon-button" for="mdbook-sidebar-toggle-anchor" …>`, in mdBook's menu bar on every documentation page |
| Cause | mdBook gives the label `aria-label` and a script-set `aria-expanded`. Both are invalid on a plain `<label>` (critical and serious findings). `role="button"` makes them valid, but ARIA in HTML does not allow a role on `<label>`. |
| Reproduce | `scripts/site-preview.py --axe axe.min.js` on the built site, or axe-core in a browser on any `/docs/` page |

**Keyboard behaviour of the sidebar (measured, inherited from mdBook).** The toggle and its checkbox cannot take keyboard focus: the label has no tab stop, and the checkbox is `display: none`. In Chrome at 768 px, on the CI-built artifact:
- the sidebar starts closed (`display: none`);
- focusing the toggle fails (`tabIndex` −1);
- the first tab stops are the theme and search buttons.

mdBook opens the sidebar by default only from 1080 px, and has no keyboard shortcut for it. Below 1080 px a keyboard-only reader cannot open the sidebar. That has been true of the live site since L1, and L2 does not change it.

**Mitigation in L2, without JavaScript and without changing mdBook's files.** The first tab stop of every documentation page is a link, shown on focus, to the documentation index, which lists every page. Every documentation page is therefore reachable from the keyboard at any width, through that index, search, and the previous and next links. Documentation content is not blocked.

**Not verified:** operation of the sidebar with a screen reader. With `role="button"`, screen readers should expose the toggle as a button that their activation command clicks, but no screen reader was used.

Scans ran at 1280 px on 10 pages. The other 49 documentation pages share mdBook's frame and theme, but their content was not scanned.

## 10. Security and permission review

- **Permissions.** No workflow gained a permission. `pages.yml` keeps `permissions: {}` at the top. Deploy is limited to `main` twice: by the new `if` guard and by the environment's branch policy. The preview job is `contents: read`. `ci.yml` is unchanged at `contents: read`.
- **Secrets and credentials.** No secret is used. Every checkout has `persist-credentials: false`.
- **Actions.** No new third-party action. `download-artifact` and `upload-artifact` were already used, pinned to the same SHAs.
- **Downloads.** Each is checked before use: mdBook and lychee by SHA-256; Chrome by SHA-256 and Google's MD5; axe-core by the npm registry's SHA-512. Chrome runs with `--no-sandbox`, because the runner's AppArmor policy restricts the user namespaces its sandbox needs. It renders only this site, served on 127.0.0.1, in a disposable runner.
- **Engine and release.** No engine, manifest or lockfile change. No new product or website dependency: the build uses the Python standard library.
- **Settings.** No repository, ruleset, Pages, DNS or environment setting was changed.

## 11. Deployment, post-deployment checks and rollback (proposed; nothing is deployed)

**Deployment**, after owner acceptance only:
1. Fast-forward `main` to the reviewed pull request head, through the pull request and the "Required checks" gate.
2. The push to `main` runs `pages.yml`: build, then deploy.

**Post-deployment checks:**
- `check-legacy-urls.py --site https://isolyn.dev`: every manifest URL answers 200 or, if exempt, 404, and every redirect target answers 200;
- a crawl with `crawl-site.py https://isolyn.dev/`;
- a path that does not exist answers 404;
- `www` and the `github.io` address redirect to the apex;
- HTTPS is enforced;
- `sitemap.xml` and `robots.txt` are served;
- the frozen release is unchanged;
- one manual social-card check after deployment (plan §5.4).

**Rollback:** a pull request that reverts the L2 commits on `main`, through the same gate. The merge deploys the previous site. The rehearsal (§7) shows that this gives back the pre-L2 site, file for file. No force-push and no bypass.

## 12. Frozen release

Unchanged, checked at the checkpoint (§1):
- tag `v0.1.0` → `a53fdd4` → `e58625d`;
- crate checksum `09e6b0d3…eb1f`, not yanked;
- six assets with their digests and original upload times.

`src/`, `Cargo.toml` and `Cargo.lock` are identical to `e58625d` on the L2 branch. No release was made.

## 13. Limitations and owner decisions

**Owner decisions, 2026-12-14 (UTC):**
- the three exemptions in §6 are approved, for those paths only;
- the mdBook finding in §9 is accepted as technical debt;
- the merge and production deployment are authorised once the pre-merge conditions (§14) are met.

**Limitations:**
- Redirects are HTML pages, not HTTP redirects. Without JavaScript the fragment is lost.
- Accessibility is checked by automation, captures and one measured keyboard test (§9). No screen reader was used. The documentation sidebar cannot be opened from the keyboard below 1080 px; the index link is the keyboard route.
- Screenshots come from one engine, Chromium.
- The sitemap is checked structurally, not against the XSD.
- `/docs/book.toml` records the CI build path, as the site did before.
- Changes under `website/` run full CI, because `ci-scope.sh` does not treat them as documentation. Adding them would need a separate decision.
- The preview artifact expires after 30 days.
- The weekly dependency schedule (§2) is unresolved.

## 14. Pre-merge conditions (owner, 2026-12-14 UTC)

**Cleanup-failure wording, corrected.** The website said "the result is `cleanup_failed`". The engine and the API work differently:
- **Reported outcome:** the result's `outcome` becomes `infrastructure_error`.
- **Cleanup status:** `error.code` is `cleanup_failed`.
- **Original outcome:** `original_outcome` keeps the execution's own outcome, such as `cancelled` or `timed_out`.
- **Worker:** the worker is retired and quarantined.
- **Capacity:** its admission slot stays charged until a new engine starts.

Sources:
- `report_json` and `backend_error` in `src/cli/wire.rs`, and `Report::outcome` in `src/engine.rs` (read, not changed);
- the schema's `original_outcome`;
- [execution contract](../../reference/execution-contract.md);
- the [M5 cleanup fault verification](../../reference/gvisor.md#m5-cleanup-fault-verification): `cancelled` or `timed_out` kept, one slot retained after the leftovers were removed.

The home, architecture and security pages now say this. The examples page already said the examples only simulate the case.

**Other claims, re-checked against the evidence:**
- **Figures.** Every figure on the website matches its source: 122.3 and 121.9 µs, the +113 µs paired median, and the 259.0 and 145.5 µs path medians are in the run 48843753880 log. 88.8 and 87.3 ms are in the run 48844182966 log. The nsjail ≈5 ms against ≈100 ms, OpenSandbox 5–9×, and ≈12.5 and ≈260 MiB figures are in the M5 comparison.
- **Compilation time.** The 49–113 ms figure comes from M5 §1.4, and its link now points there instead of the general benchmarks page.
- **Platforms.** The claims match the README's platform table and the L3 verification matrix.
- **gVisor hardening.** The claims (read-only root, no host mounts, empty capabilities, non-root UID, no network) match the [gVisor reference](../../reference/gvisor.md).

## 15. State

The pull request is open for review. **Not merged and not deployed.** L2 closes only after owner acceptance, deployment and live verification. L4, L5, M8 and the R0 research track are untouched.
