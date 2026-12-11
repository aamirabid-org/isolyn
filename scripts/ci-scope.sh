#!/bin/sh
# Reads changed paths on standard input and prints "docs" only if every path
# is documentation that no build, test, example, package or CI policy reads.
# Anything else, including a path this list does not know, an empty list or
# unreadable input, prints "full", so an uncertain change is always verified.
# scripts/test-ci-scope.sh pins the classification.
set -eu

full=false
seen=false
while IFS= read -r path; do
    [ -n "$path" ] || continue
    seen=true
    case "$path" in
        # Read by tests, the crate package or scripts/check-security-matrix.py.
        docs/api/* | docs/SECURITY_VERIFICATION.md | docs/THREAT_MODEL.md) full=true ;;
        # Evidence. JSON there is read by CI (the regression baseline).
        docs/benchmarks/*.json) full=true ;;
        docs/benchmarks/*.csv | docs/benchmarks/*.csv.gz | docs/benchmarks/*.log | \
            docs/benchmarks/*.txt | docs/benchmarks/*.patch | docs/benchmarks/*.md) ;;
        docs/benchmarks/*) full=true ;;
        # Documentation pages. Every change still builds and link-checks the site.
        docs/*.md) ;;
        # Packaged into the crate.
        README.md) full=true ;;
        # Other top-level documents. Nested Markdown elsewhere (examples/,
        # benches/, .github/) can be read by builds or templates.
        *.md | LICENSE) case "$path" in */*) full=true ;; esac ;;
        *) full=true ;;
    esac
done
if [ "$seen" = false ] || [ "$full" = true ]; then
    echo full
else
    echo docs
fi
