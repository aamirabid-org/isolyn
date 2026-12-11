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
| C2 | One required check, **Required checks**, produced by a gate job in `ci.yml` that always runs (`if: always()`) and is accepted only from GitHub Actions (integration 15368) | In this change |
| C3 | The gate (`scripts/ci-gate.py`) passes only if:<br>• the scope job succeeded with a known scope;<br>• for `full`, every engineering job (`verify`, `package`, `benchmark`, `dependencies`) succeeded;<br>• for `docs`, every engineering job was skipped.<br>A failed, cancelled, missing or unexpected job fails it. | In this change; `scripts/test_ci_gate.py` covers every engineering job with each failing, cancelled, skipped or missing result, in both scopes |
| C4 | Fail-closed classification (`scripts/ci-scope.sh`):<br>• an allowlist of documentation paths; anything unknown, an empty list or a missing base means `full`;<br>• fixes a gap: `docs/benchmarks/*.json` (the regression baseline read by CI) was classified as documentation and now triggers the full suite;<br>• `README.md`, packaged into the crate, is now `full`. | In this change; 34 cases in `scripts/test-ci-scope.sh` |
| C5 | The dependency policy (`cargo-deny`, `cargo-audit`) runs inside `ci.yml` for every engineering change, as a reusable call to `deps.yml`, and is part of the gate. Before, it ran only for manifest changes and was not a required check. `deps.yml` keeps its weekly schedule. | In this change |
| C6 | Documentation-only changes still get documentation validation in the scope job:<br>• evidence index check;<br>• site build with mdBook;<br>• offline link and anchor check;<br>• refusal of agent instruction files and of the regression-gate demonstration commit;<br>• the classification and gate tests. | In this change |
| C7 | The ruleset definition is checked in (`.github/rulesets/main.json`) and applied with `scripts/apply-ruleset.sh` (dry run by default). `scripts/apply-public-settings.sh` uses the same file. | In this change |
| C8 | Switch the ruleset's required checks to **Required checks** only, after C2–C6 pass the validation pull requests in §3 | After §3 |
| C9 | Confirm that a noncompliant update to `main` is rejected | After C8 |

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

Pending: recorded after the validation pull requests and the ruleset switch.
