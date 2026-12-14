#!/bin/sh
# Rehearses rolling isolyn.dev back to the site served before M7 L2, without
# touching any branch or deployment.
#
#   scripts/rollback-rehearsal.sh TOOLS_DIR WORK_DIR BUILD_DIR [BASE]
#
# In a disposable worktree of HEAD, reverts every commit after BASE (default
# 4b3c47a, the last revision before L2) without committing, checks that the
# result is exactly BASE's tree, builds the site the way BASE's Pages workflow
# did, with the pinned mdBook in TOOLS_DIR, and compares every file with the
# SHA-256 recorded for the deployed site in
# docs/records/m7/L2_URL_INVENTORY.txt. A match means the documented rollback
# (revert the L2 merge on main through a pull request, then let the Pages
# workflow deploy) gives back the site served before L2, file for file.
#
# BUILD_DIR must be the directory BASE's workflow built in, $RUNNER_TEMP/site:
# mdBook copies book.toml, which records it, into the site. Files whose names
# start with a dot are left out, as actions/upload-pages-artifact leaves them
# out of the deployed artifact.
set -eu

tools=$(cd "$1" && pwd)
work=$(mkdir -p "$2" && cd "$2" && pwd)
build=$3
base=${4:-4b3c47a}
root=$(cd "$(dirname "$0")/.." && pwd)
inventory="$root/docs/records/m7/L2_URL_INVENTORY.txt"
tree="$work/rollback"

git -C "$root" worktree add --detach "$tree" HEAD
git -C "$tree" revert --no-commit "$base..HEAD"
if ! git -C "$tree" diff --quiet "$base"; then
  echo "rollback-rehearsal: reverting $base..HEAD does not give $base's tree" >&2
  git -C "$tree" diff --stat "$base" >&2
  exit 1
fi
echo "rollback-rehearsal: reverting $(git -C "$root" rev-list --count "$base..HEAD") commits gives $base's tree"

cd "$tree"
python3 scripts/build-docs-site.py "$build"
"$tools/mdbook" build "$build/src"
python3 scripts/keep-legacy-assets.py "$build/book"

python3 - "$build/book" "$inventory" <<'EOF'
import hashlib, os, sys
book, inventory = sys.argv[1], sys.argv[2]
expected = {}
for line in open(inventory, encoding="utf-8"):
    if line.startswith("/") and not line.startswith("/\t"):
        fields = line.rstrip("\n").split("\t")
        expected[fields[0]] = fields[3]
built = {}
for directory, _, files in os.walk(book):
    for name in files:
        if name.startswith("."):
            continue
        path = os.path.join(directory, name)
        with open(path, "rb") as f:
            built["/" + os.path.relpath(path, book)] = hashlib.sha256(f.read()).hexdigest()
missing = sorted(set(expected) - set(built))
extra = sorted(set(built) - set(expected))
changed = sorted(p for p in set(expected) & set(built) if expected[p] != built[p])
for label, paths in (("missing", missing), ("not deployed before L2", extra), ("different bytes", changed)):
    for p in paths:
        print(f"rollback-rehearsal: {label}: {p}", file=sys.stderr)
if missing or extra or changed:
    sys.exit(1)
print(f"rollback-rehearsal: all {len(built)} files equal the site deployed before L2")
EOF
git -C "$root" worktree remove --force "$tree"
