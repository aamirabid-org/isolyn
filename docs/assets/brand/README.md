# Brand assets

Prepared locations for Isolyn's official artwork. None has been designed yet. Until then the README and the site use the name in text only.

| Asset | File | Specification | Used by |
|---|---|---|---|
| Logo | `docs/assets/brand/logo.svg` | SVG, legible from 24 px high; one version for light backgrounds and `logo-dark.svg` for dark | README header, website home |
| Favicon | `docs/theme/favicon.svg` and `docs/theme/favicon.png` | Square; the PNG at 32 × 32 px | mdBook site. mdBook reads `theme/` under its source directory, which is `docs/`. |
| Social preview | `docs/assets/brand/social-preview.png` | 1280 × 640 px PNG under 1 MB, with key content inside the central 1200 × 600 px | GitHub repository settings, under Social preview. It is uploaded by hand, because there is no API for it. |

Guidelines:
- Text in the artwork is limited to the name and the tagline, "One interface. Multiple runtimes."
- Do not use another project's marks, including the WebAssembly, Wasmtime or gVisor logos.
- Every asset needs a licence. Original work is licensed with the project under Apache-2.0.
- The README and the site reference an asset only after its file exists.
