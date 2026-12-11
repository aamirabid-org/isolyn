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

## Product identity review (2026-12-11, before G2)

Requested in the presentation phase. These are still preliminary searches, not legal clearance. Nothing was registered, created or purchased.

### Similarly named sandbox projects

| Project | What it is | Activity | Overlap with Isolyn |
|---|---|---|---|
| [haarishprajwal/Isolyn](https://github.com/haarishprajwal/Isolyn) | Android app, Kotlin and Flutter. Opens shared links in a throwaway, isolated browsing session. The README says it is not a malware sandbox or a VM. | 2 stars, 0 forks. Created and last pushed on 2026-08-29. One release (v1.0.0). Licence "TBD". | **Name: identical. Field: consumer browsing privacy, not workload execution.** It uses "sandbox" and "isolated" in its tagline, so search results will mix the two. |
| `joealjohn/Isolyn` | A search-index snippet describes a self-hosted platform for disposable, isolated test environments: a Docker sandbox engine with Kubernetes as a second runtime, resource limits and network isolation. | The repository returns 404. It is not among the owner's 11 public repositories on 2026-12-11, so it is private or deleted. | **Closest overlap:** isolated execution with more than one runtime. It is not public now, but a cached description or a return would compete for the same search terms. |
| [AayushRahate07/isolynx](https://github.com/AayushRahate07/isolynx) | A small C++ Linux container runtime | 0 stars, 1 fork; created 2026-09-16, inactive since | Similar name and field; negligible reach |
| [ABHIGH15/ISOLYNE](https://github.com/ABHIGH15/ISOLYNE) | A TypeScript team-coordination tool | 0 stars | Similar name, different field |

Other uses of the name outside software are unchanged from the refresh above:
- a supplement ingredient ("Isolyn™", Creative Compounds);
- a UK handmade-accessories business on isolyn.com;
- pharmacopoeia database entries.

The search found no ISOLYN trademark registration. ISOLYNX (Ally Precision Industries, computer hardware and GPS tracking) is cancelled.

### Domains, rechecked

| Domain | Status | What it serves |
|---|---|---|
| isolyn.dev | Unregistered (Google Registry RDAP 404) | – |
| isolyn.app | Unregistered (RDAP 404) | – |
| isolyn.org | Unregistered (PIR whois) | – |
| isolyn.net, getisolyn.com | Unregistered (Verisign whois) | – |
| isolyn.com | Registered 2002-05-20 | The UK accessories shop ("Welcome to Isolyn", © 2002–2017) |
| isolyn.io | Registered 2026-03-27 | A Namecheap "recently registered" parking page |
| isolyn.ai | Registered 2026-03-20 | Redirects to HTTPS, which failed the TLS handshake; no content seen |

### Assessment

- **Name.** The name is usable but not distinctive in its field.
  - Search results for "Isolyn sandbox" already return two other projects, one of them an isolated-environment platform.
  - Neither project appears to have a registered mark or significant adoption, and Isolyn would be the only one published on crates.io.
  - The risk is confusion and discoverability, not a known conflicting registration.
  - A formal search by a qualified person is the way to get legal assurance.
- **Domain.** isolyn.dev is the strongest option:
  - it is unregistered;
  - the extension is conventional for developer tools, and it enforces HTTPS;
  - it can serve the documentation site and forward the project addresses.
  - If the owner registers it, isolyn.org is a low-cost defensive companion.
  - Registration is the owner's decision and has not been done.

### Project email and contact arrangements (recommendation)

| Purpose | Recommended address | Until a domain exists |
|---|---|---|
| Security reports | GitHub private vulnerability reporting, primary. `security@isolyn.dev` as a fallback. | Private vulnerability reporting only |
| Code of Conduct reports | `conduct@isolyn.dev`, forwarded to a mailbox that only the enforcement contact reads | A free mailbox used only for Isolyn conduct reports |
| General and maintainer contact | GitHub issues (`SUPPORT.md`); `hello@isolyn.dev` optional | GitHub issues |
| Package registries and service accounts | A separate project address, so ownership can be transferred later | The maintainer's own account, with two-factor authentication |

Every address must name a person who monitors it.
- `SECURITY.md` and `CODE_OF_CONDUCT.md` change only once an address exists and has been tested.
- Email forwarding for a domain is available at no extra cost from several registrars and from Cloudflare Email Routing. No account has been created.

Sources, accessed 2026-12-11:
- [haarishprajwal/Isolyn README](https://github.com/haarishprajwal/Isolyn/blob/main/README.md)
- [joealjohn/Isolyn (search index entry; 404 when fetched)](https://github.com/joealjohn/Isolyn)
- [AayushRahate07/isolynx](https://github.com/AayushRahate07/isolynx)
- [Justia: ISOLYNX](https://trademarks.justia.com/856/09/isolynx-85609385.html)
- [Knowde: Creative Compounds Isolyn](https://www.knowde.com/stores/creative-compounds/brands/isolyn)
- [isolyn.com](http://www.isolyn.com/home.html)
- Google Registry RDAP, Public Interest Registry whois and Verisign whois, queried directly

## Direct trademark database searches (2026-12-11)

Done after the presentation acceptance. Each official database was queried directly, through the service its own search page uses. This is still not legal clearance; it is a record of what the databases returned.

**Correction to the sections above.** Those sections reported that no ISOLYN registration was found, but they relied on web indexes. The USPTO database shows that a US **ISOLYN** registration existed (details below). It was cancelled in 2019 and is not in force.

### United States (USPTO trademark search)

Queried with `tmsearch.uspto.gov`, the service behind USPTO Trademark Search, across word marks and their pseudo-text.

| Query | Records | Relevant results |
|---|---:|---|
| `isolyn` | 1 | **ISOLYN**:<br>• registration 4183306, serial 85493482;<br>• dietary and nutritional supplements (class 5);<br>• owner an individual, Germany;<br>• registered 2012-07-31, **cancelled 2019-03-01 (Section 8)**; dead. |
| `isolyn*` | 3 | The record above, plus:<br>• **ISOLYNX**, registration 2870097: live, registered and renewed, class 9. Dataforth Corporation; electrical signal data-acquisition and control systems. Registered 2004.<br>• ISOLYNX, serial 85609385: cancelled. |
| `isolin*` | 23 | Live class 9 marks:<br>• ISOLINK (Isolink, Inc.; optoelectronic components);<br>• ISOLINK (Thermo Fisher Scientific; mass spectrometry apparatus and related software).<br>Live in other classes: ISOLINE (class 7, valves), ISOLINER (class 22). Everything else is dead. |
| `isolyne` | 0 | – |
| `isoly*`, `isolen*`, `isolan*` | 12, 2, 12 | Chemicals, medical products, wine and similar goods. None in software. |

### Canada (CIPO Canadian Trademarks Database)

Queried through the database's own search service. The query was validated with a known mark, ISOLINE, which returned results.

| Query | Records |
|---|---:|
| `isolyn`, `isolyn*` | 0 |
| `isolynx` | 0 |
| `isoline` | 2: ISOLINE (class 7, registered) and a design mark, both unrelated to software |

### Offices that could not be queried from here

| Database | Result |
|---|---|
| UK IPO trade mark search | Returned a CAPTCHA security check. It was not bypassed. |
| WIPO Global Brand Database (Madrid and many national offices) | The search API requires a token from the web application. It was not obtained by other means. |
| TMview (EUIPO and EU national offices) | The host did not resolve from this machine |
| EUIPO eSearch plus | A JavaScript application with no documented public query endpoint. A web search found no ISOLYN record for the EU, DPMA or Madrid. |

**To close these gaps,** the owner or a trademark professional searches ISOLYN, ISOLYNX and ISOLINK interactively in four databases:
- WIPO Global Brand Database;
- EUIPO eSearch plus or TMview;
- the UK IPO;
- for the owner's home market, the national office.

Restrict the search to Nice classes 9 and 42: software and software services.

### Remaining naming risks

| Risk | Assessment |
|---|---|
| A registered ISOLYN mark in software | **None found** in the US or Canada. The only US ISOLYN registration (supplements, class 5) was cancelled in 2019. EU, UK and Madrid are unchecked. |
| A similar live mark in class 9 | **ISOLYNX** (Dataforth, industrial data-acquisition hardware) differs from ISOLYN by one letter. ISOLINK (optoelectronics; mass-spectrometry software) is similar too. Isolyn's field is software for workload execution, but class 9 also covers downloadable software. Whether there is a likelihood of confusion is a legal judgement, and it is the main question for a professional opinion. |
| The same name used by other projects | The Android "Isolyn" app and the unavailable `joealjohn/Isolyn` both describe sandboxing. This creates search confusion, not a known trademark claim. |
| Unregistered uses in other fields | Supplements (Creative Compounds "Isolyn™") and a UK accessories shop. Different fields. |
| Domains | isolyn.com, .io and .ai are held by others. isolyn.dev and isolyn.org are available. |

**Overall:**
- No blocking conflict was found in the databases that could be searched.
- The material uncertainties are:
  - the live class 9 ISOLYNX registration;
  - the EU, UK and Madrid databases, which could not be searched here.
- Retaining the name provisionally is reasonable on this evidence.
- A professional clearance opinion covering those two points is recommended before significant investment in the brand.
