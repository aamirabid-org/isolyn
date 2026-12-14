#!/bin/sh
# Builds the isolyn.dev site and checks it: the website at /, the documentation
# at /docs/, and every older address. CI and the Pages workflow both run this.
#
#   scripts/build-pages.sh WORK_DIR
#
# Downloads the pinned mdBook and lychee into WORK_DIR/tools, verifies their
# SHA-256, and writes the site to WORK_DIR/public and a list of its files with
# their SHA-256 to WORK_DIR/site-files.tsv. External URLs are not fetched.
# mdBook and lychee publish no checksums; theirs were recorded on first
# download (M7 W1).
set -eu

work=$(mkdir -p "$1" && cd "$1" && pwd)
root=$(cd "$(dirname "$0")/.." && pwd)
tools="$work/tools"

mkdir -p "$tools"
cd "$tools"
curl -sSfLO https://github.com/rust-lang/mdBook/releases/download/v0.5.4/mdbook-v0.5.4-x86_64-unknown-linux-musl.tar.gz
curl -sSfLO https://github.com/lycheeverse/lychee/releases/download/lychee-v0.24.2/lychee-x86_64-unknown-linux-musl.tar.gz
sha256sum -c - <<'EOF'
5222beabd3e37dc5be0d18ff99b79058469354db5c220153a1b92db5ba12be89  mdbook-v0.5.4-x86_64-unknown-linux-musl.tar.gz
73657a111819a30c47c08352896796f23d64e4eb2b3ed39b6d32149241566fc5  lychee-x86_64-unknown-linux-musl.tar.gz
EOF
tar -xzf mdbook-v0.5.4-x86_64-unknown-linux-musl.tar.gz mdbook
tar -xzf lychee-x86_64-unknown-linux-musl.tar.gz --strip-components=1 lychee-x86_64-unknown-linux-musl/lychee

cd "$root"
python3 scripts/url-migration.py --check
python3 scripts/build-docs-site.py "$work/book"
"$tools/mdbook" build "$work/book/src"
python3 scripts/build-site.py "$work/book/book" "$work/public"
"$tools/lychee" --offline --include-fragments --no-progress --index-files index.html \
  --root-dir "$work/public" "$work/public/**/*.html"
python3 scripts/check-legacy-urls.py "$work/public"
python3 scripts/check-site.py "$work/public"
python3 scripts/check-legacy-urls.py --release v0.1.0

cd "$work/public"
find . -type f | LC_ALL=C sort | sed 's|^\./||' | while read -r file; do
  printf '%s\t%s\n' "$file" "$(sha256sum "$file" | cut -d' ' -f1)"
done > "$work/site-files.tsv"
echo "build-pages: $(wc -l < "$work/site-files.tsv") files in the site"
