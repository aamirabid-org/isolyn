# Brand assets and project contacts

This page lists what the owner will supply and where each item goes. Nothing listed here exists yet. Until it does, the README and the site use the name and the tagline in text only, and no file references a missing asset.

The tagline is **"One interface. Multiple runtimes."**

## Assets

| Asset | File | Specification | Where it is used |
|---|---|---|---|
| Logo, for light backgrounds | `docs/assets/brand/logo-light.svg` | SVG with a transparent background and no embedded raster images; legible from 24 px high | README header; website |
| Logo, for dark backgrounds | `docs/assets/brand/logo-dark.svg` | The same, for dark backgrounds | README header in GitHub's dark theme |
| Mark only (optional) | `docs/assets/brand/mark.svg` | A square symbol without the word | Favicon source |
| Favicon | `docs/theme/favicon.svg` and `docs/theme/favicon.png` | A square SVG, and a 32 × 32 px PNG fallback | Documentation site. mdBook reads `theme/` in its source directory, which is `docs/`. |
| Social preview | `docs/assets/brand/social-preview.png` | 1280 × 640 px PNG, under 1 MB, with key content in the central 1200 × 600 px. It shows the logo and the tagline. | Uploaded by hand under repository **Settings → General → Social preview**. GitHub offers no API for it. |

Guidelines:
- Do not use another project's marks, including the WebAssembly, Wasmtime, gVisor or Rust logos.
- State the licence for each asset. Original artwork can be licensed with the project under Apache-2.0, or the owner can keep the logo under separate terms; record which.

## Contacts

| Purpose | What is needed | Files to change |
|---|---|---|
| Code of Conduct enforcement | A dedicated private address, for example `conduct@isolyn.dev`, monitored by a named person | `CODE_OF_CONDUCT.md`, section "Enforcement": replace the GitHub profile with the address |
| Security reports | GitHub private vulnerability reporting stays the primary channel. Optional fallback: `security@isolyn.dev`. | `SECURITY.md`, section "Reporting a vulnerability": add the fallback address, if there is one |
| Project website | `https://isolyn.dev`, if registered | Repository homepage only, through `scripts/apply-public-settings.sh --domain isolyn.dev` |

Each address is tested before it is published: a test message must reach the person named for it.

## Integration steps, once the assets arrive

1. **Check the files.**
   - Validate each SVG as XML. Render the logos and the favicon on light and dark backgrounds.
   - Check the PNG sizes.
2. **README header.** Add this above the tagline. It shows the dark logo in GitHub's dark theme; crates.io shows the light one.
   ```html
   <picture>
     <source media="(prefers-color-scheme: dark)" srcset="docs/assets/brand/logo-dark.svg">
     <img alt="Isolyn" src="docs/assets/brand/logo-light.svg" height="72">
   </picture>
   ```
3. **Site favicon.** Add `docs/theme/favicon.svg` and `favicon.png`.
4. **Contacts.** Update `CODE_OF_CONDUCT.md` and `SECURITY.md` as in the table.
5. **Social preview.** Upload the image after the visibility change. It is not part of a commit.
6. **Domain**, if registered (see [the website plan](../../WEBSITE_PLAN.md#custom-domain-isolyndev)).
7. **Freeze and verify.** Freeze the result as the final release candidate and run the full verification on it ([G2 report §24](../../G2_RELEASE_CANDIDATE.md#24-path-to-the-final-release-candidate)).
