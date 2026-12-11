#!/bin/sh
# Applies the repository settings approved at G1 (docs/records/m6/M6_PLAN.md §8) that
# GitHub offers only for public repositories. Run it immediately after the
# repository becomes public, which needs G2 authorization.
#
#   sh scripts/apply-public-settings.sh           # show what would be applied
#   sh scripts/apply-public-settings.sh --apply   # apply it
#   ... --domain isolyn.dev                       # also set the Pages custom domain
#
# Use --domain only after the owner has registered the domain, verified it for
# the organization and created its DNS records (docs/project/website-plan.md).
# HTTPS is enforced in a separate step once GitHub has issued the certificate.
#
# Needs an authenticated gh with admin rights on the repository.
set -eu

repo=aamirabid-org/isolyn
apply=false
domain=""
while [ $# -gt 0 ]; do
    case "$1" in
        --apply) apply=true ;;
        --domain) domain=${2:?--domain needs a name}; shift ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
    shift
done

visibility=$(gh api "repos/$repo" --jq .visibility)
if [ "$visibility" != "public" ]; then
    echo "repository is $visibility; these settings need a public repository" >&2
    $apply && exit 1
fi


run() {
    echo "+ $*"
    if $apply; then "$@"; fi
}

echo "Ruleset for main (.github/rulesets/main.json): the Required checks gate, no force pushes or deletion, linear history, no bypass"
if $apply; then sh scripts/apply-ruleset.sh --apply; else sh scripts/apply-ruleset.sh; fi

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
if [ -n "$domain" ]; then
    echo "Custom domain $domain"
    run gh api -X PUT "repos/$repo/pages" -f cname="$domain"
    run gh api -X PATCH "repos/$repo" -f homepage="https://$domain/"
    echo "Once the certificate is issued:"
    echo "  gh api -X PUT repos/$repo/pages -F https_enforced=true"
else
    run gh api -X PATCH "repos/$repo" -f homepage="https://aamirabid-org.github.io/isolyn/"
fi

if $apply; then
    echo "Read back:"
    gh api "repos/$repo" --jq '{visibility, homepage, security_and_analysis}'
    gh api "repos/$repo/pages" --jq '{html_url, cname, https_enforced, build_type}'
    gh api "repos/$repo/private-vulnerability-reporting"
    gh api "repos/$repo/rulesets" --jq '.[] | {id, name, enforcement}'
fi
