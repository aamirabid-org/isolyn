#!/usr/bin/env python3
"""Fail if a file in docs/benchmarks/ is not linked from its README index,
or the index links a file that does not exist."""

import re
import sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent / "docs" / "benchmarks"
index = (root / "README.md").read_text()
linked = set(re.findall(r"\]\(([^)/]+)\)", index))
present = {p.name for p in root.iterdir() if p.is_file() and p.name != "README.md"}
missing = sorted(present - linked)
dangling = sorted(name for name in linked - present if not name.startswith(("http", "#", "..")))
for name in missing:
    print(f"benchmark index: {name} is not listed in docs/benchmarks/README.md", file=sys.stderr)
for name in dangling:
    print(f"benchmark index: README links missing file {name}", file=sys.stderr)
if missing or dangling:
    sys.exit(1)
print(f"benchmark index: {len(present)} files listed")
