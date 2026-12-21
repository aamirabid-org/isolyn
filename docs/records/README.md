# Development records

Plans, reviews, reports and decisions from each milestone, kept as they were written. They are historical: they can describe states that have since changed and name file paths from before the M7 documentation reorganisation.

- **Old paths.** [`PATH_MANIFEST.tsv`](PATH_MANIFEST.tsv) maps every file moved in M7 from its old path to its new one. For each file it gives its blob at `v0.1.0`, the commit that moved it and the commits that corrected its links.
- **What changed in a record.** When the records moved, only their link targets changed, so the links still resolve. The wording is unchanged. `scripts/check-link-only-changes.py` shows this for any two revisions.
- **Old public URLs.** Pages at their old addresses on isolyn.dev redirect to the new ones. [`m7/LEGACY_URLS.txt`](m7/LEGACY_URLS.txt) lists every URL the site served before the move, and CI tests each one.

| Milestone | Records |
|---|---|
| M7 | [Plan](m7/M7_PLAN.md) · [CI and repository governance](m7/M7_CI_GOVERNANCE.md) · [L1 acceptance and development pause](m7/M7_L1_ACCEPTANCE.md) · [L3 acceptance](m7/M7_L3_ACCEPTANCE.md) · [L2 acceptance](m7/M7_L2_ACCEPTANCE.md) · [Pre-launch content review](m7/M7_PRELAUNCH_CONTENT.md) · [Security maintenance: 0.1.1](m7/M7_SECURITY_MAINTENANCE_0.1.1.md) · [L4 website discoverability](m7/M7_L4_WEBSITE_DISCOVERABILITY.md) · [L4 acceptance](m7/M7_L4_ACCEPTANCE.md) · [Adoption record](m7/ADOPTION.md) |
| M6 | [Plan](m6/M6_PLAN.md) · [Acceptance report](m6/M6_ACCEPTANCE.md) · [G2 release candidate report](m6/G2_RELEASE_CANDIDATE.md) · [0.1.0 release notes](m6/RELEASE_NOTES_v0.1.0.md) |
| M5 | [Plan](m5/M5_PLAN.md) · [Competitor proposal (C1)](m5/M5_C1_COMPETITORS.md) · [Tier C addendum](m5/M5_C1_TIER_C_ADDENDUM.md) · [Native disconnect analysis](m5/M5_NATIVE_DISCONNECT.md) · [Repository review](m5/REPOSITORY_REVIEW.md) · [Name check](m5/NAME_RESEARCH.md) |
| M4 | [Plan](m4/M4_PLAN.md) |
| M3 | [Plan](m3/M3_PLAN.md) |
