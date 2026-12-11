# GitHub Actions usage ledger

M5 may use up to 1,500 Actions job-minutes within the organization's included
allowance. The organization's Actions budget is $0 with further usage
prevented, so exceeding the allowance blocks runs instead of charging.

Each row is one completed run. Minutes are per job, rounded up to a whole
minute as GitHub bills them, and split by runner architecture. Rows come from
`scripts/actions-minutes.sh RUN_ID`. Runs in progress are added when they
complete.

## Billing snapshots

GitHub's billing summary lags behind completed runs.

| Date (UTC) | Linux x64 minutes | Linux ARM64 minutes | Net charge |
| --- | --- | --- | --- |
| 2026-12-11, before M5 implementation | 364 | 149 | $0 |
| 2026-12-11, after the first M5 runs | 399 | 162 | $0 |

## M5 runs

| Run | Workflow | Commit | Event | Result | x64 | ARM64 |
| --- | --- | --- | --- | --- | --- | --- |
| [48689758520](https://github.com/aamirabid-org/isolyn/actions/runs/48689758520) | Linux verification | `a78ac14` | push | success | 21 | 8 |
| [48689796628](https://github.com/aamirabid-org/isolyn/actions/runs/48689796628) | Native gVisor verification | `a78ac14` | dispatch | success | 5 | 0 |
| [48691120523](https://github.com/aamirabid-org/isolyn/actions/runs/48691120523) | Dependency policy | `f8e45ec` | push | success | 1 | 0 |
| [48691120338](https://github.com/aamirabid-org/isolyn/actions/runs/48691120338) | Linux verification | `f8e45ec` | push | standard jobs failed (unused import); rest cancelled | 18 | 5 |
| [48691149076](https://github.com/aamirabid-org/isolyn/actions/runs/48691149076) | Native gVisor verification | `f8e45ec` | dispatch | success | 8 | 0 |
| [48691699216](https://github.com/aamirabid-org/isolyn/actions/runs/48691699216) | Linux verification | `d7bf00c` | push | cancelled, superseded | 12 | 7 |
| [48693208689](https://github.com/aamirabid-org/isolyn/actions/runs/48693208689) | Dependency policy | `9e6d255` | push | success | 1 | 0 |
| [48693208557](https://github.com/aamirabid-org/isolyn/actions/runs/48693208557) | Linux verification | `9e6d255` | push | cancelled, superseded | 10 | 5 |

**Total:** 101 of 1,500 minutes (76 x64, 25 ARM64).

Superseded runs are cancelled once a newer commit carries the same checks, and commits are batched before pushing, to save minutes.
