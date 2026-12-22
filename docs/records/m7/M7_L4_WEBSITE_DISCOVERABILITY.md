# M7 L4 website discoverability

<!-- description: The M7 L4 website discoverability work: audit of isolyn.dev, search and answer-engine changes, the new questions page, validation, and how visibility is measured in L5. -->

**Scope.** On 2026-12-21 (UTC) the owner extended gate L4 with a website
discoverability workstream covering search engines, answer engines and AI
assistants (SEO, AEO and GEO). It is part of L4, not a new milestone. It
changes the website only: the engine, the releases, the README and the
documentation pages are unchanged. The pull request was rebased onto `main`
after 0.1.1 was published (PR #34). The new questions page and `llms.txt`
therefore describe 0.1.1, as the rest of the site does. The owner accepted the assessment and
approved the changes on 2026-12-21.

## 1. Audit of the live site, 2026-12-21

The technical base from L2 was sound.
- **Sitemap:** all 61 sitemap URLs returned 200.
- **Per-page metadata:** each page has one `<h1>`, a self-canonical URL, a
  unique title and description, and Open Graph metadata.
- **Redirects:** `http://`, `www.` and the GitHub Pages address redirect to
  `https://isolyn.dev/`.
- **Crawling:** `robots.txt` allows all crawlers.
- **No JavaScript needed:** no page needs JavaScript to show its text.

The gaps found:
- no page answered the common questions directly;
- the home page did not say in plain words what Isolyn is or whom it is for;
- five descriptions ran past 200 characters;
- there was one structured-data block;
- there was no Bing verification.

PageSpeed Insights could not be run (its anonymous quota returned HTTP
429), so no Lighthouse or field Core Web Vitals figures were recorded. The
pages are small and static: the home page is about 6 KB compressed, with no
scripts or web fonts.

The raw baseline is kept outside the repository with the L4 evidence.

## 2. Owner decisions, 2026-12-21

| # | Decision |
|---|---|
| 1 | Keep allowing all search and AI crawlers; `robots.txt` is unchanged |
| 2 | Keep the questions page, structured data, `llms.txt`, navigation and metadata changes |
| 3 | Present the approved AI-assistance disclosure verbatim, as a statement from the founder and maintainer |
| 4 | Defer IndexNow |
| 5 | A separate pull request from the L4 closure pull request |
| 6 | Pages preview, full build, link, accessibility and Required checks within the existing M7 budget |
| 7 | Open the website pull request; merge only after the owner reviews the preview and validation results |
| 8 | The owner completes the Google Search Console and Bing Webmaster Tools account steps |
| 9 | L5 tracks indexing, search visibility, referrals and genuine engagement separately |
| 10 | Benchmark text keeps runtime boundaries, execution lifecycles and measured performance distinct |

## 3. Changes

| Page or file | Change |
|---|---|
| `/faq/` (new) | "Questions about Isolyn". Each question is answered briefly and then in detail, with a link to the page that documents it. The questions cover: what Isolyn is; who it is for; how the runtimes differ (boundary, workload, lifecycle, limits); policy-driven selection; why a request is refused rather than run elsewhere; outcomes and cleanup; platforms; installation; what the benchmarks show and do not show; comparisons; network access; production readiness; and how Isolyn was developed |
| `/` | New title and description. The tagline and product description are kept exactly, followed by a two-sentence definition. Also added: a "Who it is for" paragraph that also says what Isolyn is not for; a sentence on refusal; and a `WebSite` node with `sameAs` links to crates.io, docs.rs and GitHub alongside the existing `SoftwareSourceCode` |
| `/architecture/`, `/examples/`, `/performance/`, `/security/` | Descriptions shortened to about 160 characters, same meaning |
| Header | "FAQ" in the main navigation |
| `/llms.txt` (new) | An optional index of the key pages, carrying the experimental notice |
| `site.css` | A style for the quotation on the questions page |
| `scripts/site-preview.py` | The questions page is added to the preview's screenshots, overflow scan and axe-core scan |

**Considered and not added:**
- `SoftwareApplication` markup: Google's software rich result needs ratings
  or reviews, and Isolyn has none.
- `Article`: no page is an article.
- `BreadcrumbList`: the website is one level deep.
- `FAQPage` markup: Google limits FAQ rich results to well-known government
  and health sites.
- Sitemap `lastmod`: not computed accurately today.
- IndexNow: deferred.

**No guarantee is implied.** Crawler access, structured data and
`llms.txt` make the content readable. None of them guarantees indexing,
ranking or citation by any search engine or AI system.

## 4. Validation

**Local, before the pull request:**
- The website pages were assembled with `scripts/build-site.py`'s own
  functions, and `scripts/url-migration.py --check` passed.
- Markup, JSON-LD, headings, metadata, skip links and alt text were checked,
  with no errors.
- All 60 root-relative link and fragment targets resolve.
- The pages render correctly in headless Chrome at 1280 and 500 px.
- The home page grew by 0.37 KB compressed; the questions page is 6.0 KB.

**On the pull request:** the full build with the pinned mdBook and lychee,
`check-site.py`, and the preview's axe-core and overflow scans at 360 px
(light and dark), plus the Required checks. The results are recorded in
§5 before merge.

## 5. Pull request results

**First head, `4f2ba06` (2026-12-21):**
- **Preview** [50796373635](https://github.com/aamirabid-org/isolyn/actions/runs/50796373635):
  - lychee found 0 errors;
  - 0 page widths overflow;
  - the 8 known axe-core findings remain, with none new on `/faq/`.
- **Required checks** [50796433684](https://github.com/aamirabid-org/isolyn/actions/runs/50796433684):
  failed only in `cargo-deny`, on the three Wasmtime 48.0.11 advisories
  published on 2026-12-17. That failure is unrelated to the website. It was
  resolved by the security maintenance release 0.1.1
  ([record](M7_SECURITY_MAINTENANCE_0.1.1.md)).

**Rebased head:** after PR #34, the branch was rebased onto `main`.
- Conflicts in the record indexes and the home page were resolved by
  keeping both sides.
- The new pages were moved to 0.1.1.
- The results of the rebased head, its merge and the deployment are
  recorded in the L4 acceptance record, which the L4 closure pull request
  adds.

## 6. Indexing after deployment

**Submission.** The owner reported on 2026-12-21 that they had completed the
Google Search Console and Bing Webmaster Tools submission steps. The
assistant has no access to either account; this is the owner's statement.

**Coverage.** Indexing is not confirmed. It is confirmed only by the
exported reports, and it is recorded separately from submission.

**Requests after deployment.** The submission came before this change was
deployed, so indexing is requested again, once, for:
- `https://isolyn.dev/faq/` (new);
- `https://isolyn.dev/` (new definition, audience and structured data).

The other changed pages are left to the sitemap. Their changes are a
shorter description or a 0.1.1 install line. They are:
- `https://isolyn.dev/examples/`, `/security/`, `/architecture/` and
  `/performance/`;
- `https://isolyn.dev/docs/guide/getting-started.html` and
  `/docs/guide/compatibility.html`.

`https://isolyn.dev/llms.txt` is not a page for indexing.

The steps:
1. Verify the live site with `scripts/verify-live-site.py`. Confirm that
   `/faq/` and `/llms.txt` return 200, that `/faq/` is in `sitemap.xml`, and
   that every earlier URL still resolves.
2. **Google Search Console (owner):** confirm the domain property (the DNS
   verification record exists), submit `https://isolyn.dev/sitemap.xml`,
   request indexing of `/` and `/faq/`, and export the first Pages and
   Performance reports.
3. **Bing Webmaster Tools (owner):** add the site, preferably by importing
   it from Search Console, and submit the sitemap.
4. Take a visibility snapshot one week later.

## 7. Measurement in L5

Discoverability is measured at the existing L5 checkpoints, in four
separate groups. None of them is counted as adoption:
- **Indexing:** pages indexed, from Search Console and Bing reports
  exported by the owner. `site:` searches are not counts.
- **Search visibility:** impressions, clicks and queries from Search
  Console. Also a fixed set of ten queries, run in one search engine and one
  AI assistant and recorded with date and tool. One answer from one model
  is not evidence of consistent visibility.
- **Referrals:** GitHub traffic referrers. The site has no analytics.
- **Genuine engagement:** questions, reported trials, integrations and
  repeat usage, classified as in the adoption record.

## 8. Search appearance (2026-12-22)

The owner asked for a focused review of how isolyn.dev can appear in
Google: site name, favicon, description, sitelinks and images. The review
followed Google Search Central's guidance on site names, favicons,
sitelinks and the robots meta tag, and compared against one reference site.

**Already in place, no change:**
- **Favicons:** SVG and ICO (16, 32, 48, 64 px; Google asks for a square
  multiple of 48 px), linked from every page and fetchable by Googlebot.
- **Site name:** WebSite structured data on the home page names the site
  "Isolyn" at `https://isolyn.dev/`, consistent with `og:site_name` and
  every title.
- **Pages:** all 64 indexable pages have:
  - unique titles and descriptions, with no generic or repeated titles;
  - self-canonical URLs, all in the sitemap;
  - exactly one H1;
  - Open Graph metadata with a 1280 × 640 image.
- **Links:** every target page (Getting started, Documentation,
  Performance, Security, Examples, FAQ) is linked from the home page with
  descriptive anchor text.

**Changed** (pull request, after validation):
- **Image previews:** `<meta name="robots" content="max-image-preview:large">`
  on every indexable page. It allows large image previews; `check-site.py`
  now requires it. Noindex pages are unchanged.
- **Navigation:** "Get started" in the main navigation, linking the
  existing getting-started guide. It was the only target page not in the
  navigation.
- **Descriptions:** the questions and security pages, two target pages,
  were shortened to 145 and 154 characters, with the same content.

**Not changed, and why:**
- **Breadcrumb markup:** the site is two levels deep, and Google already
  derives the displayed path from the URL.
- **Organization markup:** there is no organization behind the project to
  describe.
- **`twitter:image`:** X falls back to `og:image`.
- **Keywords meta:** search engines ignore it.
- **Separate landing pages and extra content:** not created.

**What markup cannot do:**
- Sitelinks are chosen automatically by Google, and there is no markup for
  them.
- Site names and favicons appear once Google has recrawled the home page.
- The bare query `isolyn` is shared with two unrelated products, so a
  branded result for it depends on Google associating the name with this
  site.

Nothing here guarantees sitelinks, rankings or an AI Overview. The baseline
of 2026-12-22 and later observations are kept with the L5 snapshots.
