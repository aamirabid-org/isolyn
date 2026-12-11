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
