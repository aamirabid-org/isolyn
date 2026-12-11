# Brand assets

The official Isolyn visual identity, approved by the owner. Use of these files
and of the name is governed by the [brand licence](../../../BRAND_LICENSE.md), not by
the Apache License 2.0 that covers the software.

- **Name:** Isolyn. The wordmark is set in lower case: `isolyn`.
- **Tagline:** One interface. Multiple runtimes.
- **Website:** https://isolyn.dev

## Colours

| Name | Hex | Use |
|---|---|---|
| Navy | `#0F172A` | Wordmark and icon on light backgrounds; background of the favicon and the social preview |
| Teal | `#14B8A6` | Icon frame and middle layer; accent text |
| Off-white | `#F8FAFC` | Wordmark and icon on dark backgrounds |

## Files

| File | Size | Use |
|---|---|---|
| `logo-light.svg`, `logo-light.png` | 500 × 160 (PNG 1000 × 320) | Logo with wordmark, for light backgrounds |
| `logo-dark.svg`, `logo-dark.png` | 500 × 160 (PNG 1000 × 320) | Logo with wordmark, for dark backgrounds |
| `logo-tile.svg` | 540 × 196 | The light logo on an off-white (`#F8FAFC`) rounded tile. A neutral fallback that is legible on light and dark pages, where light and dark switching is not supported. Derived from `logo-light.svg` without changing the logo. |
| `icon-light.svg`, `icon-light.png` | 160 × 160 (PNG 512 × 512) | Icon alone, for light backgrounds and small placements |
| `icon-dark.svg`, `icon-dark.png` | 160 × 160 (PNG 512 × 512) | Icon alone, for dark backgrounds |
| `favicon.ico` | 16, 32, 48 and 64 px | Browsers and tools that need ICO |
| `../../theme/favicon.svg`, `../../theme/favicon.png` | 64 × 64 | Favicon of the documentation site. mdBook reads these files from its theme directory. |
| `social-preview.svg`, `social-preview.png` | 1280 × 640 | GitHub social preview and link cards |

Every logo and icon has a transparent background, except `logo-tile.svg`.
The favicon and the social preview have a navy background. Text is converted to outlines, so no font is
needed.

## Usage

- Use the light variants on light backgrounds and the dark variants on dark backgrounds. A variant on the wrong background is almost invisible.
- Keep clear space around the logo of at least one icon stroke width.
- Below about 40 px high, use the icon instead of the logo.
- Do not recolour, stretch, rotate or add effects to the logo.

Where the logo is used in the project:
- the README header uses `<picture>`. Readers see the dark logo when their system is in dark mode and the light logo otherwise. Renderers that ignore `<source>`, such as some package registries, show `logo-tile.svg`.
- the documentation site uses the same header, and the favicon from `docs/theme/`;
- the social preview is uploaded by hand under repository **Settings → General → Social preview**, because GitHub has no API for it.

## Provenance

- The assets were supplied by the owner on 2026-12-11 and audited before integration:
  - SVGs contain no scripts, external references, embedded images, metadata or generator comments;
  - PNGs carry no text, EXIF or ICC metadata.
- The wordmark letterforms come from the Inter typeface (SIL Open Font License 1.1), converted to outlines. See the [brand licence](../../../BRAND_LICENSE.md#third-party-notice).
