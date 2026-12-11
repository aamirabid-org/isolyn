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

This record was itself landed as a documentation-only pull request under the final ruleset; its run is listed in the [ledger](ACTIONS_LEDGER.md#m7-runs).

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

## 6. Open finding: intermittent HTTP saturation test

`http_slow_clients_during_saturation_are_bounded_and_release_everything` (`tests/interfaces/http.rs`) failed in 2 of the 11 full-scope Linux runs on public runners since the repository became public:

| Run | Job | Failure |
|---|---|---|
| [48867445614](https://github.com/aamirabid-org/isolyn/actions/runs/48867445614) | Minimum Rust and packaged crate | Expected `queue_full`, got `too_many_connections` (both 503) |
| [48867499390](https://github.com/aamirabid-org/isolyn/actions/runs/48867499390) | standard (linux/amd64) | `incomplete response ""`: the connection closed without a response |

- Neither change touched code the test runs. The same test failed once on the first attempt of `eecdb74` in M5.
- **Likely cause:**
  - The server accepts 6 connections. The test fills them with two executions, three slow clients and one request.
  - Just before that, it polls `/v1/health` on short-lived connections.
  - If the server has not yet released the slot of the last closed health connection, the next request is the seventh and is correctly refused with `too_many_connections`.
  - The faster 4 vCPU public runners make this window easier to hit.
  - This points to a timing assumption in the test, not to wrong admission behaviour, but it has not been proven.
- **Effect:** about one full-scope run in five or six can fail **Required checks** for a reason unrelated to the change. The gate reports this correctly; a re-run of the failed job is the only remedy until the test is fixed.
- **Proposed resolution (needs owner approval):** a test-only change that waits until the server reports every earlier connection closed before saturating it. If the test cannot observe that, it would use one persistent connection for its health polling and count it. No engine change, and no weaker assertion. The fix is verified by repeated runs on both architectures.
