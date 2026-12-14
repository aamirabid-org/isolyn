# Website plan

Status: approved on 2026-12-11 for v0.1.0: the existing mdBook site on GitHub Pages. No Astro, no separate website repository, no frontend dependencies and no new hosting. A product landing site is deferred to M7. Nothing has been registered or deployed yet. This plan uses no backend, no database and no paid infrastructure, except an optional domain if the owner decides to register one.

> **Clarification, 2026-12-14 (UTC), M7 L2.** This plan is kept as written for v0.1.0. What happened since:
> - **Domain.** `isolyn.dev` was registered and has served the site over HTTPS since M6. `www.isolyn.dev` and the `github.io` address redirect to it. The "nothing has been registered or deployed yet" sentence above describes 2026-12-11.
> - **Landing site.** The owner chose option A, extended: hand-written static HTML and CSS in [`website/`](../../website/), with no Astro, Node.js toolchain, framework or JavaScript. Option B's Astro recommendation below was not taken. mdBook stays, and moves under `/docs/`. One GitHub Pages deployment serves both.
> - **Pages.** The site has Overview, Architecture, Documentation, Examples, Performance and Security pages. Install and community content sit on the home page and in the documentation rather than on separate Install and Community pages. Capabilities are a section of the home page.
> - **Old addresses.** Every address served before the move keeps working or is accounted for in [`URL_MIGRATION.tsv`](../records/m7/URL_MIGRATION.tsv) ([L2 acceptance record](../records/m7/M7_L2_ACCEPTANCE.md)).

## Goal

A small official site that answers four questions in under a minute:
- What is Isolyn?
- Is it safe enough for my use?
- How do I try it?
- Where is the evidence?

The site must not claim anything the documentation does not.

## Pages

| Page | Content | Source of truth |
|---|---|---|
| Home | Tagline "One interface. Multiple runtimes.", a two-sentence introduction, the experimental notice, the architecture diagram and three calls to action: install, evaluation guide, GitHub | README |
| Capabilities | The six guarantees, each linked to its tests; the platform matrix; what Isolyn does not do | README, [SECURITY_VERIFICATION](../security/security-verification.md), [LIMITATIONS](../guide/limitations.md), [COMPATIBILITY](../guide/compatibility.md) |
| Architecture | The diagram, the request lifecycle and the two runtime boundaries | [ARCHITECTURE](../architecture/architecture.md), [EXECUTION_CONTRACT](../reference/execution-contract.md) |
| Install | Binaries with checksum and provenance verification, `cargo install`, from source; the quick start | README, [release notes](../records/m6/RELEASE_NOTES_v0.1.0.md) |
| Benchmarks | The comparison summary with its caveats, linked to the methods and raw data | [M5_COMPETITIVE](../performance/m5-competitive.md), [BENCHMARKS](../performance/benchmarks.md) |
| Documentation | The full mdBook site | `docs/` |
| Community | GitHub, contributing, code of conduct, security reporting, support | Root community files |

Every page takes its numbers and claims from the linked source. A change to a claim starts in the repository documentation.

## Options

| | A. mdBook only (current) | B. Astro landing page and mdBook docs | C. Astro with Starlight for everything |
|---|---|---|---|
| What it is | The existing documentation site, with the README as its home page | A small Astro site for the home, capabilities and install pages; the docs stay in mdBook under `/docs/` | Replace mdBook with Astro's documentation theme |
| Status | Built and link-checked in every CI run; deployment workflow ready | Not started | Not started |
| New dependencies | None | Node.js toolchain and Astro, pinned, for the site only | Same as B, and a migration of every page |
| Effort | None for v0.1.0 | Small: a few static pages | Large: migration, link and anchor changes, new checks |
| Risk to v0.1.0 | None | Low if done after release | Not suitable before release |
| Presentation | Functional documentation look | A product landing page | Polished, but the largest change |

### Hosting

