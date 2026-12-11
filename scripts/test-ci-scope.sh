#!/bin/sh
# Pins how scripts/ci-scope.sh classifies changes. Each case is a list of
# changed paths (separated by spaces) and the expected scope.
set -eu
cd "$(dirname "$0")/.."

failures=0
check() {
    expected=$1
    shift
    actual=$(printf '%s\n' "$@" | sh scripts/ci-scope.sh)
    if [ "$actual" != "$expected" ]; then
        echo "FAIL: [$*] gave $actual, expected $expected"
        failures=$((failures + 1))
    fi
}

# Documentation only.
check docs docs/ROADMAP.md
check docs docs/project/roadmap.md
check docs docs/guide/limitations.md docs/reference/api.md docs/reference/api-examples.md
check docs docs/architecture/adr/0001-foundation.md docs/architecture/adr/README.md
check docs docs/security/dependencies.md docs/security/m1-security.md docs/performance/benchmarks.md
check docs docs/records/README.md docs/records/m7/M7_PLAN.md
check docs docs/LIMITATIONS.md docs/API.md
check docs docs/records/m6/G2_RELEASE_CANDIDATE.md
check docs docs/SUMMARY.md docs/M6_ACCEPTANCE.md
check docs docs/benchmarks/m6-release-48845756933.log docs/benchmarks/README.md
check docs docs/benchmarks/a.csv docs/benchmarks/b.csv.gz docs/benchmarks/c.txt docs/benchmarks/d.patch
check docs CHANGELOG.md SECURITY.md SUPPORT.md CONTRIBUTING.md CODE_OF_CONDUCT.md BRAND_LICENSE.md LICENSE

# Engineering: source, tests, dependencies, workflows, configuration, build scripts.
check full src/lib.rs
check full tests/interfaces/http.rs
check full benches/echo.rs
check full examples/embed.rs
check full Cargo.toml
check full Cargo.lock
check full deny.toml
check full .github/workflows/ci.yml
check full .github/workflows/deps.yml
check full .github/rulesets/main.json
check full scripts/ci-scope.sh
check full scripts/build-docs-site.py
check full rust-toolchain.toml

# Documentation that code, tests, the package or CI policy reads.
check full README.md
check full docs/api/isolyn-v1.schema.json
check full docs/api/examples/isolyn.toml
check full docs/SECURITY_VERIFICATION.md
check full docs/THREAT_MODEL.md
check full docs/security/security-verification.md
check full docs/security/threat-model.md
check full docs/records/PATH_MANIFEST.tsv
check full docs/records/m7/LEGACY_URLS.txt
check full scripts/check-legacy-urls.py
check full scripts/check-link-only-changes.py
check full docs/benchmarks/m5-regression-baseline.json
check full docs/benchmarks/unknown.bin
check full examples/README.md
check full .github/pull_request_template.md
check full docs/theme/favicon.svg
check full docs/assets/brand/logo-light.svg

# Mixed changes take the strictest scope.
check full docs/ROADMAP.md src/lib.rs
check full docs/guide/limitations.md docs/security/threat-model.md
check full docs/benchmarks/x.log docs/benchmarks/m5-regression-baseline.json

# Uncertain input fails closed.
check full
check full ""

if [ "$failures" -ne 0 ]; then
    echo "$failures scope case(s) failed"
    exit 1
fi
echo "ci-scope: all cases passed"
