# M7 L1 acceptance and development pause

Gate L1, the documentation reorganisation (W1), closed on 2026-12-12. The owner approved the structure, the path manifest, the redirect list and the hashed-asset handling before merge. On the same day the owner withdrew the conditional L3 authorisation and paused development after L1. This record closes L1 and is the handover for the pause.

## 1. What landed

[PR #15](https://github.com/aamirabid-org/isolyn/pull/15) was fast-forwarded to `main` as `5d0e6ae`, with Required checks passing in run [48883930521](https://github.com/aamirabid-org/isolyn/actions/runs/48883930521). The ruleset evaluated the push as `pass`. Its commits, in order:

| Commit | Content |
|---|---|
| `6823c9a` | [Legacy URL list](LEGACY_URLS.txt): 216 URLs crawled from the live site before anything moved |
| `9542876` `7274d94` `9aedcb3` `c75f1ad` `4082265` `0d60b41` `0f23225` | Relocation, renames only: 35 files in 7 groups, every one `R100` |
| `4b90fb1` | Link targets updated for the new locations: 583 targets in 38 files, no other text |
| `8245819` | Index pages for the architecture decisions and the API client examples; the three folder links that returned 404 point to them |
| `d05aefc` | Site navigation follows the new folders; [development records index](../README.md) |
| `d30fa46` | Stubs at the 11 old paths that the 0.1.0 README links to |
| `e0b9405` | [Path manifest](../PATH_MANIFEST.tsv) |
| `5c46506` | CI classification and security-matrix paths, in their own commit for review |
| `37a0074` `68c12dc` `5d0e6ae` | Redirect pages from the manifest; checks for legacy URLs, the release README and link-only changes; old content-hashed mdBook asset names kept |
| `ac3dd07` `f2565e8` | Path references in code comments; link text in CONTRIBUTING and SECURITY |

Structure (M7 plan §4.3) and deviations the owner approved:
- **Folders.** `guide/`, `reference/`, `architecture/` (with `adr/`), `security/`, `performance/`, `project/` and `records/m3`–`m7`. User-facing pages have lower-case names; records keep their original names.
- **`docs/api/` did not move.** The published crate packages it, the schema's `$id` names its `main` URL, and the published-release workflow runs the examples from it. `docs/benchmarks/`, `docs/assets/` and `docs/theme/` did not move either.
- **Old addresses.**
  - The site keeps its root layout until L2. Every moved page has a redirect page at its old address; it keeps the `#fragment` when JavaScript runs and falls back to a plain refresh without it.
  - mdBook names its theme files by content hash. The navigation change renamed the table-of-contents script, so the build serves the current file under the old name (`scripts/keep-legacy-assets.py`).

## 2. Verification

| Check | Where | Result |
|---|---|---|
| Relocation commits are renames only | `git diff -M100% --name-status` per commit | 35 `R100`, nothing else |
| Moved files changed only in link targets | `scripts/check-link-only-changes.py 64364e9 5d0e6ae` | All 35 moved files and every other Markdown file identical apart from link targets, except the intended changes: link text in CONTRIBUTING and SECURITY, and the navigation in SUMMARY. 3 new pages, 11 stubs |
| Site links and anchors | lychee, offline, in run 48883930521 | 3,278 OK, 0 errors |
| Legacy URLs in the built site | `scripts/check-legacy-urls.py BOOK`, same run | 181 served at their old path, 35 redirected to the page the manifest names |
| 0.1.0 README and the docs/ files of v0.1.0 | `scripts/check-legacy-urls.py --release v0.1.0`, same run | 20 README links resolve, including anchors. 159 of 191 files are at their path; 32 moved as the manifest records |
| CI classification | `scripts/test-ci-scope.sh` | 48 cases pass. The moved threat model and security matrix still trigger full CI |
| Full required CI | [48883930521](https://github.com/aamirabid-org/isolyn/actions/runs/48883930521); push [48886415988](https://github.com/aamirabid-org/isolyn/actions/runs/48886415988) | Every job passed |
| Deployed site | Deploy run [48886415785](https://github.com/aamirabid-org/isolyn/actions/runs/48886415785); [`m7-l1-deployed-48886415785.log`](../../benchmarks/m7-l1-deployed-48886415785.log) | All 216 legacy URLs answer 200: 181 directly, 35 through a redirect whose target answers 200. A crawl found 222 URLs answering 200 and no broken link; the former folder-link 404s are gone |
| Anchors | Same log | `#prebuilt-binaries`, `#operator-boundary`, `#49-positioning` and `#local-exposure` exist on the moved pages. The same three README anchors exist in the stubs on GitHub |
| Published references | Same log | Every docs/ link of the 0.1.0 README resolves on GitHub at `HEAD`, as crates.io links it. The tag-pinned links in the v0.1.0 release notes, isolyn.dev, crates.io and docs.rs answer 200 |
| Frozen release | Same log | Tag `v0.1.0` still points to `e58625d`. The GitHub pre-release still has 6 assets. The crates.io checksum is unchanged and the crate is not yanked |

## 3. Development pause

### 3.1 State

- **Final `main`:** the commit that adds this record, landed by fast-forward after its Required checks passed. The development handover report gives its SHA. The last engineering commit is `5d0e6ae`.
- **Milestones.** M6 is complete. M7 is paused after L0 and L1. Priority 0 is closed ([CI governance](M7_CI_GOVERNANCE.md)).
- **Discussions** are enabled with no posts. Nothing has been announced.
- **Repository.** No open pull requests and no validation branches. PRs #4–#9 and #11 were closed without merging and their branches deleted. No workflow is running, and no temporary workflow remains: the HTTP probe workflow existed only on the deleted PR #11 branch.
- **Scheduled workflows.** The only one is the weekly dependency policy (`deps.yml`, Mondays 06:17 UTC). It was already part of the approved CI, runs on free public runners, and costs $0.
- **Plan.** The [approved revision 2 plan](M7_PLAN.md) is preserved, with its approved text in commit `4eb2b0b`. Acceptance evidence is in `docs/benchmarks/` and the [evidence index](../../benchmarks/README.md).

### 3.2 Outstanding limitations

- **Old addresses.**
  - Without JavaScript, a redirect page drops the URL's `#fragment`; the visitor lands at the top of the right page.
  - GitHub Pages cannot send HTTP 301 redirects. Search engines see refresh pages with canonical links and `noindex`.
- **Hashed asset names.** An old content-hashed asset name serves the current file of the same kind, not the old content. Only the table-of-contents script was affected.
- **Stubs.** The 11 stubs at old `docs/` paths stay at least until a later release's README replaces the 0.1.0 README on crates.io.
- **Records** keep the old paths in their wording. The manifest maps them.
- **The fix of the intermittent HTTP test** is strongly supported (180 runs per architecture without a failure, against a 3-in-100 baseline on AMD64) but not proven. The ARM64 cause rests on an identical failure signature, not a direct observation ([CI governance §6.7](M7_CI_GOVERNANCE.md#67-remaining-uncertainty)).
- **The site has no `robots.txt` or `sitemap.xml`.** They are part of the L2 SEO audit.

### 3.3 Deferred work, in the approved gate order

1. **L3, examples and developer experience (W3)** — not started, and needs fresh owner authorisation:
   - examples E1–E3;
   - the guide pages deferred from L1: getting started, examples walkthrough, troubleshooting, and the performance reproduction guide.
2. **L2, website (W2):**
   - the landing page, with the documentation moving under `/docs/`. That also means the root `index.html` and `404.html` conflicts, and redirect targets gaining the `/docs/` prefix;
   - the SEO and discoverability audit;
   - the rollback rehearsal;
   - deciding whether content-hashed theme assets stay in the legacy-URL rule.
3. **L4 (= G3)** announcements, then **L5** evaluation and the M8 proposal.

### 3.4 Starting point for L3

When the owner authorises L3, work starts from the final `main` commit (§3.1) and M7 plan §6 (W3): examples E1, E2 and E3 come first, then the deferred guide pages.
- The new pages go under `docs/guide/` and `docs/performance/`. Their paths must be added to `docs/SUMMARY.md`; nothing else in the structure changes.
- The examples must pass development CI and the published-release verification job (`published.yml`, run by dispatch) before the L3 review.
- The working rules are unchanged:
  - changes land through a pull request with Required checks, by fast-forward;
  - documentation changes run the docs validation, and other changes the full suite;
  - evidence goes under `docs/benchmarks/` with the run ID in its name;
  - spending stays at $0.

### 3.5 Resources

M7 runs are recorded in the [ledger](../../project/actions-ledger.md#m7-runs).
- Up to and including the deploy of `5d0e6ae`: **479 runner minutes** (343 x64, 136 ARM64) on public runners, each run billed 0 ms. **M7 expenditure: $0.**
- The landing runs of this record follow and are also free.
- No account, service, domain or paid feature was added in M7.
