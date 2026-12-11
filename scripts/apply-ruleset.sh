#!/bin/sh
# Applies .github/rulesets/main.json to the existing "main" ruleset, or
# creates it. Prints the request and changes nothing unless --apply is given.
# The required check, "Required checks", is the gate job in ci.yml, accepted
# only from GitHub Actions (integration 15368). Nobody can bypass the ruleset.
set -eu
cd "$(dirname "$0")/.."

repo=aamirabid-org/isolyn
apply=false
case "${1:-}" in
    --apply) apply=true ;;
    "") ;;
    *) echo "usage: $0 [--apply]" >&2; exit 2 ;;
esac

file=.github/rulesets/main.json
python3 -I -c 'import json, sys; json.load(open(sys.argv[1]))' "$file"
id=$(gh api "repos/$repo/rulesets" --jq '.[] | select(.name == "main") | .id')

if [ -n "$id" ]; then
    echo "+ gh api -X PUT repos/$repo/rulesets/$id --input $file"
    $apply && gh api -X PUT "repos/$repo/rulesets/$id" --input "$file" > /dev/null
else
    echo "+ gh api -X POST repos/$repo/rulesets --input $file"
    $apply && id=$(gh api -X POST "repos/$repo/rulesets" --input "$file" --jq .id)
fi
cat "$file"

if $apply; then
    echo "Read back:"
    gh api "repos/$repo/rulesets/$id" --jq '{id, name, enforcement, bypass_actors, current_user_can_bypass, rules}'
fi
