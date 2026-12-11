#!/bin/sh
# Applies the repository settings approved at G1 (docs/M6_PLAN.md §8) that
# GitHub offers only for public repositories. Run it immediately after the
# repository becomes public, which needs G2 authorization.
#
#   sh scripts/apply-public-settings.sh           # show what would be applied
#   sh scripts/apply-public-settings.sh --apply   # apply it
#
# Needs an authenticated gh with admin rights on the repository.
set -eu

repo=aamirabid-org/isolyn
apply=false
[ "${1:-}" = "--apply" ] && apply=true

visibility=$(gh api "repos/$repo" --jq .visibility)
if [ "$visibility" != "public" ]; then
    echo "repository is $visibility; these settings need a public repository" >&2
    $apply && exit 1
fi

ruleset=$(cat <<'EOF'
{
  "name": "main",
  "target": "branch",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["~DEFAULT_BRANCH"], "exclude": [] } },
  "bypass_actors": [
    { "actor_id": 5, "actor_type": "RepositoryRole", "bypass_mode": "always" }
  ],
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    { "type": "required_linear_history" },
    {
      "type": "required_status_checks",
      "parameters": {
        "strict_required_status_checks_policy": false,
        "required_status_checks": [
          { "context": "Change scope" },
          { "context": "standard (linux/amd64)" },
          { "context": "standard (linux/arm64)" },
          { "context": "adversarial (linux/amd64)" },
          { "context": "adversarial (linux/arm64)" },
          { "context": "Minimum Rust and packaged crate (linux/amd64)" },
          { "context": "Matched echo (linux/amd64)" }
        ]
      }
    }
  ]
}
EOF
)

run() {
    echo "+ $*"
    if $apply; then "$@"; fi
}

echo "Ruleset for main: required checks, no force pushes or deletion, linear history, admin bypass"
if $apply; then
    printf '%s' "$ruleset" | gh api -X POST "repos/$repo/rulesets" --input - --jq '.id'
else
    printf '%s\n' "$ruleset"
fi

echo "Private vulnerability reporting (O5)"
run gh api -X PUT "repos/$repo/private-vulnerability-reporting"

echo "Secret scanning with push protection"
run gh api -X PATCH "repos/$repo" \
    -f 'security_and_analysis[secret_scanning][status]=enabled' \
    -f 'security_and_analysis[secret_scanning_push_protection][status]=enabled'

echo "Approval for workflows from first-time contributors"
run gh api -X PUT "repos/$repo/actions/permissions/fork-pr-contributor-approval" \
    -f approval_policy=first_time_contributors

echo "GitHub Pages, deployed by the Pages workflow (O6)"
run gh api -X POST "repos/$repo/pages" -f build_type=workflow
run gh api -X PATCH "repos/$repo" -f homepage="https://aamirabid-org.github.io/isolyn/"

if $apply; then
    echo "Read back:"
    gh api "repos/$repo" --jq '{visibility, homepage, security_and_analysis}'
    gh api "repos/$repo/private-vulnerability-reporting"
    gh api "repos/$repo/rulesets" --jq '.[] | {id, name, enforcement}'
fi
