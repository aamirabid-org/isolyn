# Name, package and trademark check

Every finding below was verified on 2026-12-11 (UTC) as part of M5. This is
a non-invasive check: nothing was registered, reserved or purchased, and it
is not legal advice. **These preliminary searches do not establish legal
trademark clearance.** A clearance search by a qualified person is still
needed before any public release under this name, and availability can
change at any time after the verification date.

## Method

- Public web search for "Isolyn" as software and as a trademark.
- Registry lookups by exact name: crates.io, PyPI, npm and Docker Hub
  official images (HTTP status of the public API).
- GitHub user and repository search through the public API.
- DNS name-server lookups for five domains, and the home page title where a
  domain resolved.

## Findings

| Where | Result |
|---|---|
| Web search, software | No product named Isolyn found. Nearest names: Isodyn (metabolic simulation), IsoSolve, isolyzer. |
| Web search, trademarks | No mark for ISOLYN found in the indexed sources. Similar marks: ISOSYN (Canada, Chevron, lubricants), ISOLON (US, supplements), ISOLYSE (US, cancelled), ISOLIS (US, cancelled or abandoned). None is in software classes. |
| crates.io `isolyn` | Not taken (404). |
| PyPI `isolyn` | Not taken (404). |
| npm `isolyn` | Not taken (404). |
| Docker Hub official `isolyn` | Not taken (404). Only official images were checked, not user namespaces. |
| GitHub user `isolyn` | Taken: a personal account created 2017-06-02 with no public repositories. The project lives under `aamirabid-org`, so this does not block it. |
| GitHub repositories | Three small personal repositories named Isolyn (0–2 stars, no description, updated 2026), plus unrelated IsoLynx names. None is an execution engine. |
| `isolyn.com` | Registered (name servers at phase8.net); no page title served. |
| `isolyn.io`, `isolyn.ai` | Registered (registrar-servers.com name servers); no page title served. |
| `isolyn.org` | No name servers; whois reports the domain not found. |
| `isolyn.dev` | No name servers; whois gave no answer, so availability is unconfirmed. |

## Limitations

- The USPTO, EUIPO, WIPO Global Brand and CIPO databases were not queried
  directly. Their search interfaces are interactive, and a web search index
  can miss recent or unindexed filings.
- Common-law use, unregistered company names and non-English markets were
  not checked.
- Registry results only show that the exact name is free today. Similar
  names (for example `isolyn-*` crates) were not reviewed.

## Decision needed later

Whether to keep the name, and whether to reserve the crates.io name or a
domain, is the owner's decision before a public release. M5 changes nothing.

## Refresh before G2 (M6, 2026-12-11)

Repeated and extended for G1 condition 6. The same caveat applies: **these
are preliminary searches, not legal trademark clearance.** Nothing was
registered, reserved or purchased.

### Registries and code hosts

Checked by exact name through each registry's public API (HTTP status):

| Where | Result |
|---|---|
| crates.io, PyPI, npm, RubyGems, NuGet | `isolyn` not taken (404). The crates.io search for "isolyn" returns no similar crate. |
| Docker Hub: official image, user and organisation `isolyn` | Not taken (404) |
| Go module proxy, `github.com/isolyn/isolyn` | Not found (404) |
| GitHub user `isolyn` | Unchanged: a personal account from 2017 with no public repositories. No organisation named `isolyn` exists. |

GitHub repository search ("isolyn" in the name, 8 results):
- `haarishprajwal/Isolyn`: an Android app that opens shared links in a disposable, isolated sandbox. 2 stars, 1 release, created 2026-08-29.
- `Johan21era/isolyn`: a dominoes game.
- `Mitali-A13/Isolyn`: no description.
- Near names: `ABHIGH15/ISOLYNE` (a team-coordination tool) and `AayushRahate07/isolynx` (a small C++ Linux container runtime, 0 stars).

### Web and trademark search

The search found no registration for ISOLYN in its sources. The closest uses:
- **Creative Compounds** markets "Isolyn™ R-Alpha Lipoic Acid", a dietary-supplement ingredient. The ™ claims a mark, but no registration was found. It is not in software classes.
- **isolyn.com** belongs to a UK gift business; its site is dated 2002–2017.
- **`joealjohn/Isolyn`** appeared in the search index as a self-hosted platform for "isolated, disposable environments" for testing. Its repository returned 404 on 2026-12-11.
- **Similar US marks:** ISOLYNX and ISOLINX (both cancelled) and ISOLINE (registered to Frenzelit GmbH, sealing materials).

Search sources:
[Justia ISOLYNX](https://trademarks.justia.com/856/09/isolynx-85609385.html),
[Knowde: Creative Compounds Isolyn](https://www.knowde.com/stores/creative-compounds/brands/isolyn),
[isolyn.com](http://www.isolyn.com/home.html),
[haarishprajwal/Isolyn](https://github.com/haarishprajwal/Isolyn/blob/main/README.md),
[joealjohn/Isolyn](https://github.com/joealjohn/Isolyn).

### Domains

Queried through RDAP or each registry's whois server:

| Domain | Status |
|---|---|
| isolyn.com | Registered since 2002-05-20, expires 2027-05-20 |
| isolyn.ai | Registered 2026-03-20 |
| isolyn.io | Registered 2026-03-27 |
| isolyn.dev, isolyn.app | Not found (Google Registry RDAP) |
| isolyn.org | Not found (Public Interest Registry whois) |
| isolyn.net, getisolyn.com | No match (Verisign whois) |
| isolyn.sh, isolyn.rs, isolyn.run | Not found or not registered |
| isolyn.tech, isolyn.cloud, isolyn.eu | Reported available for registration |

"Not found" means unregistered on the query date. It is not a reservation.

### Assessment

No registered ISOLYN mark was found in software classes, and the package
names are free. The risks have grown since the M5 check:
- At least two small open-source projects named Isolyn describe
  isolated or sandboxed environments, which is close to Isolyn's own field. One
  of them is no longer reachable.
- The `.com`, `.io` and `.ai` domains are held by others, so the project
  cannot have a matching domain in those extensions.

A formal clearance search by a qualified person (USPTO, EUIPO, WIPO, and
common-law use) is still needed before G2 if the owner wants legal assurance.

### Official domain options (nothing registered)

| Option | Notes |
|---|---|
| isolyn.dev | Recommended. Unregistered on the query date, and conventional for developer tools. The `.dev` extension enforces HTTPS. It can serve the documentation site through GitHub Pages with a custom domain, and project email through forwarding. |
| isolyn.org | A conventional extension for an open-source project. Could be held alongside `.dev` to reduce impersonation risk. |
| No custom domain | Use `aamirabid-org.github.io/isolyn` at no cost. This is the current plan of record (O6). |

### Limitations

- The USPTO, EUIPO, WIPO and CIPO databases were not queried directly; a
  web index can miss recent or unindexed filings.
- Common-law use, company registers and non-English markets were not
  checked.
- Domain status can change at any time, and RDAP and whois availability is
  not a reservation.
