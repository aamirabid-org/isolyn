#!/bin/sh
# Reads changed paths on standard input and prints "full" unless every path is
# documentation that no build, test, example or policy reads. An empty list
# also means "full", so an unknown change is always verified.
set -eu

full=false
seen=false
while IFS= read -r path; do
    [ -n "$path" ] || continue
    seen=true
    case "$path" in
        # Read by scripts/check-security-matrix.py.
        docs/api/* | docs/SECURITY_VERIFICATION.md | docs/THREAT_MODEL.md) full=true ;;
        docs/*.md | docs/*/*.md | docs/benchmarks/*) ;;
        *.md | LICENSE) case "$path" in */*) full=true ;; esac ;;
        *) full=true ;;
    esac
done
if [ "$seen" = false ] || [ "$full" = true ]; then
    echo full
else
    echo docs
fi
