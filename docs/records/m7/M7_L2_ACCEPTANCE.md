# M7 L2 acceptance: official website and documentation experience

The owner gave L3 final acceptance and authorised L2 on 2026-12-14 (UTC), under the approved [M7 plan](M7_PLAN.md) revision 2, §5 (W2). The authorisation covers implementation and pre-deployment verification only. Production deployment, L4, L5 and M8 are not authorised. L2 closes only after owner acceptance, deployment and live verification.

**State: implementation and pre-deployment verification in progress.**

## 1. Checkpoint at the start of L2

Checked 2026-12-14 (UTC), before any change.

| Check | Result |
|---|---|
| `main`, local and remote | `4b3c47a`, the accepted L3 checkpoint; working tree clean |
| Branches, pull requests, runs | `main` only; no open pull requests; no run in progress |
| Ruleset | 29304989 "main", active, no bypass actors, `current_user_can_bypass: never`. Rules: deletion, non-fast-forward, linear history, and the "Required checks" status check. Matches [`.github/rulesets/main.json`](../../../.github/rulesets/main.json). |
| Repository settings | Public; merge commits off; Discussions on; homepage `https://isolyn.dev/`; secret scanning, push protection and Dependabot security updates on. Pages: custom domain `isolyn.dev`, HTTPS enforced, built by workflow. Actions: default workflow permissions read, cannot approve pull requests. No change since L3. |
| Alerts and advisories | 0 open Dependabot alerts; 0 repository security advisories |
| Frozen release | Tag `v0.1.0` → tag object `a53fdd4` → `e58625d`. crates.io `isolyn` 0.1.0, checksum `09e6b0d3…eb1f`, not yanked. GitHub pre-release, not draft, six assets with their M6 digests, uploaded 2026-12-11 18:29 UTC. `src/`, `Cargo.toml` and `Cargo.lock` identical to `e58625d`. |
| Brand assets | `docs/assets/brand/` identical to `e58625d` |
| Ledger | Reconciled to **782 runner minutes (579 x64, 203 ARM64), $0**, by adding runs 49362891422, 49365153943 and 49365153928 ([ledger](../../project/actions-ledger.md)) |

## 2. The weekly dependency schedule

Investigated, report only; nothing was changed.

| Question | Finding |
|---|---|
| Configuration | `deps.yml` has `schedule: cron "17 6 * * 1"` (Mondays 06:17 UTC), added on 2026-12-11 in `401b06a`. The file last changed on 2026-12-12 in `f3d93d0`, which replaced its push trigger with `workflow_call`. The cron expression is valid and the workflow is on the default branch. |
| Workflow state | `active` |
| Scheduled runs | The repository has never recorded a `schedule` event. Every `deps.yml` run since 2026-12-11 came from a push, a manual dispatch or a call from CI. |
| Occurrences due | One: Monday 2026-12-14 06:17 UTC. It did not run. |
| Repository restrictions | None found. Actions are enabled, the repository is public and active, and the workflow is not disabled. |
| Dependency security | Not a failure: `cargo deny` and `cargo audit` pass in every full CI run, the latest in 49365153943 on `main`. |

**Interpretation.** One missed occurrence is consistent with GitHub's documented best-effort scheduling, which can delay or drop scheduled runs, especially for a workflow whose schedule is new. From the repository alone this cannot be told apart from a GitHub-side restriction; only GitHub support could say. **Recommendation:** observe the next occurrence, Monday 2026-12-21 06:17 UTC, before changing anything. Dependency policy and the scheduled workflow are unchanged.

## 3. What L2 builds

Pending; completed before the pre-merge gate.
