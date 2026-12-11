#!/usr/bin/env python3
"""Check docs/security/security-verification.md against the code and the test suite.

    cargo test --all-targets --features cli -- --list > tests.txt
    python3 scripts/check-security-matrix.py tests.txt [more lists...]

Fails when:
- a threat from a "Threat" table in docs/security/threat-model.md has no matrix row;
- a matrix ID is repeated;
- a test named in the Tests column is not in any of the given test lists
  (a name containing "/" is a CI workflow or script and must exist as a file);
- a file named in the Implementation column does not exist;
- a row has no test and its status is not "Accepted limitation";
- a status is not one of the known values.

Test lists come from `cargo test -- --list`, which includes ignored tests.
The native interface module only compiles on Linux, so run this on Linux.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MATRIX = ROOT / "docs" / "security" / "security-verification.md"
THREAT_MODEL = ROOT / "docs" / "security" / "threat-model.md"
STATUSES = {"Verified", "Partial", "Accepted limitation"}
COLUMNS = ["ID", "Threat", "Controls", "Implementation", "Tests", "Evidence", "Gaps and residual risk", "Status"]
TICKED = re.compile(r"`([^`]+)`")


def cells(line):
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def tables(text):
    """Yield (header, rows) for every Markdown table in text."""
    lines = text.splitlines()
    i = 0
    while i < len(lines):
        if lines[i].startswith("|") and i + 1 < len(lines) and re.match(r"^\|[\s:|-]+\|$", lines[i + 1]):
            header = cells(lines[i])
            rows = []
            i += 2
            while i < len(lines) and lines[i].startswith("|"):
                rows.append(cells(lines[i]))
                i += 1
            yield header, rows
        else:
            i += 1


def main(lists):
    if not lists:
        sys.exit("usage: check-security-matrix.py TEST_LIST...")
    tests = set()
    for path in lists:
        for line in Path(path).read_text().splitlines():
            if line.endswith(": test"):
                tests.add(line[: -len(": test")])
    if not tests:
        sys.exit("no tests in the given lists")

    threats = []
    for header, rows in tables(THREAT_MODEL.read_text()):
        if header and header[0] == "Threat":
            threats.extend(row[0] for row in rows)

    errors = []
    rows = [row for header, body in tables(MATRIX.read_text()) if header == COLUMNS for row in body]
    if not rows:
        errors.append(f"no table with columns {COLUMNS} in {MATRIX.name}")
    seen_ids = set()
    covered = set()
    for row in rows:
        if len(row) != len(COLUMNS):
            errors.append(f"row has {len(row)} cells: {row[0]}")
            continue
        entry = dict(zip(COLUMNS, row))
        ident = entry["ID"]
        if ident in seen_ids:
            errors.append(f"{ident}: repeated ID")
        seen_ids.add(ident)
        covered.add(entry["Threat"])
        if entry["Status"] not in STATUSES:
            errors.append(f"{ident}: unknown status {entry['Status']!r}")
        named = TICKED.findall(entry["Tests"])
        for name in named:
            if "/" in name:
                if not (ROOT / name).is_file():
                    errors.append(f"{ident}: no check file {name}")
            elif name not in tests:
                errors.append(f"{ident}: no test named {name}")
        if not named and entry["Status"] != "Accepted limitation":
            errors.append(f"{ident}: no test and not an accepted limitation")
        for path in TICKED.findall(entry["Implementation"]):
            if not (ROOT / path).exists():
                errors.append(f"{ident}: no file {path}")

    for threat in threats:
        if threat not in covered:
            errors.append(f"threat model row has no matrix row: {threat}")

    for error in errors:
        print(f"security matrix: {error}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"security matrix: {len(rows)} rows, {len(threats)} threat-model threats covered, {len(tests)} tests listed")


if __name__ == "__main__":
    main(sys.argv[1:])
