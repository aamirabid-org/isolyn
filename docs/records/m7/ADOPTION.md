# M7 adoption record

<!-- description: The M7 adoption record: traffic captures, reach, launch publications, external references and engagement classified under the plan's adoption classes, kept separate from adoption. -->

This record follows the [M7 plan](M7_PLAN.md), §9.3 to §9.5. It is updated
monthly during the evaluation period. Every figure has a date and a source.
Gaps are recorded as gaps and never interpolated.

Only the last two classes in §9.4 count as adoption: confirmed integration
and repeat usage. Stars, forks, downloads, traffic and launch-venue numbers
are reach, not adoption. Maintainer activity, bots and CI are excluded.

## Captures

| Date (UTC) | Capture | Notes |
|---|---|---|
| 2026-12-15 12:26 | Baseline, before any launch planning output | Kept outside the repository; summarized below |
| 2026-12-15 16:37 | Pre-launch, immediately before the first public action | Kept outside the repository; summarized below |
| 2026-12-16 | Planned 24-hour capture | **Missed.** The 14-day traffic window in the next capture covers those days |
| 2026-12-18 11:55 | [traffic/2026-W51.json](traffic/2026-W51.json) | First capture after the launch, a catch-up for the missed 24-hour capture. Accepted by the owner on 2026-12-18 with its actual timestamp |
| 2026-12-21 15:50 | [traffic/2026-W52.json](traffic/2026-W52.json) | After 0.1.1 and the website discoverability deployment. Stars 8 (1 maintainer), views 762 (71 unique) in the 14-day window, crates.io 0.1.0 36 and 0.1.1 0 (counts update daily), reverse dependencies 0. Reach only |
| 2026-12-22 11:10 | Seven-day L5 snapshot | Kept outside the repository. Stars 8, forks 0, views 890 (75 unique) in the 14-day window, crates.io 56 in total (0.1.1: 19), reverse dependencies 0, no outside issues, discussion replies or pull requests. Reach only |

## Reach (not adoption)

| Measure | 2026-12-15, pre-launch | 2026-12-18 | Source |
|---|---:|---:|---|
| Stars | 3 (1 maintainer) | 6 (1 maintainer) | GitHub API |
| Forks | 0 | 0 | GitHub API |
| Watchers | 0 | 1 | GitHub API |
| Views, 14-day window (unique) | 370 (3) | 710 (47) | Traffic API |
| Views per day, Dec 15 / 16 / 17 (unique) | | 173 (21) / 54 (21) / 11 (7) | Traffic API |
| Referrers, 14-day window (unique) | github.com 55 (2), isolyn.dev 1 (1) | github.com 73 (7), news.ycombinator.com 6 (4), isolyn.dev 6 (1), reddit.com 2 (2), Google 1 (1), linkedin.com 1 (1), one other 1 (1) | Traffic API |
| Clones, 14-day window (unique) | 834 (99) | 1,328 (202) | Traffic API; includes CI |
| crates.io downloads, total | 33 | 36 (unchanged at 14:22) | crates.io API; includes CI and mirrors; does not identify users |
| Release x86_64 archive downloads | 11 | 13 | Releases API; includes CI |
| Reverse dependencies on crates.io | 0 | 0 | crates.io API |

## Launch publications

