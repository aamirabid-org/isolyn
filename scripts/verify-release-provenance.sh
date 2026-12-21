#!/bin/sh
# Verify the build provenance of a published release archive.
#
# Usage: verify-release-provenance.sh REPOSITORY VERSION ARCHIVE
#
# Resolves tag vVERSION in REPOSITORY to its commit, following annotated tags,
# and accepts ARCHIVE only if a valid attestation for its SHA-256 says that it
# was built from exactly that commit of REPOSITORY by REPOSITORY's
# .github/workflows/release.yml on a GitHub-hosted runner. The commit, not the
# ref the release workflow ran on, is what is checked: v0.1.0 was built on its
# tag and v0.1.1 on main at the commit its tag points to (see the 0.1.1
# maintenance record). Needs the GitHub CLI with a token (GH_TOKEN) and python3.
set -eu

[ $# -eq 3 ] || { echo "usage: $0 REPOSITORY VERSION ARCHIVE" >&2; exit 2; }
repo=$1 version=$2 archive=$3
[ -f "$archive" ] || { echo "$archive: no such file" >&2; exit 1; }

# Resolve the tag to a commit. An annotated tag points to a tag object, which
# is followed until a commit is reached.
obj=$(gh api "repos/$repo/git/ref/tags/v$version" --jq '.object.type + " " + .object.sha')
depth=0
while [ "${obj%% *}" = tag ]; do
    depth=$((depth + 1))
    [ "$depth" -le 5 ] || { echo "v$version: tag chain too long" >&2; exit 1; }
    obj=$(gh api "repos/$repo/git/tags/${obj#* }" --jq '.object.type + " " + .object.sha')
done
[ "${obj%% *}" = commit ] || { echo "v$version resolves to a ${obj%% *}, not a commit" >&2; exit 1; }
commit=${obj#* }
echo "v$version resolves to commit $commit"

workflow="$repo/.github/workflows/release.yml"
result=$(gh attestation verify "$archive" \
    --repo "$repo" \
    --source-digest "$commit" \
    --signer-workflow "$workflow" \
    --cert-oidc-issuer https://token.actions.githubusercontent.com \
    --deny-self-hosted-runners \
    --format json)

# gh has enforced the policy above; check the verified certificate again, so
# that the accepted identity is stated and printed explicitly.
printf '%s' "$result" | python3 -c '
import hashlib, json, sys
repo, commit, workflow, archive = sys.argv[1:]
digest = hashlib.sha256(open(archive, "rb").read()).hexdigest()
results = json.load(sys.stdin)
assert results, "no verified attestation"
for r in results:
    vr = r["verificationResult"]
    cert = vr["signature"]["certificate"]
    subjects = {s["digest"]["sha256"] for s in vr["statement"]["subject"]}
    assert digest in subjects, f"attestation does not cover sha256:{digest}"
    assert cert["sourceRepositoryURI"] == f"https://github.com/{repo}", cert["sourceRepositoryURI"]
    assert cert["sourceRepositoryDigest"] == commit, cert["sourceRepositoryDigest"]
    assert cert["buildSignerURI"].startswith(f"https://github.com/{workflow}@"), cert["buildSignerURI"]
    assert cert["runnerEnvironment"] == "github-hosted", cert["runnerEnvironment"]
    print("verified: sha256:" + digest)
    print("  source", cert["sourceRepositoryURI"], "@", cert["sourceRepositoryDigest"], "(" + cert["sourceRepositoryRef"] + ")")
    print("  signer", cert["buildSignerURI"])
    print("  run", cert["runInvocationURI"])
' "$repo" "$commit" "$workflow" "$archive"
