#!/usr/bin/env python3
"""Keep old content-hashed mdBook asset names answering after a rebuild.

mdBook names its theme files by a hash of their content, for example
toc-e35b3f83.js, and the table-of-contents script carries the navigation, so
any navigation change renames it. For every such name in
docs/records/m7/LEGACY_URLS.txt that the built site no longer has, this copies
the site's current file of the same kind (same directory, same name apart from
the hash) to the old name. It fails if there is not exactly one candidate.

Usage: keep-legacy-assets.py BOOK_DIR
"""

import os
import re
import shutil
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), ".."))
LEGACY = os.path.join(ROOT, "docs", "records", "m7", "LEGACY_URLS.txt")
HASHED = re.compile(r"^(?P<stem>.+)-[0-9a-f]{8}(?P<suffix>(?:\.min)?\.(?:js|css|svg|png))$")


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    book = sys.argv[1]
    kept = 0
    with open(LEGACY, encoding="utf-8") as f:
        paths = [line.split("\t")[0] for line in f if line.startswith("/")]
    for path in paths:
        old = os.path.join(book, path.lstrip("/"))
        match = HASHED.match(os.path.basename(path))
        if os.path.exists(old) or not match:
            continue
        directory = os.path.dirname(old)
        same_kind = [
            name for name in (os.listdir(directory) if os.path.isdir(directory) else [])
            if (m := HASHED.match(name)) and m["stem"] == match["stem"] and m["suffix"] == match["suffix"]
        ]
        if len(same_kind) != 1:
            raise SystemExit(f"keep-legacy-assets: {path}: expected one current file of the same kind, found {same_kind}")
        shutil.copyfile(os.path.join(directory, same_kind[0]), old)
        print(f"keep-legacy-assets: {path} now serves the current {same_kind[0]}")
        kept += 1
    print(f"keep-legacy-assets: {kept} old asset names kept")


if __name__ == "__main__":
    main()
