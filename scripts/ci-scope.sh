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
        # The old paths of the two security documents hold stubs since M7 and
        # stay classified as before.
        docs/api/* | docs/security/security-verification.md | docs/security/threat-model.md | \
            docs/SECURITY_VERIFICATION.md | docs/THREAT_MODEL.md) full=true ;;
        # Evidence. JSON there is read by CI (the regression baseline).
        docs/benchmarks/*.json) full=true ;;
        docs/benchmarks/*.csv | docs/benchmarks/*.csv.gz | docs/benchmarks/*.log | \
            docs/benchmarks/*.txt | docs/benchmarks/*.patch | docs/benchmarks/*.md) ;;
        docs/benchmarks/*) full=true ;;
        # Documentation pages, in any folder under docs/. Every change still
        # builds and link-checks the site. The path manifest and the legacy URL
        # list under docs/records/ are read by the site build and its checks,
        # so as files that are not Markdown they take the full scope below.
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
