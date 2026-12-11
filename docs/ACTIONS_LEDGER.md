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
| [48693439810](https://github.com/aamirabid-org/isolyn/actions/runs/48693439810) | Linux verification | `2fb06e6` | push | cancelled, superseded | 19 | 8 |
| [48693440092](https://github.com/aamirabid-org/isolyn/actions/runs/48693440092) | Native gVisor verification | `2fb06e6` | dispatch | failure: AWS-hosted runner refused to execute from `/run`; stage moved to `/var/lib` | 6 | 0 |
| [48694600007](https://github.com/aamirabid-org/isolyn/actions/runs/48694600007) | Linux verification | `5343d79` | push | success | 23 | 7 |
| [48694609166](https://github.com/aamirabid-org/isolyn/actions/runs/48694609166) | Native gVisor verification | `5343d79` | dispatch | failure: descriptor check matched a guest path; fixed to compare file identity | 8 | 0 |
| [48694614077](https://github.com/aamirabid-org/isolyn/actions/runs/48694614077) | Service soak | `5343d79` | dispatch | success (30-minute Wasmtime soak) | 36 | 0 |
| [48696080550](https://github.com/aamirabid-org/isolyn/actions/runs/48696080550) | Linux verification | `df275c8` | push | success | 21 | 6 |
| [48696080593](https://github.com/aamirabid-org/isolyn/actions/runs/48696080593) | Native gVisor verification | `df275c8` | dispatch | failure: new test configurations lacked the sandbox loopback opt-in | 7 | 0 |
| [48696702561](https://github.com/aamirabid-org/isolyn/actions/runs/48696702561) | Linux verification | `fb6f17e` | push | success (first gated run) | 23 | 8 |
| [48696709767](https://github.com/aamirabid-org/isolyn/actions/runs/48696709767) | Linux verification | `615a227` | dispatch | failure, intended: injected-slowdown gate demonstration | 23 | 7 |
| [48697141863](https://github.com/aamirabid-org/isolyn/actions/runs/48697141863) | Native gVisor verification | `6363cd6` | dispatch | failure: benchmark policies lacked the sandbox loopback opt-in | 6 | 0 |
| [48697141950](https://github.com/aamirabid-org/isolyn/actions/runs/48697141950) | Linux verification | `6363cd6` | push | cancelled, superseded | 19 | 9 |
| [48698071331](https://github.com/aamirabid-org/isolyn/actions/runs/48698071331) | Native gVisor verification | `00aa311` | dispatch | failure: one disconnect not released within 10 s (under investigation) | 7 | 0 |
| [48698071482](https://github.com/aamirabid-org/isolyn/actions/runs/48698071482) | Linux verification | `00aa311` | push | cancelled, superseded | 20 | 8 |

**Total:** 372 of 1,500 minutes (294 x64, 78 ARM64).

Superseded runs are cancelled once a newer commit carries the same checks, and commits are batched before pushing, to save minutes.