| | GitHub Pages | Cloudflare Pages |
|---|---|---|
| Cost | Free for public repositories on GitHub Free | Free plan |
| Private repository | Not available on GitHub Free | Can build from a private repository |
| Limits | 1 GB published site, soft 100 GB per month bandwidth, 10-minute deployment timeout | 500 builds per month, 20,000 files, 20-minute build timeout, unlimited bandwidth per Cloudflare's pricing |
| Accounts | None beyond GitHub | A Cloudflare account and its access to the repository, which needs owner approval |
| Custom domain | Supported, with HTTPS | Supported, with HTTPS; DNS at Cloudflare is optional |
| Fit | Already configured: [`pages.yml`](../../.github/workflows/pages.yml), pinned actions, job-scoped permissions | Useful only for preview deployments of pull requests, or if the site must exist while the repository is private |

The limits were taken on 2026-12-11 from GitHub's "GitHub Pages limits" and Cloudflare's "Pages limits" documentation. Recheck them before relying on them.

## Recommendation

1. **v0.1.0:** option A on GitHub Pages at `https://aamirabid-org.github.io/isolyn/`.
   - It is ready and verified, and needs no new accounts or dependencies.
   - The README is already a landing page: tagline, diagram, use cases, install and limitations.
2. **M7, if wanted:** option B, a few Astro pages for the home, capabilities and install pages, on GitHub Pages.
   - The Node.js toolchain would be pinned and its lockfile checked in.
   - The same link checking would apply, and mdBook would stay under `/docs/`.
   - Start it only after release feedback, and only with owner approval.
3. **Domain:** if the owner registers `isolyn.dev`, point it at GitHub Pages with a `CNAME` and enforce HTTPS.
   - The `github.io` address keeps redirecting.
   - Without a domain, the `github.io` address is the official site.

Cloudflare Pages is not recommended for v0.1.0. It adds an account, and its main advantage, hosting from a private repository, does not apply after G2.

## Custom domain (isolyn.dev)

`isolyn.dev` is the official domain. The owner registered it through Cloudflare Registrar, and Cloudflare manages its DNS and email routing. GitHub organisation domain verification is complete, and its TXT record stays in place. The website records are added DNS-only (not proxied) at deployment. GitHub's documented setup for a site deployed by a custom Actions workflow is:

1. **Register the domain** (owner).
2. **Verify it for the organisation** in organisation **Settings → Pages → Verified domains**. GitHub gives a TXT record named `_github-pages-challenge-aamirabid-org.isolyn.dev`. Verification stops other GitHub accounts from claiming the domain or its subdomains.
3. **Create the DNS records.**
   - For the apex `isolyn.dev`:
     - `A` records to `185.199.108.153`, `185.199.109.153`, `185.199.110.153` and `185.199.111.153`;
     - `AAAA` records to `2606:50c0:8000::153`, `2606:50c0:8001::153`, `2606:50c0:8002::153` and `2606:50c0:8003::153`.
   - For `www.isolyn.dev`, a `CNAME` to `aamirabid-org.github.io`.
   - Check these values against GitHub's "Managing a custom domain for your GitHub Pages site" page on the day.
4. **Set the custom domain.** Once the repository is public, run `scripts/apply-public-settings.sh --apply --domain isolyn.dev`. It sets the Pages custom domain and makes `https://isolyn.dev/` the repository homepage.
   - A `CNAME` file is not needed, because Actions deployments ignore it.
5. **Enforce HTTPS.** When GitHub has issued the certificate, run `gh api -X PUT repos/aamirabid-org/isolyn/pages -F https_enforced=true`. The `.dev` extension requires HTTPS in browsers anyway.
6. **No content change is needed.** The site address appears only in the repository homepage setting, which step 4 updates. The README links to GitHub, not to the site.

The site uses relative links, so it works at the `github.io/isolyn/` path and at the domain root without a rebuild.

## Brand assets

The approved assets are in [`docs/assets/brand/`](../assets/brand/README.md), with the favicon in `docs/theme/`. Their use is governed by the [brand licence](../../BRAND_LICENSE.md).
