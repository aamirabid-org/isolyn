# M7 priority 0: CI and repository governance

The first M7 record. The owner authorised M7 (gate L0) on 2026-12-12 and made this work the first engineering activity. It covers:
- the administrator bypass during M6 closure, recorded as a governance exception;
- the corrected CI orchestration;
- the final ruleset for `main`.

## 1. Incident: administrator bypass of the `main` ruleset

| | |
|---|---|
| When | 2026-12-12 01:03:39 +05:00 (2026-12-11 20:03:39 UTC) |
| What | `main` was fast-forwarded to `19db375` (the M6 acceptance commit) by a direct push. The ruleset reported "4 of 7 required status checks are expected". Because administrators could bypass the ruleset at any time, the push was accepted as a bypass instead of being rejected. |
| Rule evaluation | Rule suite for `19db375`: `required_status_checks` **fail**, overall result **bypass**. The other rules passed: deletion, non-fast-forward, linear history, secret scanning. The earlier fast-forward of `c509096` was evaluated **pass**. |
| Instruction breached | "Do not accidentally bypass required status checks." The owner recorded the bypass as a governance exception at M6 closure. The commit is kept, not reverted, amended or rewritten. |

### Root cause

1. **Required checks that a docs-only change cannot report.**
   - The ruleset required seven check names, four of them from the `verify` matrix: `standard` and `adversarial` on AMD64 and ARM64.
   - For a documentation-only change, `ci.yml` skips that matrix. A skipped matrix job reports one check under its unexpanded name, `${{ matrix.suite }} (${{ matrix.platform }})`, so the four required names never appear.
   - The pull request for `19db375` (#2) was therefore blocked.
2. **A manual run does not satisfy the ruleset.**
   - To produce the names, a full `workflow_dispatch` run of `ci.yml` ran on the same commit ([48863332998](https://github.com/aamirabid-org/isolyn/actions/runs/48863332998)), and all seven jobs passed.
   - The pull request still showed the four checks as missing, and so did the ruleset's evaluation of the later push. In this repository's evaluation, the dispatched run's checks did not count.
3. **Bypass without warning.**
   - The ruleset granted the repository admin role `bypass_mode: always`.
   - An admin push that fails a rule is accepted with a notice after the fact; it is not refused.
   - The push was made on the assumption that the dispatched checks would count. That assumption was not tested first.

### Impact

- **No unverified code reached `main`.** `19db375` changes documentation and evidence only, and the full suite passed on that exact commit.
- History stays linear. Nothing was force-pushed, rewritten or reverted. The v0.1.0 release revision, tag and published files are untouched.
- **The control failed.** The ruleset did not stop a push that failed its required checks.

### Evidence

- Rule suite for `19db375`: `gh api "repos/aamirabid-org/isolyn/rulesets/rule-suites?ref=main"` (result `bypass`).
- [PR #2](https://github.com/aamirabid-org/isolyn/pull/2): pull request run [48863233156](https://github.com/aamirabid-org/isolyn/actions/runs/48863233156), with the matrix skipped; dispatched full run [48863332998](https://github.com/aamirabid-org/isolyn/actions/runs/48863332998), with every job passing.
- [PR #1](https://github.com/aamirabid-org/isolyn/pull/1) and `c509096`: a full-scope change whose pull-request checks satisfied the ruleset; evaluated `pass`.

## 2. Corrective actions

| # | Action | State |
|---|---|---|
| C1 | Remove the administrator bypass (`bypass_actors: []`), so a push that fails a rule is rejected for everyone. Applied first, before any further change to `main`, with the seven required checks unchanged until C2–C4 are verified. | Applied 2026-12-12; read back `current_user_can_bypass: never` |
| C2 | One required check, **Required checks**, produced by a gate job in `ci.yml` that always runs (`if: always()`) and is accepted only from GitHub Actions (integration 15368) | Landed in `f3d93d0` |
| C3 | The gate (`scripts/ci-gate.py`) passes only if:<br>• the scope job succeeded with a known scope;<br>• for `full`, every engineering job (`verify`, `package`, `benchmark`, `dependencies`) succeeded;<br>• for `docs`, every engineering job was skipped.<br>A failed, cancelled, missing or unexpected job fails it. | Landed in `f3d93d0`; `scripts/test_ci_gate.py` covers every engineering job with each failing, cancelled, skipped or missing result, in both scopes |
| C4 | Fail-closed classification (`scripts/ci-scope.sh`):<br>• an allowlist of documentation paths; anything unknown, an empty list or a missing base means `full`;<br>• fixes a gap: `docs/benchmarks/*.json` (the regression baseline read by CI) was classified as documentation and now triggers the full suite;<br>• `README.md`, packaged into the crate, is now `full`. | Landed in `f3d93d0`; 34 cases in `scripts/test-ci-scope.sh` |
| C5 | The dependency policy (`cargo-deny`, `cargo-audit`) runs inside `ci.yml` for every engineering change, as a reusable call to `deps.yml`, and is part of the gate. Before, it ran only for manifest changes and was not a required check. `deps.yml` keeps its weekly schedule. | Landed in `f3d93d0` |
| C6 | Documentation-only changes still get documentation validation in the scope job:<br>• evidence index check;<br>• site build with mdBook;<br>• offline link and anchor check;<br>• refusal of agent instruction files and of the regression-gate demonstration commit;<br>• the classification and gate tests. | Landed in `f3d93d0` |
| C7 | The ruleset definition is checked in (`.github/rulesets/main.json`) and applied with `scripts/apply-ruleset.sh` (dry run by default). `scripts/apply-public-settings.sh` uses the same file. | Landed in `f3d93d0` |
| C8 | Switch the ruleset's required checks to **Required checks** only, after C2–C6 pass the validation pull requests in §3 | Applied with `scripts/apply-ruleset.sh --apply` after §4; read back in §5 |
| C9 | Confirm that a noncompliant update to `main` is rejected | Verified (§4) |

Unchanged throughout:
- deletion protection;
- non-fast-forward (force-push) protection;
- linear history;
- secret scanning push protection.

## 3. Verification

Each case runs as a pull request against `main`. Cases that are not meant to land are closed without merging.

| Case | Expected |
|---|---|
| Documentation-only change | Scope `docs`; docs validation runs; engineering jobs skipped; **Required checks** passes |
| Code change | Scope `full`; every engineering job runs; **Required checks** passes only when all pass |
| Mixed documentation and code change | Scope `full`, as for code |
| Intentionally failing engineering job | **Required checks** fails, even though other jobs pass |
| Intentionally failing documentation check (a broken link) | Scope job fails; **Required checks** fails |
| Regression-baseline-only change | Scope `full` |
| Direct push of a commit without passing checks to `main`, after C8 | Rejected; no bypass |

Results are recorded in §4 when the runs complete.

## 4. Results

The corrective change landed through [PR #3](https://github.com/aamirabid-org/isolyn/pull/3). Every job passed in its pull request run, [48865854333](https://github.com/aamirabid-org/isolyn/actions/runs/48865854333), including the dependency policy, which now runs inside CI, and the new gate: "scope: success (full)", every engineering job "success", "Required checks: passed". `main` was fast-forwarded to `f3d93d0`, with the administrator bypass already removed; the ruleset evaluated the push as **pass**.

The validation pull requests ran against `f3d93d0`, before the ruleset switch, and were closed without merging:

| Case | PR | Run | Scope | Engineering jobs | Required checks | Merge state after C8 |
|---|---|---|---|---|---|---|
| Documentation only (`docs/ROADMAP.md`) | [#4](https://github.com/aamirabid-org/isolyn/pull/4) | [48867435268](https://github.com/aamirabid-org/isolyn/actions/runs/48867435268) | `docs` | All skipped; docs validation ran | **passed** | CLEAN |
| Code only (comment in `src/lib.rs`) | [#5](https://github.com/aamirabid-org/isolyn/pull/5) | [48867445614](https://github.com/aamirabid-org/isolyn/actions/runs/48867445614) | `full` | All ran; `package` failed on the intermittent test in §6 | **failed** | BLOCKED |
| Mixed (`docs/ROADMAP.md` and `src/lib.rs`) | [#6](https://github.com/aamirabid-org/isolyn/pull/6) | [48867459457](https://github.com/aamirabid-org/isolyn/actions/runs/48867459457) | `full` | All ran and passed | **passed** | CLEAN |
| Intentionally failing engineering check (misformatted function in `src/lib.rs`) | [#7](https://github.com/aamirabid-org/isolyn/pull/7) | [48867472469](https://github.com/aamirabid-org/isolyn/actions/runs/48867472469) | `full` | `standard` failed on both architectures at the format check ("Diff in /verify/src/lib.rs:123"); all other jobs passed | **failed** ("verify: failure (expected success)") | BLOCKED |
| Intentionally broken documentation link | [#8](https://github.com/aamirabid-org/isolyn/pull/8) | [48867487482](https://github.com/aamirabid-org/isolyn/actions/runs/48867487482) | none | The link check reported 2 errors for `NO_SUCH_PAGE.html`; the scope job failed and the engineering jobs were skipped | **failed** ("the change scope did not complete with a known scope") | BLOCKED |
| Regression baseline only (`docs/benchmarks/m5-regression-baseline.json` reformatted) | [#9](https://github.com/aamirabid-org/isolyn/pull/9) | [48867499390](https://github.com/aamirabid-org/isolyn/actions/runs/48867499390) | `full` (previously `docs`) | All ran; `standard (linux/amd64)` failed on the intermittent test in §6 | **failed** | BLOCKED |

- **Failures were never masked.** In #5, #7 and #9 every other job passed, and the gate still failed because one required job failed. In #8 the engineering jobs were skipped because the scope job failed, and the gate failed rather than accepting the skips.
- **Required checks shows real failures.** #5 and #9 failed on a genuine intermittent test failure (§6), which the gate reported. It was not retried away or hidden.
- **Direct push after C8.** Commit `4f72738`, a documentation change never pushed to any branch, so no checks existed for it, was pushed directly to `main`. It was **rejected**: "GH013: Repository rule violations found … Required status check "Required checks" is expected." The rule suite records it as `fail`, not `bypass`, and `main` stayed at `f3d93d0`.
- **Force push and deletion** were not attempted. Attempting a force push would itself go against the no-force-push instruction. Both rules are active in the read-back (§5), with no bypass actors.

This record was itself landed as a documentation-only pull request under the final ruleset; its run is listed in the [ledger](../../project/actions-ledger.md#m7-runs).

## 5. Final ruleset (read back 2026-12-12)

Ruleset `main`, id 29304989, enforcement **active**, target: the default branch. Its definition is `.github/rulesets/main.json`, applied with `scripts/apply-ruleset.sh --apply`.

| Setting | Value |
|---|---|
| Bypass actors | None. `current_user_can_bypass: never` |
| Deletion | Blocked |
| Non-fast-forward (force push) | Blocked |
| Linear history | Required |
| Required status checks | `Required checks`, from GitHub Actions only (`integration_id` 15368). Not strict: a branch need not be up to date with `main`. Enforced on branch creation. |

**Landing a change:**
1. Open a pull request.
2. Wait for **Required checks** on the pull request's head commit.
3. Fast-forward `main` to that same commit, which keeps its author, committer and hash.

A push of any other commit is rejected.

## 6. Resolved finding: intermittent HTTP saturation test

`http_slow_clients_during_saturation_are_bounded_and_release_everything` (`tests/interfaces/http.rs`) failed intermittently on public runners. The owner authorised a test-only fix as the final Priority 0 activity. It landed through [PR #12](https://github.com/aamirabid-org/isolyn/pull/12) as `22f382b`. No production code, limit, assertion or security guarantee changed.

### 6.1 Occurrences in CI

| Run | Job | Failure |
|---|---|---|
| [48867445614](https://github.com/aamirabid-org/isolyn/actions/runs/48867445614) | Minimum Rust and packaged crate (linux/amd64) | Expected `queue_full`, got `too_many_connections` (both 503) |
| [48867499390](https://github.com/aamirabid-org/isolyn/actions/runs/48867499390) | standard (linux/amd64) | `incomplete response ""`: the connection meant to be refused was admitted and closed without a response |
| [48873083177](https://github.com/aamirabid-org/isolyn/actions/runs/48873083177) | standard (linux/arm64) | `incomplete response ""`, as above (validation pull request #11, before the fix) |

The same test also failed once on the first attempt of `eecdb74` in M5.

### 6.2 Baseline before the fix

Validation pull request [#11](https://github.com/aamirabid-org/isolyn/pull/11) was closed without merging. It ran the unmodified test on public runners, directly on the runner, with no retries. Run [48873084372](https://github.com/aamirabid-org/isolyn/actions/runs/48873084372) used 4 CPUs on each architecture: Linux 7.0 AMD64 and ARM64, rustc 1.100.1. The extract is [`m7-http-baseline-48873084372.log`](../../benchmarks/m7-http-baseline-48873084372.log).

| Step | linux/amd64 | linux/arm64 |
|---|---|---|
| Test alone, 100 consecutive runs | **3 failed** (runs 1, 44 and 89, all `queue_full` → `too_many_connections`) | 0 failed |
| Whole interface suite, 30 consecutive runs | 0 failed | 0 failed |
| Test alone with 2 busy loops per CPU, 50 runs | 0 failed | 0 failed |
| Isolated probe, 4 × 5,000 rounds | 0 refusals | 0 refusals |

The isolated probe held one connection under a cap of two. Each round exchanged one `Connection: close` request on a fresh connection, closed it, and opened another at once. The probe ran idle and under CPU contention, and either waited for the server's close or did not. A further 21,000 local rounds on the macOS host also showed no refusal.

### 6.3 Root cause

**Confirmed:**
- The failure reproduces on public runners: 3 in 100 isolated runs on AMD64, and one CI failure on ARM64.
- Admission and the connection cap behave as specified. Every failure shows one connection more counted against the cap than the test expected. No failure shows a wrong admission decision.
- A diagnostic copy of the original test ran 200 times per architecture in run [48875744110](https://github.com/aamirabid-org/isolyn/actions/runs/48875744110); see [`m7-http-validation-48875744110.log`](../../benchmarks/m7-http-validation-48875744110.log). It caught the original failure once, on AMD64.
  - The refused submission met `too_many_connections` 0.2 ms after the slow clients were opened.
  - One attempt 2.7 ms later received `queue_full`.
  - At that moment both executions were still running, and the three slow clients were about 1 s from their deadline.
  - The slot that freed therefore belonged to a connection the client had already finished with. Before that point, the only such connections are the `/v1/health` polls, made on short-lived `Connection: close` connections.
- This matches the server's design. A connection's slot is released when the server has finished with the connection (`src/cli/http.rs`, `accept_loop`). A client that has read a complete response can connect again before that moment. The existing test `http_caps_open_connections` already treats slot release as eventual: it polls until a released slot is reused.

**Not established:**
- Which health connection held the slot. The server does not report open connections, and the fix does not add that.
- Why the isolated probe never reproduced the delay. The likely difference is the load of a running execution in the server process, but this was not measured.
- The ARM64 diagnostic caught no occurrence in 200 runs. The ARM64 explanation rests on the identical failure in run 48873083177, not on a direct observation.

**Conclusion:** the failure comes from the test's synchronisation, not from a connection lifecycle defect. The test assumed a slot is free as soon as the client has read the response. No engine defect was found, so the stop condition for an engine defect did not apply.

### 6.4 Fix

The test now opens one keep-alive control connection before the saturated phase. It carries every health poll and the submission that must be refused with `queue_full`, and it takes the place of the former idle connection.
- The cap of 6 is therefore exactly: two executions, the control connection and three slow clients. No connection the client has closed exists while the cap is full, so the outcome no longer depends on when the server releases a slot.
- The connection over the cap is still refused with 503 `too_many_connections`. The server's arrival-order accept still counts the slow clients first.
- Every original assertion is kept: queue-full timing, setup bound, refusal, slow-client deadlines and 408, health during saturation, `timed_out` and `admission_timed_out` outcomes, final 0/0 with status ok, clean stop.
- The limits are unchanged. There are no added sleeps, retries or suppressed failures. The existing 5 ms poll interval of the health wait is kept.
- One assertion is added: the control connection must not be closed by any of its responses. The test also reads it until the server closes it at its header deadline before the post-saturation health check.

### 6.5 Coverage

- **Slot reclamation** is still exercised:
  - after the slow clients and the control connection have been closed by the server, health must be served on a new connection during saturation;
  - the final health check and the clean stop use new connections;
  - `http_caps_open_connections` separately requires released slots to be reused.
- **Genuine saturation** is still exercised: the seventh connection must be refused while two executions, three slow clients and an open idle connection hold the cap.
- **Fault injection.** Each fault was applied alone to the working tree, the fixed test was run once, and the tree was restored. No fault was committed. The run was local on the macOS host, with test code identical to `22f382b`; see [`m7-http-fault-injection-macos-arm64-22f382b.log`](../../benchmarks/m7-http-fault-injection-macos-arm64-22f382b.log). The fixed test failed on every fault and passed without one:

| Fault | Detected at |
|---|---|
| Cap raised to 7 (saturation never reached) | The over-cap connection was admitted, then closed empty |
| Cap not enforced in `accept_loop` | As above |
| Connection slot never released | Health after the slow clients closed: 503 instead of 200 |
| Slow-client header deadline not enforced | Slow client closed after 5.0 s instead of within 2.5 s |
| Expired request left in the queue | Final health: queued 1 instead of 0 |
| In-flight count not released | Final health: in_flight 1 instead of 0 |

### 6.6 Verification of the fix

| Check | Run | Result |
|---|---|---|
| Fixed test alone, 100 consecutive runs per architecture | [48875744110](https://github.com/aamirabid-org/isolyn/actions/runs/48875744110) | AMD64 100/100, ARM64 100/100 |
| Whole interface suite, 30 runs per architecture | 48875744110 | 30/30 on each |
| Fixed test with 2 busy loops per CPU, 50 runs per architecture | 48875744110 | 50/50 on each |
| Complete required CI on PR #12 (`22f382b`) | [48875870822](https://github.com/aamirabid-org/isolyn/actions/runs/48875870822) | Every job passed; Required checks passed |
| Push to `main` at `22f382b` | [48879579702](https://github.com/aamirabid-org/isolyn/actions/runs/48879579702) | success; rule suite `pass` |
| Local: fixed test alone, 20 runs; full test suite | macOS host | 20/20; all passed |

PR #12 contains only the test change. The ignored probe, the diagnostic copy and the temporary workflow stayed on the PR #11 branch, which was deleted after its pull request was closed.

### 6.7 Remaining uncertainty

- The fix removes the dependence on slot-release timing. It does not prove that no other rare timing issue exists. The fixed test passed 180 runs per architecture in 48875744110 (100 alone, 30 within the suite, 50 under contention), against the 3-in-100 AMD64 baseline. That is strong evidence, not proof.
- The setup and refusal bounds (800 ms and 900 ms after the slow clients connect) are unchanged and still assume a responsive runner.
- **Resources:** the seven runs of this activity used 188 runner minutes (121 x64, 67 ARM64), each billed 0 ms; see the [ledger](../../project/actions-ledger.md#m7-runs).

## 7. Priority 0 closure

All ten Priority 0 items are complete:
- the incident is recorded (§1);
- the gate makes every required check report, and documentation-only changes get documentation validation (§2);
- engineering changes get every check, and classification fails closed (§2, §4);
- failures are not masked, and validation went through pull requests (§4);
- there is no bypass, and noncompliant updates are rejected (§4, §5);
- linear history, required checks, and force-push and deletion protection are kept (§5);
- the final ruleset is recorded (§5);
- the intermittent test is resolved (§6).

Priority 0 is closed with this record.