| Date (UTC) | Venue | Link | Evidence |
|---|---|---|---|
| 2026-12-15 16:38 to 16:43 | GitHub: issues #26 and #27; Discussions #28 to #30 (D1 pinned) | [#26](https://github.com/aamirabid-org/isolyn/issues/26), [#27](https://github.com/aamirabid-org/isolyn/issues/27), [#28](https://github.com/aamirabid-org/isolyn/discussions/28), [#29](https://github.com/aamirabid-org/isolyn/discussions/29), [#30](https://github.com/aamirabid-org/isolyn/discussions/30) | Verified |
| 2026-12-15 18:49 | LinkedIn | [post](https://lnkd.in/p/dufJYCj9) | Verified (public page) |
| 2026-12-15 19:13 | Hacker News, Show HN | [50909334](https://news.ycombinator.com/item?id=50909334) | Verified (HN API) |
| 2026-12-15 19:29 | Rust Users Forum, announcements | [topic 144465](https://users.rust-lang.org/t/144465) | Verified (forum API) |
| 2026-12-17 14:42 to 15:13 | YouTube explainer and three Shorts | [explainer](https://www.youtube.com/watch?v=wC_7OPq65gU), [1](https://www.youtube.com/shorts/eqhgMbnqXG4), [2](https://www.youtube.com/shorts/p84coG2V9fg), [3](https://www.youtube.com/shorts/l1zRApyHJQA) | Verified (public pages) |
| 2026-12-18 14:18 | LinkedIn article A1 | [article](https://www.linkedin.com/pulse/why-common-execution-interface-must-hide-security-boundaries-abid-xhe2f/) | Verified (public page) |
| 2026-12-22 11:04 | LinkedIn article A2 | [article](https://www.linkedin.com/pulse/understanding-cost-fresh-sandbox-execution-aamir-abid-pdy3f/) | Verified (public page); 0 likes and 0 comments at 11:10 |
| 2026-12-18 11:35 | Hacker News, second Show HN submission | [50950030](https://news.ycombinator.com/item?id=50950030) | Verified (HN API) |
| Before 2026-12-18 | Reddit r/rust | [post](https://www.reddit.com/r/rust/comments/1yntn23/isolyn_one_rust_api_for_wasm_modules_and_gvisor/), since removed by the moderators under Rule 7, "No Code Dumps" (owner-confirmed) | Existence verified (Reddit oEmbed); time, score, comments and removal owner-confirmed |

Launch-venue figures at 2026-12-18 (reach, never adoption):
- LinkedIn: 7 likes, 1 comment.
- HN: 3 points and 1 point.
- Forum: 27 views.
- YouTube: 21, 67, 35 and 4 views.

## External references (discoverability, not adoption)

| Date (UTC) | Reference | Link | Classification |
|---|---|---|---|
| 2026-12-21 | Origin Tech directory listing (T1 in the external publication ledger) | [origintech.live/products/isolyn](https://origintech.live/products/isolyn) | A third-party discoverability reference, verified on 2026-12-21. It restates the experimental and not-independently-reviewed status. The directory's "reviewed by hand" note is its own editorial check. It is not independent security validation and not adoption |

Search indexing and search or answer-engine visibility are recorded at the
L5 checkpoints from the owner's Search Console and Bing exports, kept
separate from this table. Submission, on 2026-12-21 by the owner, is not
indexing.

## Engagement and adoption by class

The §9.4 classes, preceded by expressed interest, which §9.4 does not
count.

| Class | Count | Entries |
|---|---:|---|
| Expressed interest (not a §9.4 class) | 1 | 2026-12-16, LinkedIn comment on the launch post: intends to try Isolyn and give feedback. Verified |
| Question | 1 | Reddit r/rust launch post: a technical question about the refusal mechanism and structured error handling. Owner-confirmed; the content is not readable by the maintainer's tools. Kept as historical evidence after the post's removal |
| Reported trial | 0 | |
| External contribution | 0 | Issues #26 and #27 have no takers |
| Integration request | 0 | |
| Confirmed integration | 0 | |
| Repeat usage | 0 | |

**Demonstrated adoption: none.** The release, downloads, stars and the
feedback above show engineering progress and early interest, not confirmed
use.

## Reproductions received

None.

## Feedback themes

- The one technical question so far concerns refusal and error handling,
  the core of the design.
- Moderation friction at two venues, recorded in the L4 acceptance record:
  - every comment on the first Show HN is dead;
  - the owner's follow-up reply on the Rust forum was hidden after flags.
- The r/rust removal concerned the subreddit's eligibility criteria for
  new library announcements, not the product. It is not counted as
  feedback.
