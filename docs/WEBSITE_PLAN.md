# Website plan

Status: proposal, 2026-12-11. Nothing has been built, registered or deployed. This plan uses no backend, no database and no paid infrastructure, except an optional domain if the owner decides to register one.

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
| Capabilities | The six guarantees, each linked to its tests; the platform matrix; what Isolyn does not do | README, [SECURITY_VERIFICATION](SECURITY_VERIFICATION.md), [LIMITATIONS](LIMITATIONS.md), [COMPATIBILITY](COMPATIBILITY.md) |
| Architecture | The diagram, the request lifecycle and the two runtime boundaries | [ARCHITECTURE](ARCHITECTURE.md), [EXECUTION_CONTRACT](EXECUTION_CONTRACT.md) |
| Install | Binaries with checksum and provenance verification, `cargo install`, from source; the quick start | README, [release notes](RELEASE_NOTES_v0.1.0.md) |
| Benchmarks | The comparison summary with its caveats, linked to the methods and raw data | [M5_COMPETITIVE](M5_COMPETITIVE.md), [BENCHMARKS](BENCHMARKS.md) |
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
| Fit | Already configured: [`pages.yml`](../.github/workflows/pages.yml), pinned actions, job-scoped permissions | Useful only for preview deployments of pull requests, or if the site must exist while the repository is private |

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

## Brand assets

Not yet designed. The places for them are prepared in [`docs/assets/brand/`](assets/brand/README.md):
- the logo;
- the favicon, which mdBook picks up from `docs/theme/` once added;
- the GitHub social preview image, uploaded through the repository settings, which has no API.
