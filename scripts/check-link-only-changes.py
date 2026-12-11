#!/usr/bin/env python3
"""Show that a documentation move changed nothing but link targets.

Compares every Markdown file between two revisions, following renames, with
the target of every link masked out: `](target)`, and the src, srcset and
href attributes of inline HTML. A file whose masked text differs is listed
with the first differing line; so are files that exist in only one revision.
Moved files are paired by docs/records/PATH_MANIFEST.tsv at HEAD when it
exists, otherwise by git's rename detection; an old path that the manifest
says now holds a stub is reported as a stub, not compared.

Usage: check-link-only-changes.py BASE HEAD [PATH...]
With PATH, only files under those paths in HEAD are compared. Exits 1 if any
compared file differs in anything but its link targets.
"""

import re
import subprocess
import sys

LINK = re.compile(r"(\]\()[^)\s]+(\))")
ATTR = re.compile(r'((?:src|srcset|href)=")[^"\s]+(")')


def git(*args):
    return subprocess.check_output(["git", *args], text=True, stderr=subprocess.DEVNULL)


def masked(revision, path):
    text = git("show", f"{revision}:{path}")
    return ATTR.sub(r"\1…\2", LINK.sub(r"\1…\2", text)).splitlines()


def main():
    if len(sys.argv) < 3:
        raise SystemExit(__doc__)
    base, head, scope = sys.argv[1], sys.argv[2], sys.argv[3:]
    source = {}
    for line in git("diff", "-M50%", "--name-status", base, head, "--", "*.md").splitlines():
        fields = line.split("\t")
        if fields[0].startswith("R"):
            source[fields[2]] = fields[1]
    stubs = set()
    try:
        rows = git("show", f"{head}:docs/records/PATH_MANIFEST.tsv").splitlines()
    except subprocess.CalledProcessError:
        rows = []
    for row in rows:
        fields = row.split("\t")
        if row.startswith(("#", "old_path\t")) or len(fields) < 6:
            continue
        source[fields[1]] = fields[0]
        if fields[5] == "stub":
            stubs.add(fields[0])
    head_files = [
        f for f in git("ls-tree", "-r", "--name-only", head).split()
        if f.endswith(".md") and (not scope or any(f == p or f.startswith(p.rstrip("/") + "/") for p in scope))
    ]
    base_files = set(git("ls-tree", "-r", "--name-only", base).split())
    same = differ = new = stub = 0
    for f in sorted(head_files):
        if f in stubs:
            print(f"stub\t{f}")
            stub += 1
            continue
        old = source.get(f, f)
        if old not in base_files:
            print(f"new\t{f}")
            new += 1
            continue
        before, after = masked(base, old), masked(head, f)
        if before == after:
            same += 1
            continue
        differ += 1
        for number, (a, b) in enumerate(zip(before, after), 1):
            if a != b:
                print(f"differs\t{f}\tline {number}: {a!r} -> {b!r}")
                break
        else:
            print(f"differs\t{f}\tline count {len(before)} -> {len(after)}")
    print(f"compared {same + differ} files: {same} identical apart from link targets, "
          f"{differ} with other changes, {new} new, {stub} stubs at old paths")
    sys.exit(1 if differ else 0)


if __name__ == "__main__":
    main()
