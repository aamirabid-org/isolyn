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
| [48699336591](https://github.com/aamirabid-org/isolyn/actions/runs/48699336591) | Linux verification | `0a86b51` | push | cancelled, superseded | 18 | 9 |
| [48699336597](https://github.com/aamirabid-org/isolyn/actions/runs/48699336597) | Native gVisor verification | `0a86b51` | dispatch | failure: startup-cancel test left an empty workload cgroup (disconnect blocker) | 7 | 0 |
| [48700306112](https://github.com/aamirabid-org/isolyn/actions/runs/48700306112) | Linux verification | `5f26f5e` | push | success | 22 | 8 |
| [48700306392](https://github.com/aamirabid-org/isolyn/actions/runs/48700306392) | Native gVisor verification | `5f26f5e` | dispatch | failure: concurrency benchmark asked for a 30 s timeout above the gVisor ceiling | 7 | 0 |
| [48700963144](https://github.com/aamirabid-org/isolyn/actions/runs/48700963144) | Linux verification | `b26f8c1` | push | success | 27 | 7 |
| [48700978340](https://github.com/aamirabid-org/isolyn/actions/runs/48700978340) | Competitor comparison | `b26f8c1` | dispatch | success (KVM probe: device present, access denied) | 1 | 0 |
| [48702053915](https://github.com/aamirabid-org/isolyn/actions/runs/48702053915) | Linux verification | `987bf81` | push | success | 23 | 9 |
| [48702063455](https://github.com/aamirabid-org/isolyn/actions/runs/48702063455) | Competitor comparison | `987bf81` | dispatch | success (KVM probe with udev rule: VM and vCPU created) | 1 | 0 |
| [48702067893](https://github.com/aamirabid-org/isolyn/actions/runs/48702067893) | Native gVisor verification | `987bf81` | dispatch | failure: startup cancellation left an empty cgroup (evidence kept) | 6 | 0 |
| [48702958973](https://github.com/aamirabid-org/isolyn/actions/runs/48702958973) | Dependency policy | `59ef599` | push | success | 1 | 0 |
| [48702959125](https://github.com/aamirabid-org/isolyn/actions/runs/48702959125) | Linux verification | `59ef599` | push | failure: evidence index check (unindexed files) | 1 | 0 |
| [48702969441](https://github.com/aamirabid-org/isolyn/actions/runs/48702969441) | Competitor comparison | `59ef599` | dispatch | success (Extism session 1) | 11 | 0 |
| [48703238493](https://github.com/aamirabid-org/isolyn/actions/runs/48703238493) | Linux verification | `0d2e0d5` | push | failure: evidence index check (unindexed files) | 1 | 0 |
| [48703249343](https://github.com/aamirabid-org/isolyn/actions/runs/48703249343) | Native gVisor verification | `0d2e0d5` | dispatch | failure, intended: regression test reproduces the orphaned cgroup before the fix | 6 | 0 |
| [48705295258](https://github.com/aamirabid-org/isolyn/actions/runs/48705295258) | Linux verification | `09c738a` | push | failure: evidence index check (unindexed files) | 1 | 0 |
| [48705306765](https://github.com/aamirabid-org/isolyn/actions/runs/48705306765) | Native gVisor verification | `09c738a` | dispatch | success (disconnect fix verified) | 8 | 0 |
| [48705311105](https://github.com/aamirabid-org/isolyn/actions/runs/48705311105) | Competitor comparison | `09c738a` | dispatch | success (Extism session 2) | 13 | 0 |
| [48705315732](https://github.com/aamirabid-org/isolyn/actions/runs/48705315732) | Competitor comparison | `09c738a` | dispatch | success (Extism session 3) | 13 | 0 |
| [48712626645](https://github.com/aamirabid-org/isolyn/actions/runs/48712626645) | Linux verification | `47ba938` | push | success | 1 | 0 |
| [48734386420](https://github.com/aamirabid-org/isolyn/actions/runs/48734386420) | Linux verification | `01613a7` | push | success | 1 | 0 |
| [48751710743](https://github.com/aamirabid-org/isolyn/actions/runs/48751710743) | Linux verification | `7af1965` | push | success | 1 | 0 |
| [48751721963](https://github.com/aamirabid-org/isolyn/actions/runs/48751721963) | Native gVisor verification | `7af1965` | dispatch | success (15-minute native soak) | 24 | 0 |
| [48751811594](https://github.com/aamirabid-org/isolyn/actions/runs/48751811594) | Service soak | `7af1965` | dispatch | success (admission contention) | 11 | 0 |
| [48752490170](https://github.com/aamirabid-org/isolyn/actions/runs/48752490170) | Linux verification | `6c60b14` | push | success | 28 | 7 |
| [48752502543](https://github.com/aamirabid-org/isolyn/actions/runs/48752502543) | Native gVisor verification | `6c60b14` | dispatch | failure: nsjail results directory collided with the staged binary | 8 | 0 |
| [48756551346](https://github.com/aamirabid-org/isolyn/actions/runs/48756551346) | Linux verification | `29666a3` | push | success | 1 | 0 |
| [48756595601](https://github.com/aamirabid-org/isolyn/actions/runs/48756595601) | Linux verification | `ebbd4f8` | push | success | 26 | 8 |
| [48756606955](https://github.com/aamirabid-org/isolyn/actions/runs/48756606955) | Native gVisor verification | `ebbd4f8` | dispatch | failure: nsjail output check exceeded the service body limit | 8 | 0 |
| [48765386329](https://github.com/aamirabid-org/isolyn/actions/runs/48765386329) | Linux verification | `cc2a716` | push | success | 1 | 0 |
| [48766398832](https://github.com/aamirabid-org/isolyn/actions/runs/48766398832) | Linux verification | `82b6429` | push | cancelled, superseded | 24 | 8 |
| [48766409159](https://github.com/aamirabid-org/isolyn/actions/runs/48766409159) | Native gVisor verification | `82b6429` | dispatch | completed, but invalid: nsjail could not launch any child (exit 255); results discarded | 9 | 0 |
| [48767961706](https://github.com/aamirabid-org/isolyn/actions/runs/48767961706) | Linux verification | `b9f0664` | push | cancelled, superseded | 10 | 6 |
| [48768014787](https://github.com/aamirabid-org/isolyn/actions/runs/48768014787) | Native gVisor verification | `b9f0664` | dispatch | cancelled: nsjail session 2 stopped after session 1 was found invalid | 1 | 0 |
| [48768020714](https://github.com/aamirabid-org/isolyn/actions/runs/48768020714) | Native gVisor verification | `b9f0664` | dispatch | cancelled: nsjail session 3 stopped after session 1 was found invalid | 1 | 0 |
| [48767970938](https://github.com/aamirabid-org/isolyn/actions/runs/48767970938) | Native gVisor verification | `b9f0664` | dispatch | failure: OpenSandbox setup, `pip show \| head` broke the pipe under `pipefail` | 5 | 0 |
| [48768226497](https://github.com/aamirabid-org/isolyn/actions/runs/48768226497) | Linux verification | `01bb20a` | push | cancelled, superseded | 13 | 6 |
| [48768227031](https://github.com/aamirabid-org/isolyn/actions/runs/48768227031) | Native gVisor verification | `01bb20a` | dispatch | failure, diagnostic: nsjail child could not create `/proc` in the chroot (root cause of 48766409159) | 9 | 0 |
| [48768688310](https://github.com/aamirabid-org/isolyn/actions/runs/48768688310) | Native gVisor verification | `dfefefb` | dispatch | failure: OpenSandbox upload rejected (`INVALID_FILE_METADATA`) | 8 | 0 |
| [48768690475](https://github.com/aamirabid-org/isolyn/actions/runs/48768690475) | Linux verification | `dfefefb` | push | cancelled, superseded | 17 | 9 |
| [48769633674](https://github.com/aamirabid-org/isolyn/actions/runs/48769633674) | Linux verification | `e161111` | push | cancelled, superseded | 11 | 6 |
| [48769633938](https://github.com/aamirabid-org/isolyn/actions/runs/48769633938) | Native gVisor verification | `e161111` | dispatch | success (nsjail session 1) | 11 | 0 |
| [48770097451](https://github.com/aamirabid-org/isolyn/actions/runs/48770097451) | Native gVisor verification | `943a0e1` | dispatch | completed, excluded: OpenSandbox command timings included execd's 200 ms stream hold; checks kept | 21 | 0 |
| [48770097456](https://github.com/aamirabid-org/isolyn/actions/runs/48770097456) | Linux verification | `943a0e1` | push | success | 23 | 9 |
| [48771418644](https://github.com/aamirabid-org/isolyn/actions/runs/48771418644) | Native gVisor verification | `943a0e1` | dispatch | success (nsjail session 2) | 11 | 0 |
| [48771424485](https://github.com/aamirabid-org/isolyn/actions/runs/48771424485) | Native gVisor verification | `943a0e1` | dispatch | success (nsjail session 3) | 11 | 0 |
| [48773416687](https://github.com/aamirabid-org/isolyn/actions/runs/48773416687) | Linux verification | `89ba79d` | push | cancelled, superseded | 12 | 7 |
| [48773417036](https://github.com/aamirabid-org/isolyn/actions/runs/48773417036) | Native gVisor verification | `89ba79d` | dispatch | cancelled: OpenSandbox timing still included the stream hold | 3 | 0 |
| [48773422347](https://github.com/aamirabid-org/isolyn/actions/runs/48773422347) | Native gVisor verification | `89ba79d` | dispatch | cancelled: OpenSandbox timing still included the stream hold | 3 | 0 |
| [48773902622](https://github.com/aamirabid-org/isolyn/actions/runs/48773902622) | Linux verification | `a8db6bf` | push | failure: health reported an execution finished before its service slot was released (fixed in `8e418e1`) | 24 | 9 |
| [48773902790](https://github.com/aamirabid-org/isolyn/actions/runs/48773902790) | Native gVisor verification | `a8db6bf` | dispatch | success (OpenSandbox session 1) | 23 | 0 |
| [48773908355](https://github.com/aamirabid-org/isolyn/actions/runs/48773908355) | Native gVisor verification | `a8db6bf` | dispatch | success (OpenSandbox session 2) | 24 | 0 |
| [48773914419](https://github.com/aamirabid-org/isolyn/actions/runs/48773914419) | Native gVisor verification | `a8db6bf` | dispatch | success (OpenSandbox session 3) | 23 | 0 |
| [48779079501](https://github.com/aamirabid-org/isolyn/actions/runs/48779079501) | Linux verification | `4a94c23` | push | success (final M5 regression) | 28 | 9 |
| [48779087576](https://github.com/aamirabid-org/isolyn/actions/runs/48779087576) | Native gVisor verification | `4a94c23` | dispatch | success (final M5 native regression) | 10 | 0 |
| [48781839232](https://github.com/aamirabid-org/isolyn/actions/runs/48781839232) | Linux verification | `9ab2d4c` | push | success (documentation only) | 1 | 0 |
| [48782848076](https://github.com/aamirabid-org/isolyn/actions/runs/48782848076) | Linux verification | `6764833` | push | success (closure regression) | 24 | 6 |
| [48782848465](https://github.com/aamirabid-org/isolyn/actions/runs/48782848465) | Native gVisor verification | `6764833` | dispatch | success (cleanup fault injection and closure native regression) | 8 | 0 |
| [48783595128](https://github.com/aamirabid-org/isolyn/actions/runs/48783595128) | Dependency policy | `6764833` | dispatch | success (current advisory database) | 1 | 0 |
| [48785199509](https://github.com/aamirabid-org/isolyn/actions/runs/48785199509) | Linux verification | `eecdb74` | push | attempt 1: one intermittent ARM64 interface-test failure ([log](../benchmarks/m5-linux-arm64-48785199509-slow-clients-failure.log)); attempt 2, failed job only: success | 23 | 14 |

**Total:** 1,178 of 1,500 minutes (963 x64, 215 ARM64), runs completed by 2026-12-11 13:07 UTC. The M5 closure allowance of 100 minutes approved on 2026-12-11 covers the last five runs (77 minutes). For a rerun, `scripts/actions-minutes.sh` also lists the jobs carried over from the first attempt; the row above counts each job once.

Superseded runs are cancelled once a newer commit carries the same checks, and commits are batched before pushing, to save minutes.

## M6 runs

Cap: 700 minutes and $0, approved on 2026-12-11 (O10). The first row ran after the M5 total above was recorded, so it is counted here.

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [48788961685](https://github.com/aamirabid-org/isolyn/actions/runs/48788961685) | Linux verification | `2352d4f` | push | success (documentation only) | 1 | 0 |
| [48794115501](https://github.com/aamirabid-org/isolyn/actions/runs/48794115501) | Linux verification | `373b6ee` | push | success (R16 rename) | 26 | 8 |
| [48801943689](https://github.com/aamirabid-org/isolyn/actions/runs/48801943689) | Linux verification | `ce78f4f` | push | success (repository readiness; first minimum-Rust and packaged-crate job) | 30 | 9 |
| [48801943550](https://github.com/aamirabid-org/isolyn/actions/runs/48801943550) | Dependency policy | `ce78f4f` | push | success | 1 | 0 |
| [48801959058](https://github.com/aamirabid-org/isolyn/actions/runs/48801959058) | Release artefacts | `ce78f4f` | dispatch | failure: `cargo-cyclonedx --version` must be called as `cargo cyclonedx` (fixed in `9696fc0`) | 1 | 0 |
| [48802212076](https://github.com/aamirabid-org/isolyn/actions/runs/48802212076) | Release artefacts | `9696fc0` | dispatch | success (first release candidate, [evidence](../benchmarks/m6-release-candidate-48802212076.log)) | 9 | 5 |
| [48804514122](https://github.com/aamirabid-org/isolyn/actions/runs/48804514122) | Linux verification | `36784ac` | push | failure: the documentation site link check found the index page's links one level off (fixed in `29f3564`) | 1 | 0 |
| [48804532588](https://github.com/aamirabid-org/isolyn/actions/runs/48804532588) | Release artefacts | `36784ac` | dispatch | success (second release candidate) | 10 | 5 |
| [48804706058](https://github.com/aamirabid-org/isolyn/actions/runs/48804706058) | Linux verification | `29f3564` | push | failure: intermittent ARM64 shutdown-test race ([log](../benchmarks/m6-linux-arm64-48804706058-shutdown-race.log)); every other job passed, including the site link check | 29 | 8 |
| [48805948776](https://github.com/aamirabid-org/isolyn/actions/runs/48805948776) | Install verification | `29f3564` | dispatch | success ([evidence](../benchmarks/m6-install-verification-48805948776.log)) | 22 | 7 |
| [48808080784](https://github.com/aamirabid-org/isolyn/actions/runs/48808080784) | Linux verification | `bde2006` | push | failure: intermittent ARM64 disconnect-test race ([log](../benchmarks/m6-linux-arm64-48808080784-disconnect-race.log)); every other job passed | 30 | 7 |
| [48810809248](https://github.com/aamirabid-org/isolyn/actions/runs/48810809248) | Linux verification | `20dc650` | push | success (G1 closing regression) | 31 | 9 |
| [48813315707](https://github.com/aamirabid-org/isolyn/actions/runs/48813315707) | Native gVisor verification | `20dc650` | dispatch | success (G1 native regression: 17 native and 4 native service tests) | 9 | 0 |
| [48816150121](https://github.com/aamirabid-org/isolyn/actions/runs/48816150121) | Linux verification | `44c06ed` | push | success (documentation only) | 1 | 0 |
| [48819328447](https://github.com/aamirabid-org/isolyn/actions/runs/48819328447) | Dependency policy | `9e050d2` | push | success | 1 | 0 |
| [48819328450](https://github.com/aamirabid-org/isolyn/actions/runs/48819328450) | Linux verification | `9e050d2` | push | failure: the site link check found one wrong anchor in the evidence index (fixed in `46f25c5`) | 1 | 0 |
| [48819343740](https://github.com/aamirabid-org/isolyn/actions/runs/48819343740) | Native gVisor verification | `9e050d2` | dispatch | cancelled: superseded by `46f25c5` | 1 | 0 |
| [48819351724](https://github.com/aamirabid-org/isolyn/actions/runs/48819351724) | Release artefacts | `9e050d2` | dispatch | cancelled: superseded by `46f25c5` | 1 | 0 |
| [48819514297](https://github.com/aamirabid-org/isolyn/actions/runs/48819514297) | Linux verification | `46f25c5` | push | success (documentation only) | 1 | 0 |
| [48819523840](https://github.com/aamirabid-org/isolyn/actions/runs/48819523840) | Linux verification | `46f25c5` | dispatch | success (G2 candidate: every job, including the publish dry run) | 36 | 7 |
| [48819530941](https://github.com/aamirabid-org/isolyn/actions/runs/48819530941) | Native gVisor verification | `46f25c5` | dispatch | success (G2 candidate: 17 native and 4 native service tests) | 8 | 0 |
| [48819539037](https://github.com/aamirabid-org/isolyn/actions/runs/48819539037) | Release artefacts | `46f25c5` | dispatch | success (G2 release candidate, [evidence](../benchmarks/m6-release-candidate-48819539037.log)) | 9 | 5 |
| [48821718316](https://github.com/aamirabid-org/isolyn/actions/runs/48821718316) | Install verification | `46f25c5` | dispatch | success (G2 candidate, [evidence](../benchmarks/m6-install-verification-48821718316.log)) | 22 | 5 |
| [48823488041](https://github.com/aamirabid-org/isolyn/actions/runs/48823488041) | Linux verification | `4e31f45` | push | not started: GitHub blocked the job because the account's included December minutes are used up and the budget is $0 | 0 | 0 |
| [48826059712](https://github.com/aamirabid-org/isolyn/actions/runs/48826059712) | Linux verification | `b9bc404` | push | not started: GitHub billing refused the job (private repository, allowance used up) | 0 | 0 |
| [48828159740](https://github.com/aamirabid-org/isolyn/actions/runs/48828159740) | Linux verification | `b1f08f9` | push | not started: GitHub billing refused the job (private repository, allowance used up) | 0 | 0 |
| [48843640526](https://github.com/aamirabid-org/isolyn/actions/runs/48843640526) attempt 1 | Linux verification | `e58625d` | push | not started: GitHub billing refused the job (private repository, allowance used up) | 0 | 0 |
| [48843640540](https://github.com/aamirabid-org/isolyn/actions/runs/48843640540) attempt 1 | Dependency policy | `e58625d` | push | not started: GitHub billing refused the job (private repository, allowance used up) | 0 | 0 |

The Documentation site runs on `9e050d2`, `46f25c5` and `4e31f45` were skipped while private and used no minutes.

On 2026-12-11 the organisation's December usage reached 2,070 minutes: 1,619 Linux and 451 Linux ARM64. That is above the 2,000 included minutes, so GitHub blocks further private runs until the allowance resets on 2027-01-01. The net cost is $0. The M6 cap counts only M6 runs, so the account allowance ran out before the cap was reached.

**Total:** 356 of 700 minutes (281 x64, 75 ARM64), runs completed by 2026-12-11. The blocked runs above add 0.

## M6 runs on public runners

The repository became public on 2026-12-11. Every run from then on reported 0 billable minutes on GitHub-hosted standard runners, read from each run's timing API. The minutes below are runner time, each job rounded up to a whole minute, recorded for traceability. They do not count against the M6 cap or the account allowance.

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [48843640526](https://github.com/aamirabid-org/isolyn/actions/runs/48843640526) attempt 2 | Linux verification | `e58625d` | push (re-run) | success | 19 | 7 |
| [48843640540](https://github.com/aamirabid-org/isolyn/actions/runs/48843640540) attempt 2 | Dependency policy | `e58625d` | push (re-run) | success | 1 | 0 |
| [48843753880](https://github.com/aamirabid-org/isolyn/actions/runs/48843753880) | Linux verification | `e58625d` | dispatch | success (release revision, full scope) | 21 | 6 |
| [48844182966](https://github.com/aamirabid-org/isolyn/actions/runs/48844182966) | Native gVisor verification | `e58625d` | dispatch | success: 17 native and 4 service tests ([evidence](../benchmarks/m6-native-public-48844182966.log)) | 6 | 0 |
| [48844189844](https://github.com/aamirabid-org/isolyn/actions/runs/48844189844) | Dependency policy | `e58625d` | dispatch | success | 1 | 0 |
| [48844195296](https://github.com/aamirabid-org/isolyn/actions/runs/48844195296) | Documentation site | `e58625d` | dispatch | success: built, link-checked and deployed | 2 | 0 |
| [48845756933](https://github.com/aamirabid-org/isolyn/actions/runs/48845756933) | Release artefacts | `e58625d` (`v0.1.0`) | dispatch | success, with build provenance ([evidence](../benchmarks/m6-release-48845756933.log)) | 7 | 3 |
| [48846694220](https://github.com/aamirabid-org/isolyn/actions/runs/48846694220) | Install verification | `e58625d` (`v0.1.0`) | dispatch | success: 8 of 8 ([evidence](../benchmarks/m6-install-verification-48846694220.log)) | 13 | 5 |
| [48860335036](https://github.com/aamirabid-org/isolyn/actions/runs/48860335036) | Linux verification | `c509096` | pull request #1 | success (required checks before landing) | 19 | 7 |
| [48861570119](https://github.com/aamirabid-org/isolyn/actions/runs/48861570119) | Documentation site | `c509096` | push | success | 2 | 0 |
| [48861570163](https://github.com/aamirabid-org/isolyn/actions/runs/48861570163) | Linux verification | `c509096` | push | success | 21 | 7 |
| [48861601019](https://github.com/aamirabid-org/isolyn/actions/runs/48861601019) | Published release verification | `c509096` | dispatch | success: 8 of 8 from crates.io and the public release ([evidence](../benchmarks/m6-published-verification-48861601019.log)) | 13 | 5 |

The skipped Documentation site push runs on `e58625d` (both attempts) used no minutes.

**Public-runner total:** 165 runner minutes (125 x64, 40 ARM64), billed $0. Runs triggered by the M6 acceptance commit itself are recorded with M7.

## M7 runs

M7 was authorised (L0) on 2026-12-12. Budget: $0 of new spending. All runs are on public runners, and each reported 0 billable minutes in its timing API. Minutes are runner time, each job rounded up, recorded for traceability. The first four rows were triggered by the M6 acceptance commit.

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [48863233156](https://github.com/aamirabid-org/isolyn/actions/runs/48863233156) | Linux verification | `19db375` | pull request #2 | success (documentation only; matrix skipped) | 1 | 0 |
| [48863332998](https://github.com/aamirabid-org/isolyn/actions/runs/48863332998) | Linux verification | `19db375` | dispatch | success (full suite on the M6 acceptance commit) | 19 | 7 |
| [48864783480](https://github.com/aamirabid-org/isolyn/actions/runs/48864783480) | Linux verification | `19db375` | push | success (documentation only) | 1 | 0 |
| [48864783505](https://github.com/aamirabid-org/isolyn/actions/runs/48864783505) | Documentation site | `19db375` | push | success | 2 | 0 |
| [48865854333](https://github.com/aamirabid-org/isolyn/actions/runs/48865854333) | Linux verification | `f3d93d0` | pull request #3 | success (CI governance change, every job and the gate) | 22 | 8 |
| [48867346149](https://github.com/aamirabid-org/isolyn/actions/runs/48867346149) | Linux verification | `f3d93d0` | push | success | 20 | 8 |
| [48867346023](https://github.com/aamirabid-org/isolyn/actions/runs/48867346023) | Documentation site | `f3d93d0` | push | success | 2 | 0 |
| [48867435268](https://github.com/aamirabid-org/isolyn/actions/runs/48867435268) | Linux verification | `3463622` | pull request #4 | success (validation: documentation only) | 2 | 0 |
| [48867445614](https://github.com/aamirabid-org/isolyn/actions/runs/48867445614) | Linux verification | `c2cfaf5` | pull request #5 | failure (validation: code only; intermittent HTTP test) | 23 | 9 |
| [48867459457](https://github.com/aamirabid-org/isolyn/actions/runs/48867459457) | Linux verification | `67cf272` | pull request #6 | success (validation: mixed) | 24 | 9 |
| [48867472469](https://github.com/aamirabid-org/isolyn/actions/runs/48867472469) | Linux verification | `a6ff149` | pull request #7 | failure (validation: intentional format error) | 19 | 5 |
| [48867487482](https://github.com/aamirabid-org/isolyn/actions/runs/48867487482) | Linux verification | `ca56717` | pull request #8 | failure (validation: intentional broken link) | 2 | 0 |
| [48867499390](https://github.com/aamirabid-org/isolyn/actions/runs/48867499390) | Linux verification | `bf99e2e` | pull request #9 | failure (validation: baseline only; intermittent HTTP test) | 22 | 7 |
| [48871486116](https://github.com/aamirabid-org/isolyn/actions/runs/48871486116) | Linux verification | `2a1408b` | pull request #10 | success (Priority 0 verification results, documentation only; recorded at L3) | 2 | 0 |
| [48871641750](https://github.com/aamirabid-org/isolyn/actions/runs/48871641750) | Linux verification | `2a1408b` | push | success (recorded at L3) | 2 | 0 |
| [48871641687](https://github.com/aamirabid-org/isolyn/actions/runs/48871641687) | Documentation site | `2a1408b` | push | success (recorded at L3) | 2 | 0 |
| [48873083177](https://github.com/aamirabid-org/isolyn/actions/runs/48873083177) | Linux verification | `4455345` | pull request #11 | failure (validation only: original test failed on ARM64) | 22 | 8 |
| [48873084372](https://github.com/aamirabid-org/isolyn/actions/runs/48873084372) | HTTP saturation test probe | `4455345` | pull request #11 | success (validation only: baseline of the original test) | 13 | 13 |
| [48875744099](https://github.com/aamirabid-org/isolyn/actions/runs/48875744099) | Linux verification | `42e132d` | pull request #11 | success (validation only: fixed test) | 20 | 9 |
| [48875744110](https://github.com/aamirabid-org/isolyn/actions/runs/48875744110) | HTTP saturation test probe | `42e132d` | pull request #11 | success (validation only: fixed test loops and diagnostic) | 22 | 22 |
| [48875870822](https://github.com/aamirabid-org/isolyn/actions/runs/48875870822) | Linux verification | `22f382b` | pull request #12 | success (test-only fix, every job and the gate) | 21 | 8 |
| [48879579702](https://github.com/aamirabid-org/isolyn/actions/runs/48879579702) | Linux verification | `22f382b` | push | success | 21 | 7 |
| [48879579611](https://github.com/aamirabid-org/isolyn/actions/runs/48879579611) | Documentation site | `22f382b` | push | success | 2 | 0 |
| [48881207170](https://github.com/aamirabid-org/isolyn/actions/runs/48881207170) | Linux verification | `247d89a` | pull request #13 | success (Priority 0 closure records, documentation only) | 2 | 0 |
| [48881295550](https://github.com/aamirabid-org/isolyn/actions/runs/48881295550) | Linux verification | `247d89a` | push | success | 2 | 0 |
| [48881295520](https://github.com/aamirabid-org/isolyn/actions/runs/48881295520) | Documentation site | `247d89a` | push | success | 2 | 0 |
| [48881408173](https://github.com/aamirabid-org/isolyn/actions/runs/48881408173) | Linux verification | `64364e9` | pull request #14 | success (M7 plan, documentation only) | 2 | 0 |
| [48881545979](https://github.com/aamirabid-org/isolyn/actions/runs/48881545979) | Linux verification | `64364e9` | push | success | 2 | 0 |
| [48881545919](https://github.com/aamirabid-org/isolyn/actions/runs/48881545919) | Documentation site | `64364e9` | push | success | 2 | 0 |
| [48883586730](https://github.com/aamirabid-org/isolyn/actions/runs/48883586730) | Linux verification | `f2565e8` | pull request #15 | failure (L1: old content-hashed asset name missing from the built site) | 2 | 0 |
| [48883675687](https://github.com/aamirabid-org/isolyn/actions/runs/48883675687) | Linux verification | `68c12dc` | pull request #15 | failure (L1: as above) | 2 | 0 |
| [48883930521](https://github.com/aamirabid-org/isolyn/actions/runs/48883930521) | Linux verification | `5d0e6ae` | pull request #15 | success (L1, every job and the gate) | 23 | 9 |
| [48886415988](https://github.com/aamirabid-org/isolyn/actions/runs/48886415988) | Linux verification | `5d0e6ae` | push | success | 22 | 7 |
| [48886415785](https://github.com/aamirabid-org/isolyn/actions/runs/48886415785) | Documentation site | `5d0e6ae` | push | success (L1 deploy) | 2 | 0 |
| [48888716946](https://github.com/aamirabid-org/isolyn/actions/runs/48888716946) | Linux verification | `d334730` | pull request #16 | success (L1 closure record, documentation only; recorded at L3) | 2 | 0 |
| [48888850679](https://github.com/aamirabid-org/isolyn/actions/runs/48888850679) | Linux verification | `d334730` | push | success (recorded at L3) | 2 | 0 |
| [48888850492](https://github.com/aamirabid-org/isolyn/actions/runs/48888850492) | Documentation site | `d334730` | push | success (recorded at L3) | 2 | 0 |

**Running total at the L1 pause:** 491 runner minutes (355 x64, 136 ARM64), billed $0. The [L1 acceptance record](../records/m7/M7_L1_ACCEPTANCE.md#35-resources) gives 479; reconciliation at L3 (2026-12-14) added six runs that the ledger had missed, each billed 0 ms in its timing API: the three that landed `2a1408b` (PR #10) and the three that landed the L1 closure record `d334730` (PR #16). Each of those jobs ran under a minute and is counted as one minute. No run took place during the pause.

### L3 runs

L3 was authorised on 2026-12-14. Same accounting as above.

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49317505145](https://github.com/aamirabid-org/isolyn/actions/runs/49317505145) | Linux verification | `51bea54` | pull request #17 | failure (documentation link check: two links to the L3 acceptance record, not yet written; engineering jobs skipped) | 2 | 0 |
| [49317608463](https://github.com/aamirabid-org/isolyn/actions/runs/49317608463) | Published release verification | `51bea54` | dispatch | success (11 jobs, including the new integration-examples job) | 21 | 6 |
| [49320616311](https://github.com/aamirabid-org/isolyn/actions/runs/49320616311) | Linux verification | `7fc0474` | pull request #17 | success (every job and the gate, with the integration examples) | 24 | 9 |
| [49322976152](https://github.com/aamirabid-org/isolyn/actions/runs/49322976152) | Linux verification | `19d12f9` | pull request #17 | success (stage A head; every job and the gate) | 25 | 8 |
| [49351506266](https://github.com/aamirabid-org/isolyn/actions/runs/49351506266) | Linux verification | `77f9756` | pull request #17 | success (corrections after the stage A review) | 23 | 7 |
| [49355339698](https://github.com/aamirabid-org/isolyn/actions/runs/49355339698) | Linux verification | `daa9e7e` | pull request #17 | success (final PR head; the merge gate) | 26 | 8 |
| [49358051232](https://github.com/aamirabid-org/isolyn/actions/runs/49358051232) | Linux verification | `daa9e7e` | push | success (merge of PR #17) | 24 | 8 |
| [49358051194](https://github.com/aamirabid-org/isolyn/actions/runs/49358051194) | Documentation site | `daa9e7e` | push | success (L3 deploy, Pages deployment 8544445257) | 2 | 0 |
| [49359663789](https://github.com/aamirabid-org/isolyn/actions/runs/49359663789) | Native gVisor verification | `daa9e7e` | dispatch, `example=e3` | success (stage B: E3 mixed mode, built and published binary) | 4 | 0 |
| [49360816047](https://github.com/aamirabid-org/isolyn/actions/runs/49360816047) | Published release verification | `daa9e7e` | dispatch | success (11 jobs, after the merge) | 21 | 6 |

**Running total at the L3 closure report:** 715 runner minutes (527 x64, 188 ARM64), billed $0. L3 itself used 224 (172 x64, 52 ARM64). The runs started by the pull request that lands this closure record cannot be listed in it; they are reported to the owner with the closure report and belong in the next ledger update.

### M7 L3 closure record (added in L2)

The runs that landed the L3 closure record ([PR #18](https://github.com/aamirabid-org/isolyn/pull/18)), reported to the owner with the closure report.

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49362891422](https://github.com/aamirabid-org/isolyn/actions/runs/49362891422) | Linux verification | `4b3c47a` | pull request #18 | success (closure record; every job and the gate) | 25 | 8 |
| [49365153943](https://github.com/aamirabid-org/isolyn/actions/runs/49365153943) | Linux verification | `4b3c47a` | push | success (merge of PR #18) | 25 | 7 |
| [49365153928](https://github.com/aamirabid-org/isolyn/actions/runs/49365153928) | Documentation site | `4b3c47a` | push | success (deploy, Pages deployment 8545361089) | 2 | 0 |

**Running total at the L3 final acceptance:** 782 runner minutes (579 x64, 203 ARM64), billed $0. The owner accepted this baseline on 2026-12-14 (UTC). L3 used 291 (224 x64, 67 ARM64).

### M7 L2 (website and documentation experience)

Authorised by the owner on 2026-12-14 (UTC), from the 782-minute baseline.

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49379770559](https://github.com/aamirabid-org/isolyn/actions/runs/49379770559) | Documentation site | `0af505b` | dispatch on `m7-l2-website` | failure (build: lychee could not resolve fragments on directory links; preview skipped) | 1 | 0 |
| [49379985992](https://github.com/aamirabid-org/isolyn/actions/runs/49379985992) | Documentation site | `b777a9c` | dispatch on `m7-l2-website` | failure (build: the release README check needs the v0.1.0 tag, absent from a shallow checkout) | 1 | 0 |
| [49380312621](https://github.com/aamirabid-org/isolyn/actions/runs/49380312621) | Documentation site | `5c548b2` | dispatch on `m7-l2-website` | failure (preview: Chrome checksum not yet recorded; recorded from this download) | 2 | 0 |
| [49380513136](https://github.com/aamirabid-org/isolyn/actions/runs/49380513136) | Documentation site | `d968a8c` | dispatch on `m7-l2-website` | success (first full preview; axe-core findings; rollback step passed although the rehearsal found differences, fixed) | 2 | 0 |
| [49381269335](https://github.com/aamirabid-org/isolyn/actions/runs/49381269335) | Documentation site | `9d6dd39` | dispatch on `m7-l2-website` | success (preview after the accessibility fixes; rollback rehearsal equal) | 2 | 0 |
| [49381849169](https://github.com/aamirabid-org/isolyn/actions/runs/49381849169) | Documentation site | `d399236` | dispatch on `m7-l2-website` | success (preview for the pre-merge report; [evidence](../benchmarks/m7-l2-preview-49381849169.log)) | 2 | 0 |
| [49389621676](https://github.com/aamirabid-org/isolyn/actions/runs/49389621676) | Linux verification | `14e9cfa` | pull request #19 | success (every job and the gate) | 25 | 8 |
| [49414419674](https://github.com/aamirabid-org/isolyn/actions/runs/49414419674) | Linux verification | `aece916` | pull request #19 | success (pre-merge conditions; every job and the gate) | 22 | 8 |
| [49421371315](https://github.com/aamirabid-org/isolyn/actions/runs/49421371315) | Documentation site | `aece916` | dispatch on `m7-l2-website` | success (preview; 16 axe-core findings, 8 of them a moderate `region` finding from the new skip link, fixed in `4276399`) | 2 | 0 |
| [49424469168](https://github.com/aamirabid-org/isolyn/actions/runs/49424469168) | Linux verification | `4276399` | pull request #19 | success (the merged revision; every job and the gate) | 24 | 9 |
| [49424468319](https://github.com/aamirabid-org/isolyn/actions/runs/49424468319) | Documentation site | `4276399` | dispatch on `m7-l2-website` | success (final preview; [evidence](../benchmarks/m7-l2-preview-49424468319.log)) | 2 | 0 |
| [49425477253](https://github.com/aamirabid-org/isolyn/actions/runs/49425477253) | Documentation site | `4276399` | dispatch on `m7-l2-website` | cancelled (a duplicate dispatch from a stalled earlier command) | 1 | 0 |
| [49426103838](https://github.com/aamirabid-org/isolyn/actions/runs/49426103838) | Documentation site | `4276399` | push | success (merge of PR #19; deploy, Pages deployment 8552781513; [evidence](../benchmarks/m7-l2-deployed-49426103838.log)) | 2 | 0 |
| [49426104101](https://github.com/aamirabid-org/isolyn/actions/runs/49426104101) | Linux verification | `4276399` | push | success (merge of PR #19) | 23 | 9 |
| [49515607426](https://github.com/aamirabid-org/isolyn/actions/runs/49515607426) | Linux verification | `f01651f` | pull request #20 | success (L2 closure record; every job and the gate) | 22 | 8 |
| [49517367803](https://github.com/aamirabid-org/isolyn/actions/runs/49517367803) | Documentation site | `f01651f` | push | success (merge of PR #20; deploy, Pages deployment 8564039423) | 2 | 0 |
| [49517367557](https://github.com/aamirabid-org/isolyn/actions/runs/49517367557) | Linux verification | `f01651f` | push | success (merge of PR #20) | 28 | 7 |

Every L2 run is billed 0 ms (public repository; checked with the runs' timing API). Each job is counted as its duration rounded up to a whole minute. At the L2 deployment the total was 145 minutes in L2 and 927 in M7; the three closure-record runs add 67.

**Total at the L2 final acceptance (owner, 2026-12-15 UTC):** 212 runner minutes in L2 (163 x64, 49 ARM64), so **994 in M7 (742 x64, 252 ARM64)**, billed $0.

**Scheduled run, counted outside L2:**

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49439094717](https://github.com/aamirabid-org/isolyn/actions/runs/49439094717) | Dependency policy | `4276399` | schedule (created 2026-12-15T01:32:13Z) | success (the first recorded scheduled run) | 1 | 0 |

With it, M7 runner use is 995 minutes, billed $0. The runs of the L2 acceptance note are added with the next ledger change.

**Runs of the L2 acceptance note (pull request #21), recorded after its merge:**

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49524954191](https://github.com/aamirabid-org/isolyn/actions/runs/49524954191) | Linux verification | `6a04c21` | pull request #21 | success (documentation-only scope; the gate) | 2 | 0 |
| [49525167252](https://github.com/aamirabid-org/isolyn/actions/runs/49525167252) | Documentation site | `6a04c21` | push | success (merge of PR #21; deploy, Pages deployment 8565114706) | 2 | 0 |
| [49525167477](https://github.com/aamirabid-org/isolyn/actions/runs/49525167477) | Linux verification | `6a04c21` | push | success (merge of PR #21; documentation-only scope) | 2 | 0 |

They add 6 minutes of L2 closure administration, which brings M7 runner use, with the scheduled run, to 1,001 minutes, billed $0. The 994-minute figure accepted at the checkpoint is unchanged.

### M7 pre-launch content

Authorized by the owner on 2026-12-15 (UTC), with the L2 final acceptance. Documentation, website and README only; no benchmark was rerun.

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49527236559](https://github.com/aamirabid-org/isolyn/actions/runs/49527236559) | Documentation site | `e2d70ab` | dispatch on `m7-prelaunch-content` | success (preview; 10 axe-core findings: the 8 accepted ones and 2 `empty-table-header`, fixed in `289a30f`) | 2 | 0 |
| [49527698783](https://github.com/aamirabid-org/isolyn/actions/runs/49527698783) | Documentation site | `289a30f` | dispatch on `m7-prelaunch-content` | success (preview with only the 8 accepted findings; [evidence](../benchmarks/m7-prelaunch-preview-49527698783.log)) | 2 | 0 |
| [49527701839](https://github.com/aamirabid-org/isolyn/actions/runs/49527701839) | Linux verification | `289a30f` | pull request #22 | success (full scope: the README is in the crate; every job and the gate) | 23 | 9 |

Every run is billed 0 ms (public repository; checked with the runs' timing API). By activity: previews 4 minutes, Required checks 32 minutes. **Pre-launch total so far:** 36 minutes (27 x64, 9 ARM64), so M7 runner use, with the scheduled run, is 1,037, billed $0. The run of the commit that adds this entry, and any merge runs, are added with the next ledger change.

**Remaining pre-launch runs, recorded at closure:**

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49529286270](https://github.com/aamirabid-org/isolyn/actions/runs/49529286270) | Documentation site | `8a35ace` | dispatch on `m7-prelaunch-content` | success (preview of the verification record) | 2 | 0 |
| [49529297637](https://github.com/aamirabid-org/isolyn/actions/runs/49529297637) | Linux verification | `8a35ace` | pull request #22 | success (full scope; every job and the gate) | 26 | 8 |
| [49532014382](https://github.com/aamirabid-org/isolyn/actions/runs/49532014382) | Documentation site | `88eed3c` | dispatch on `m7-prelaunch-content` | success (preview at the final PR head, after the owner's wording condition; artifact identical to the deployed one) | 2 | 0 |
| [49532024692](https://github.com/aamirabid-org/isolyn/actions/runs/49532024692) | Linux verification | `88eed3c` | pull request #22 | success (final PR head; full scope; every job and the gate) | 24 | 7 |
| [49533944142](https://github.com/aamirabid-org/isolyn/actions/runs/49533944142) | Documentation site | `88eed3c` | push | success (merge of PR #22; deploy, Pages deployment 8566280100; [evidence](../benchmarks/m7-prelaunch-deployed-49533944142.log)) | 2 | 0 |
| [49533944210](https://github.com/aamirabid-org/isolyn/actions/runs/49533944210) | Linux verification | `88eed3c` | push | success (merge of PR #22; every job) | 23 | 8 |

All are billed 0 ms. The runs deferred from `8a35ace` add 36 minutes, which brings M7 to the 1,073 the owner expected. The owner's final wording condition required a new head, and its runs add 33. The merge adds 33.

By activity, the pre-launch work used:
- previews: 8 minutes;
- Required checks on the pull request: 97;
- merge CI and deployment: 33.

**Pre-launch total:** 138 runner minutes (106 x64, 32 ARM64). **M7 runner use** is 1,139 minutes, billed $0. That figure includes the 1-minute scheduled dependency run, which stays outside L2 and the pre-launch work, and the 6 minutes of the L2 acceptance note. Runner minutes are execution time, each job rounded up to a whole minute; billed usage is 0 ms and $0. The runs of the closure pull request that adds this entry are added with the next ledger change.


### M7 L4 G-R0: matched runsc benchmark correction

Authorized by the owner on 2026-12-15 (UTC): correct the matched runsc
evidence and its wording, up to the pre-merge review. No benchmark was rerun;
the nine recovered datasets come from existing artifacts.

**Deferred from the pre-launch closure** (the runs of the pull request that
added the entry above):

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49537890778](https://github.com/aamirabid-org/isolyn/actions/runs/49537890778) | Linux verification | `93ec7f3` | pull request #23 | success (documentation-only scope; the gate) | 2 | 0 |
| [49538033202](https://github.com/aamirabid-org/isolyn/actions/runs/49538033202) | Documentation site | `93ec7f3` | push | success (merge of PR #23; deploy, Pages deployment 8566835649) | 2 | 0 |
| [49538033456](https://github.com/aamirabid-org/isolyn/actions/runs/49538033456) | Linux verification | `93ec7f3` | push | success (merge of PR #23; documentation-only scope) | 2 | 0 |

All three are billed 0 ms. They bring **M7 runner use** to 1,145 minutes,
billed $0. The preview and Required checks runs of the G-R0 pull request
cannot be listed in the commit that starts them. They are reported to the
owner with the pre-merge report and belong in the next ledger update.

**G-R0 runs, recorded at closure:**

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49572598613](https://github.com/aamirabid-org/isolyn/actions/runs/49572598613) | Documentation site | `14b66ff` | dispatch on `g-r0-matched-runsc-evidence` | success (preview; only the 8 accepted axe-core findings) | 2 | 0 |
| [49572628884](https://github.com/aamirabid-org/isolyn/actions/runs/49572628884) | Linux verification | `14b66ff` | pull request #24 | success (full scope: the README is in the crate; every job and the gate) | 25 | 6 |
| [49576040915](https://github.com/aamirabid-org/isolyn/actions/runs/49576040915) | Documentation site | `14b66ff` | push | success (merge of PR #24; deploy, Pages deployment 8571975900; [evidence](../benchmarks/m7-gr0-deployed-49576040915.log)) | 2 | 0 |
| [49576041384](https://github.com/aamirabid-org/isolyn/actions/runs/49576041384) | Linux verification | `14b66ff` | push | success (merge of PR #24; every job) | 25 | 9 |

All four runs are billed 0 ms. The pull request runs add the 33 minutes
deferred at the pre-merge report, and the merge adds 36.

**G-R0 total:** 69 runner minutes (54 x64, 15 ARM64). **M7 runner use** is
1,214 minutes, billed $0. The runs of the closure pull request that adds this
entry belong in the next ledger update.

## M7 L4 website discoverability and security maintenance (2026-12-21)

Runs of the website pull request #31 and the security maintenance pull
request #32, each reported to the owner at its review gate:

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [50796373635](https://github.com/aamirabid-org/isolyn/actions/runs/50796373635) | Documentation site | `4f2ba06` | dispatch on `m7-l4-discoverability` | success (preview; only the 8 accepted axe-core findings; no overflow) | 2 | 0 |
| [50796433684](https://github.com/aamirabid-org/isolyn/actions/runs/50796433684) | Linux verification | `4f2ba06` | pull request #31 | failure: `cargo-deny` and `cargo-audit` on RUSTSEC-2026-0691, 0692 and 0693 against `wasmtime` 48.0.11; every other job passed | 22 | 9 |
| [50799774477](https://github.com/aamirabid-org/isolyn/actions/runs/50799774477) | Linux verification | `7ec8ca2` | pull request #32 | success (full scope; every job and the gate) | 24 | 9 |
| [50801405471](https://github.com/aamirabid-org/isolyn/actions/runs/50801405471) | Documentation site | `7ec8ca2` | dispatch on `m7-security-wasmtime-48.0.12` | success (preview; only the 8 accepted axe-core findings) | 2 | 0 |

All four are billed 0 ms: 68 runner minutes (50 x64, 18 ARM64).

**M7 runner use** is 1,288 minutes, billed $0. That is:
- the 1,214 recorded above;
- the 6 minutes deferred from closure pull request #25, still to be
  entered by the L4 closure pull request;
- these 68.

**Correction and post-merge runs (2026-12-21).** The commit that added the
entry above (`73255cd`) was expected to run the documentation-only scope.
It ran the full scope instead: `scripts/ci-scope.sh` classifies the whole
pull request diff against `main`, and pull request #32 also changed code.
That run and the runs after the fast-forward merge of pull request #32:

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [50801837970](https://github.com/aamirabid-org/isolyn/actions/runs/50801837970) | Linux verification | `73255cd` | pull request #32 | success (full scope, not documentation-only as expected; every job and the gate) | 24 | 8 |
| [50803811063](https://github.com/aamirabid-org/isolyn/actions/runs/50803811063) | Linux verification | `73255cd` | push | success (merge of pull request #32; every job) | 27 | 6 |
| [50803811015](https://github.com/aamirabid-org/isolyn/actions/runs/50803811015) | Documentation site | `73255cd` | push | success (merge of pull request #32; deploy; live site verified, 595 of 595 files) | 2 | 0 |
| [50803859477](https://github.com/aamirabid-org/isolyn/actions/runs/50803859477) | Native gVisor verification | `73255cd` | dispatch | success: 29 native tests passed, 0 failed, the same count as the v0.1.0 run 48844182966 | 5 | 0 |
| [50805916615](https://github.com/aamirabid-org/isolyn/actions/runs/50805916615) | Release artefacts | `73255cd` | dispatch | success (0.1.1 release candidate with build provenance; not published) | 7 | 3 |

All five are billed 0 ms: 82 runner minutes (65 x64, 17 ARM64).

**M7 runner use** is 1,370 minutes, billed $0:
- 1,288 before this correction;
- these 82.

The runs of the pull request that adds this correction, and its merge, go
in the next ledger update.


**Publication of 0.1.1 and the published-release verification
(2026-12-21).** These are the runs of pull request #33, then the runs
after the owner published 0.1.1, on branch `m7-0.1.1-post-release`.
Tagging, the GitHub release and the crates.io upload used no runner time.

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [50810904017](https://github.com/aamirabid-org/isolyn/actions/runs/50810904017) | Linux verification | `7bec68b` | pull request #33 | success (documentation-only scope) | 2 | 0 |
| [50811122240](https://github.com/aamirabid-org/isolyn/actions/runs/50811122240) | Linux verification | `7bec68b` | push | success (merge of pull request #33; documentation-only scope) | 2 | 0 |
| [50811122324](https://github.com/aamirabid-org/isolyn/actions/runs/50811122324) | Documentation site | `7bec68b` | push | success (merge of pull request #33; deploy) | 2 | 0 |
| [50822410209](https://github.com/aamirabid-org/isolyn/actions/runs/50822410209) | Published release verification | `24af72d` | dispatch | failure: the 5 crates.io jobs passed; the 6 archive jobs refused the provenance ref `refs/heads/main` (record §12) | 22 | 6 |
| [50822526297](https://github.com/aamirabid-org/isolyn/actions/runs/50822526297) | Documentation site | `24af72d` | dispatch | success (preview of the 0.1.1 documentation; not deployed) | 2 | 0 |
| [50825117354](https://github.com/aamirabid-org/isolyn/actions/runs/50825117354) | Release artefacts | `080370e` | dispatch | failure, as intended: the tag-before-build guard refused a branch ref; nothing built | 1 | 0 |
| [50825109487](https://github.com/aamirabid-org/isolyn/actions/runs/50825109487) | Published release verification | `080370e` | dispatch | success: 11 of 11, commit-based provenance for both archives | 18 | 6 |

All seven are billed 0 ms: 61 runner minutes (49 x64, 12 ARM64).

**M7 runner use** is 1,431 minutes, billed $0:
- 1,370 before this entry;
- these 61.

The runs of the pull request that adds this entry, and its merge, go in the
next ledger update.

### M7 L4 closure (2026-12-21 onwards)

**Deferred from the G-R0 closure:** the runs of pull request #25.

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [49584444871](https://github.com/aamirabid-org/isolyn/actions/runs/49584444871) | Linux verification | `d5ab965` | pull request #25 | success (documentation-only scope) | 2 | 0 |
| [49584700163](https://github.com/aamirabid-org/isolyn/actions/runs/49584700163) | Linux verification | `d5ab965` | push | success (merge of pull request #25) | 2 | 0 |
| [49584700138](https://github.com/aamirabid-org/isolyn/actions/runs/49584700138) | Documentation site | `d5ab965` | push | success (merge of pull request #25; deploy) | 2 | 0 |

**Pull request #34, the scheduled dependency run, and website pull
request #31 with its merge:**

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [50826522886](https://github.com/aamirabid-org/isolyn/actions/runs/50826522886) | Linux verification | `0eef2c3` | pull request #34 | success (full scope) | 28 | 6 |
| [50829234279](https://github.com/aamirabid-org/isolyn/actions/runs/50829234279) | Linux verification | `0eef2c3` | push | success (merge of pull request #34) | 24 | 8 |
| [50829234070](https://github.com/aamirabid-org/isolyn/actions/runs/50829234070) | Documentation site | `0eef2c3` | push | success (merge of pull request #34; deploy; live site verified, 595 of 595 files) | 2 | 0 |
| [50829944615](https://github.com/aamirabid-org/isolyn/actions/runs/50829944615) | Dependency policy | `0eef2c3` | schedule | success | 1 | 0 |
| [50829883426](https://github.com/aamirabid-org/isolyn/actions/runs/50829883426) | Linux verification | `2323a2b` | pull request #31 (rebased) | failure: two links to a record not yet on `main`; fixed in `31c8420` | 2 | 0 |
| [50829874649](https://github.com/aamirabid-org/isolyn/actions/runs/50829874649) | Documentation site | `2323a2b` | dispatch | failure: the same two links | 1 | 0 |
| [50833174589](https://github.com/aamirabid-org/isolyn/actions/runs/50833174589) | Documentation site | `31c8420` | dispatch | success (preview: lychee 0 errors, 0 of 44 widths overflow, 8 accepted axe-core findings) | 2 | 0 |
| [50833186492](https://github.com/aamirabid-org/isolyn/actions/runs/50833186492) | Linux verification | `31c8420` | pull request #31 | success (full scope) | 25 | 8 |
| [50835219277](https://github.com/aamirabid-org/isolyn/actions/runs/50835219277) | Linux verification | `31c8420` | push | success (merge of pull request #31) | 23 | 8 |
| [50835219856](https://github.com/aamirabid-org/isolyn/actions/runs/50835219856) | Documentation site | `31c8420` | push | success (merge of pull request #31; deploy; live site verified, 598 of 598 files) | 3 | 0 |

All 13 runs are billed 0 ms: 147 runner minutes (117 x64, 30 ARM64).

**Search appearance, pull request #35 (2026-12-22):**

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [51028407190](https://github.com/aamirabid-org/isolyn/actions/runs/51028407190) | Documentation site | `f0e6387` | dispatch | success (preview: lychee 0 errors, check-site with the image-preview rule, 0 of 44 widths overflow, 8 accepted axe-core findings) | 2 | 0 |
| [51028412153](https://github.com/aamirabid-org/isolyn/actions/runs/51028412153) | Linux verification | `f0e6387` | pull request #35 | success (full scope) | 26 | 9 |
| [51031771584](https://github.com/aamirabid-org/isolyn/actions/runs/51031771584) | Linux verification | `f0e6387` | push | success (merge of pull request #35) | 25 | 8 |
| [51031771436](https://github.com/aamirabid-org/isolyn/actions/runs/51031771436) | Documentation site | `f0e6387` | push | success (merge of pull request #35; deploy; live site verified, 598 of 598 files) | 2 | 0 |

These 4 add 72 minutes (55 x64, 17 ARM64), billed 0 ms.

**M7 runner use** is 1,650 minutes, billed $0:
- 1,431 before this entry;
- 147 for pull requests #25, #34 and #31 and the scheduled run;
- 72 for pull request #35.

**Closure pull request #36** (`664d7a1`, merged by fast-forward on 2026-12-22):

| Run | Workflow | Commit | Event | Result | x64 min | ARM64 min |
|---|---|---|---|---|---:|---:|
| [51048195396](https://github.com/aamirabid-org/isolyn/actions/runs/51048195396) | Linux verification | `664d7a1` | pull request #36 | success (full scope; Required checks) | 28 | 9 |
| [51050576639](https://github.com/aamirabid-org/isolyn/actions/runs/51050576639) | Linux verification | `664d7a1` | push | success (merge of PR #36) | 26 | 8 |
| [51050577135](https://github.com/aamirabid-org/isolyn/actions/runs/51050577135) | Documentation site | `664d7a1` | push | success (deploy; live site 602 of 602 files, 0 failures) | 2 | 0 |

These 3 add 73 minutes (56 x64, 17 ARM64), billed $0. **M7 runner use** is
1,723 minutes, billed $0, at the L4 closure. The runs of this ledger update
go in the first L5 ledger update.
