#!/usr/bin/env bash
# Print one ledger row per completed workflow run: job-minutes per runner
# architecture, each job rounded up to a whole minute as GitHub bills them.
#
#   scripts/actions-minutes.sh RUN_ID...
set -euo pipefail

repo=${ISOLYN_REPO:-aamirabid-org/isolyn}

for run in "$@"; do
    gh api "repos/$repo/actions/runs/$run" \
        --jq '"\(.id)\t\(.name)\t\(.head_sha[0:7])\t\(.event)\t\(.conclusion)"' |
        tr -d '\n'
    gh api --paginate "repos/$repo/actions/runs/$run/jobs?filter=all&per_page=100" \
        --jq '.jobs[] | select(.started_at != null and .completed_at != null)
              | [(.labels | join(",")), .started_at, .completed_at] | @tsv' |
        python3 -c '
import sys
from datetime import datetime
from math import ceil
totals = {"x64": 0, "arm64": 0}
for line in sys.stdin:
    labels, start, end = line.rstrip("\n").split("\t")
    seconds = (datetime.fromisoformat(end) - datetime.fromisoformat(start)).total_seconds()
    if seconds <= 0:
        continue
    totals["arm64" if "arm" in labels else "x64"] += ceil(seconds / 60)
print("\t%d\t%d" % (totals["x64"], totals["arm64"]))
'
done
