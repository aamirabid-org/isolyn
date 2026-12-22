# M7 L4 acceptance: public launch

<!-- description: M7 gate L4, the public launch: owner decisions, deviations, the acceptance checklist with the website discoverability criteria, public artifacts, integrity and resources. -->

**Accepted by the owner. L4 closed on 2026-12-22 (UTC).** The owner
accepted A2 as published and authorized the closure the same day. L5, the
evaluation period, continues to 2027-01-14 ([adoption record](ADOPTION.md)).

L4 is the only route to public announcement (M7 plan §3). Its planning
package and raw launch evidence are kept outside the repository. This record
summarizes them and links to the public artifacts.

## 1. Authorizations and owner decisions

| Date (UTC) | Decision |
|---|---|
| 2026-12-15 | L4 planning package provisionally accepted; owner decisions on audiences, venues, articles and snapshots |
| 2026-12-15 | G-R0, the matched runsc correction to 17 runs, merged, deployed and closed ([record](M7_PRELAUNCH_CONTENT.md#11-g-r0-merge-deployment-and-closure-2026-12-15)) |
| 2026-12-15 | Accelerated launch: the January calendar replaced by a schedule starting 2026-12-15; consolidated approval package accepted |
| 2026-12-15 | G-R accepted with no repository change; G-D0, G-I1 and G-D1 executed and accepted |
| 2026-12-18 | Owner approved A1 and A2 without revision, the corrected YouTube description, the issue templates and labels, this record and the closure pull request scope. Promotional outreach closed: no further posts to Reddit, HN or the Rust forum |
| 2026-12-21 | Owner extended L4 with website discoverability (SEO, AEO, GEO) and approved the assessment and changes: all crawlers stay allowed; IndexNow deferred; a separate website pull request (#31); merge only after the owner reviews the preview and validation; the owner completes the Search Console and Bing account steps ([record](M7_L4_WEBSITE_DISCOVERABILITY.md)) |
| 2026-12-18 | Owner accepted the published A1 and the YouTube explainer as they stand: title, description and research chapter. No further correction is required for L4 |
| 2026-12-18 | Owner decision on the AI disclosure and project evidence. It sets the approved public-facing disclosure and the rules for future public-facing texts as the final editorial decision for M7 and later communications. It does not change frozen R1 records, resolve historical attribution uncertainties, override JOSS-specific requirements or establish independent security assurance. Text in the external publication ledger |
| 2026-12-21 | Owner approved corrective security maintenance in M7: Wasmtime 48.0.12 for three upstream advisories, released as 0.1.1, with v0.1.0, its evidence and R1 unchanged and R2 kept on its pinned environment ([record](M7_SECURITY_MAINTENANCE_0.1.1.md)) |
| 2026-12-21 | Owner accepted PR #32 and approved the merge, native and release verification, and the tag and GitHub pre-release. The owner published the crate to crates.io personally |
| 2026-12-21 | Owner approved commit-based provenance verification (option 1) and tag before build for future releases ([record §12, §13](M7_SECURITY_MAINTENANCE_0.1.1.md#12-provenance-v010-tag-build-and-v011-main-build)) |
| 2026-12-21 | Owner completed the Google Search Console and Bing Webmaster Tools submission steps (owner's statement; indexing not yet confirmed). The owner directed recording of the third-party Origin Tech listing as discoverability evidence ([adoption record](ADOPTION.md)), approved A2 as ready for publication (URL to follow), and set the remaining closure steps |
| 2026-12-22 | Owner requested a search appearance review, then approved pull request #35: large image previews, "Get started" in the navigation and two shorter descriptions. It is the final website discoverability change in L4, unless a verified defect appears ([record §8](M7_L4_WEBSITE_DISCOVERABILITY.md#8-search-appearance-2026-12-22)) |
| 2026-12-22 | Owner published A2 and approved it. After verification found its AI disclosure shortened in the same way as A1's, the owner accepted A2 as published and authorized the final L4 closure and the continuation of L5 |
| 2026-12-18 | Owner confirmed the external publications (§4). Acknowledged deviations D-1 to D-4 (§2). Approved the two issue templates and labels for local preparation, keeping M7 criterion 5. Accepted the 2026-12-18 catch-up snapshot with its actual timestamp |

## 2. Deviations from the plan, acknowledged by the owner on 2026-12-18

| # | Deviation | Plan reference | Handling |
|---|---|---|---|
| D-1 | Two Show HN submissions: 50909334 on 2026-12-15 and 50950030 on 2026-12-18 | §7.1: at most one launch post per venue | No further resubmission |
| D-2 | LinkedIn, HN and the Rust forum all published within 40 minutes on 2026-12-15 | §7.2 spacing; the accepted schedule | Recorded; no repeat posts to catch up |
| D-3 | The YouTube explainer's description asked viewers to star the repository and listed "Secure developer infrastructure"; its title leads with "AI Agent Sandbox" | §7.1: no star requests; accepted positioning | A corrected description was prepared; the original is preserved. The owner accepted the video as published on 2026-12-18 |
| D-4 | No AI-assistance statement in the LinkedIn post, the forum post or the YouTube texts (HN and D1 disclose it) | L4 standing rule | Disclosure added in the corrected YouTube description; the others are recorded |

**Acknowledged by the owner on 2026-12-21:**

| # | Deviation | Plan reference | Handling |
|---|---|---|---|
| D-5 | The 0.1.1 release candidate was built on `main` at `73255cd` before the tag existed. Its provenance names `refs/heads/main`, while v0.1.0's names `refs/tags/v0.1.0`. `published.yml` refused it on that ref (run 50822410209) | Release checklist: build from a tag | The commit is checked instead of the ref: v0.1.1 resolves to `73255cd`, and the provenance names that commit. Negative tests reject a wrong commit, repository, workflow, issuer or modified archive. Verified in run 50825109487. No asset was rebuilt and no tag changed. From 0.1.2, `release.yml` refuses any ref but the version tag |

Moderation outcomes, recorded, not appealed and not worked around:
- every comment on the first Show HN is dead;
- the owner's follow-up reply on the forum (post 2) was hidden after
  community flags;
- the r/rust post was removed under the subreddit's Rule 7, "No Code
  Dumps" (owner-confirmed). A moderator later explained the subreddit's
  criteria for announcing a new library:
  - at least four months of regular development;
  - a full-fledged article;
  - relevance to the Rust community;
  - explicit technical trade-offs.

  The owner accepts the decision, with no appeal and no repost. It
  concerns the subreddit's eligibility rules for announcements; it is not a
  technical rejection or product feedback, and it does not block L4.
  Possible eligibility review: April 2027, if development continues and
  under the rules in force then.

The question that post drew stays in the adoption record.

## 3. Acceptance checklist

Sources: plan §3 (L4 deliverables), §7.1 to §7.3, §8 and §15 item 4.

| # | Criterion | Status |
|---|---|---|
| 1 | L4 entry: website live, examples merged, launch kit drafted | Met |
| 2 | Dated schedule | Met (accepted 2026-12-15) |
| 3 | Every post's final text approved individually | Met: GitHub texts approved before posting; external posts written and published by the owner |
| 4 | Staggered as scheduled | Not met; deviations D-1 and D-2, acknowledged |
| 5 | No vote or star requests | Not met in the YouTube explainer (D-3). Correction approved 2026-12-18. Reported applied by the owner, but at 14:22 the live description was still the original, star request included, and the title ended in "Copy title". Accepted as published by the owner on 2026-12-18 (D-3) |
| 6 | Community rules read on the day | Owner's responsibility; owner confirms |
| 7 | Every claim traceable to evidence | Met for the texts read. The owner accepted the explainer's "Research, benchmarks and limitations" chapter as published on 2026-12-18 |
| 8 | Long-form posts carry the experimental and not-independently-reviewed notice | Met: HN, forum, LinkedIn ("independent security review still ahead"), YouTube explainer, D1 |
| 9 | Authorship not presented as exclusively human | Partly met (D-4, acknowledged). The disclosure wording was settled by the owner's decision of 2026-12-18. A1 as served on 2026-12-18 at 14:22 omits its opening words ("was developed with substantial AI assistance. I directed its"), so the page has no AI statement; accepted by the owner as published. A2 as served on 2026-12-22 omits "was developed with substantial AI assistance. I directed" in the same way; accepted by the owner as published on 2026-12-22 |
| 10 | FAQ | Met by amendment: D1, troubleshooting and limitations |
| 11 | At least A1 and A2 published (§15.4) | Met. A1 published 2026-12-18 14:18:56, verified; body identical to the approved text, with an added figure. A2 published 2026-12-22 11:04:48, verified: figures, measured values, the 11 references and the notices match the approved text; tables and the numbered list lost their formatting, and the disclosure is shortened (criterion 9) |
| 12 | Articles name runners and run IDs and state what was not measured | Met in A2; A1 makes no measurement |
| 13 | Security reports handled privately; launch paused if credible | No report received |
| 14 | Launch evidence recorded | Met (this record and the adoption record) |

No blocker remains. Criteria 4, 5 and 9 are recorded as acknowledged
deviations or owner acceptances, not as met.

Website pull request #31 is not a blocker:
- it was merged at `31c8420` on 2026-12-21 (Required checks 50833186492);
- it was deployed (50835219856) and verified;
- the discoverability criteria below are met.

**Website discoverability extension (authorized 2026-12-21; changes and
criteria approved by the owner the same day; website pull request #31,
separate from this one).** L4 also covers a website
discoverability workstream (SEO, AEO, GEO). The proposed criteria D-A to
D-F are:
- the website change is deployed through the protected process and the live
  site verifies;
- `/faq/` and `/llms.txt` are live, `/faq/` is in the sitemap, and earlier
  URLs are unchanged;
- the preview shows no new accessibility findings or overflow;
- the visibility baseline and the first post-deploy snapshot are archived;
- the owner confirms the Search Console sitemap submission, and Bing
  verification is done or declined;
- no claim on the changed pages goes beyond the documentation of the
  published release (0.1.1 since 2026-12-21).

**Results, 2026-12-21:**

| Criterion | Result |
|---|---|
| D-A deployed through the protected process; live site verifies | Met. Fast-forward merge after Required checks 50833186492 passed. `verify-live-site.py`: 598 of 598 files identical to the deployed artifact, 0 failures. The committed script stopped at the new `@graph` structured data; this pull request teaches it that form, and the run above used that version |
| D-B `/faq/` and `/llms.txt` live, `/faq/` in the sitemap, earlier URLs unchanged | Met. Both return 200. The sitemap went from 61 to 64 URLs: `/faq/` and two records were added and none removed. All 61 earlier URLs return 200. Seven crawler user agents get 200 for `/`, `/faq/` and `/llms.txt` |
| D-C no new accessibility findings or overflow | Met. Preview 50833174589: 0 of 44 page widths overflow; the same 8 accepted axe-core findings over 22 page scans; lychee 0 errors |
| D-D visibility baseline and first post-deploy snapshot archived | Met. Baseline of 2026-12-21; post-deploy website checks and the read-only snapshot `snapshot-2026-12-21T155041Z-post-deploy` |
| D-E Search Console sitemap submitted; Bing done or declined | Met on the owner's statement of 2026-12-21. Indexing is not confirmed; it is recorded from the owner's exports in L5. After deployment, the owner requested indexing for `/` and `/faq/` (2026-12-21) |
| D-F no claim beyond the published release's documentation | Met. The pages name 0.1.1, keep the experimental and not-independently-reviewed notice, and no `0.1.0` remains on `/faq/` |

**Search appearance, 2026-12-22:** pull request #35 was merged at
`f0e6387` (Required checks 51028412153) and deployed (51031771436).
Production checks:
- `verify-live-site.py`: 598 of 598 files, 0 failures.
- As Googlebot:
  - the SVG and ICO favicons and the social preview image return 200;
  - the WebSite node names "Isolyn";
  - the seven target pages carry `max-image-preview:large`, a
    self-canonical URL, a sitemap entry, `og:site_name` "Isolyn" and one
    H1;
  - each target page is in the main navigation and linked from the home
    page.
- Screenshots at 1280 and 500 px.

The search appearance baseline is kept with the evidence:
- the bare query `isolyn` is shared with unrelated products;
- Google screenshots are captured by the owner.

Rankings, citations, sitelinks and traffic are observed in L5, not required
for closure.

## 4. Public artifacts

| Item | Link | Published (UTC) |
|---|---|---|
| Issues | [#26](https://github.com/aamirabid-org/isolyn/issues/26), [#27](https://github.com/aamirabid-org/isolyn/issues/27) | 2026-12-15 16:38 |
| Discussions | [#28 D1, pinned](https://github.com/aamirabid-org/isolyn/discussions/28), [#29](https://github.com/aamirabid-org/isolyn/discussions/29), [#30](https://github.com/aamirabid-org/isolyn/discussions/30) | 2026-12-15 16:43 |
| LinkedIn | https://lnkd.in/p/dufJYCj9 | 2026-12-15 18:49 |
| Show HN | [50909334](https://news.ycombinator.com/item?id=50909334); [50950030](https://news.ycombinator.com/item?id=50950030) | 2026-12-15 19:13; 2026-12-18 11:35 |
| Rust Users Forum | https://users.rust-lang.org/t/144465 | 2026-12-15 19:29 |
| YouTube | [explainer](https://www.youtube.com/watch?v=wC_7OPq65gU); Shorts [eqhgMbnqXG4](https://www.youtube.com/shorts/eqhgMbnqXG4), [p84coG2V9fg](https://www.youtube.com/shorts/p84coG2V9fg), [l1zRApyHJQA](https://www.youtube.com/shorts/l1zRApyHJQA) | 2026-12-17 14:42 to 15:13 |
| Reddit r/rust | [post](https://www.reddit.com/r/rust/comments/1yntn23/isolyn_one_rust_api_for_wasm_modules_and_gvisor/), removed under Rule 7 (announcement eligibility; decision accepted) | Owner-confirmed |
| A1 | [Why a Common Execution Interface Must Not Hide Security Boundaries](https://www.linkedin.com/pulse/why-common-execution-interface-must-hide-security-boundaries-abid-xhe2f/) | 2026-12-18 14:18 |
| A2 | [Understanding the cost of fresh sandbox execution](https://www.linkedin.com/pulse/understanding-cost-fresh-sandbox-execution-aamir-abid-pdy3f/) | 2026-12-22 11:04 |
| Release 0.1.1 (security maintenance) | [GitHub pre-release v0.1.1](https://github.com/aamirabid-org/isolyn/releases/tag/v0.1.1); [crates.io 0.1.1](https://crates.io/crates/isolyn/0.1.1) | 2026-12-21 |

Third-party reference, not a publication by the owner: the
[Origin Tech listing](https://origintech.live/products/isolyn), verified on
2026-12-21. It is discoverability evidence only: not independent security
validation and not adoption.

Engagement and adoption are recorded in [ADOPTION.md](ADOPTION.md).

## 5. Integrity

The release revision `e58625d`, tag `v0.1.0`, the six release assets and
crates.io `isolyn 0.1.0` (checksum `09e6b0d3…`) are unchanged.

0.1.1 was published from `73255cd`:
- tag object `aba7154`;
- six assets, with checksums and attestations verified;
- crates.io checksum `449cc08f…c517`.

The engine source (`src/`) is identical between `e58625d` and `main`. Only
the version and the exact Wasmtime pins in `Cargo.toml` changed, together
with `Cargo.lock`. Historical benchmarks and the frozen R1 evidence are
unchanged. R2 keeps its pinned 48.0.11 environment, and its confirmatory
execution is on hold until the owner's research decision.

## 6. Resources

**M7 runner use:** 1,650 minutes, billed $0, as of 2026-12-22
([actions ledger](../../project/actions-ledger.md)). That figure includes:
- the 6 minutes deferred from closure PR #25;
- the security maintenance and 0.1.1 publication runs;
- the website discoverability runs.

The closure pull request #36 was merged by fast-forward at `664d7a1` on
2026-12-22 after Required checks 51048195396 passed. The post-merge runs
51050576639 (Linux verification) and 51050577135 (deploy) passed, and
`verify-live-site.py` found 602 of 602 files identical to the deployed
artifact, with 0 failures. The labels `benchmark reproduction` and `usage
report` were created before the pull request, and both issue forms are on
`main`. Its three runs used 73 minutes, bringing **M7 runner use at the L4
closure** to 1,723 minutes, billed $0 (ledger). There is
no new spending. Publication of 0.1.1 to crates.io and GitHub used no runner
time.
