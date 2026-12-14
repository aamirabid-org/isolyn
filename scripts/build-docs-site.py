#!/usr/bin/env python3
"""Prepare the mdBook source for the documentation, served under /docs/.

Copies docs/ and the root community files into OUT/src, rewrites relative links
so they resolve inside the book, and points links to other repository files at
GitHub. mdBook then builds OUT/src into OUT/book, and scripts/build-site.py
puts that book under /docs/ of the website. The redirect pages for addresses
that moved are written by build-site.py at the site root, where those addresses
were served. Usage: build-docs-site.py OUT [REPOSITORY_URL]
"""

import os
import re
import shutil
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), ".."))
ROOT_PAGES = [
    "README.md",
    "CHANGELOG.md",
    "CONTRIBUTING.md",
    "SECURITY.md",
    "SUPPORT.md",
    "CODE_OF_CONDUCT.md",
]
LINK = re.compile(r"(\]\()([^)\s]+)(\))")
# Relative paths in HTML src and srcset attributes, such as the README logo.
ATTR = re.compile(r'((?:src|srcset)=")([^"\s]+)(")')
BOOK = """[book]
title = "Isolyn"
language = "en"
src = "."

[build]
build-dir = "{build}"
create-missing = false
use-default-preprocessors = false

[output.html]
git-repository-url = "{repo}"
no-section-label = true
site-url = "/docs/"
default-theme = "light"
preferred-dark-theme = "navy"
additional-css = ["theme/isolyn.css"]
"""


def site_path(repo_path):
    """The page's path in the site, or None if it is not part of the site."""
    if repo_path.startswith("docs/"):
        return repo_path[len("docs/"):]
    if repo_path == "README.md":
        # The first chapter is also copied to index.html at the book root, so
        # it must live at the root for its relative links to work in both.
        return "introduction.md"
    if repo_path in ROOT_PAGES:
        return "project/" + repo_path
    return None


def rewrite(text, repo_file, repo_url):
    here = os.path.dirname(site_path(repo_file))

    def fix(match):
        target = match.group(2)
        if re.match(r"^[a-z]+:", target) or target.startswith("#"):
            return match.group(0)
        path, sep, anchor = target.partition("#")
        resolved = os.path.normpath(os.path.join(os.path.dirname(repo_file), path))
        if resolved.startswith(".."):
            raise SystemExit(f"{repo_file}: link leaves the repository: {target}")
        mapped = site_path(resolved)
        if mapped is None:
            kind = "tree" if os.path.isdir(os.path.join(ROOT, resolved)) else "blob"
            new = f"{repo_url}/{kind}/main/{resolved}"
        else:
            new = os.path.relpath(mapped, here or ".")
        return match.group(1) + new + sep + anchor + match.group(3)

    return ATTR.sub(fix, LINK.sub(fix, text))


def main():
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    out = os.path.abspath(sys.argv[1])
    repo_url = sys.argv[2] if len(sys.argv) == 3 else "https://github.com/aamirabid-org/isolyn"
    src = os.path.join(out, "src")
    if os.path.exists(out):
        shutil.rmtree(out)
    shutil.copytree(os.path.join(ROOT, "docs"), src)
    os.makedirs(os.path.join(src, "project"), exist_ok=True)
    copied = {}
    for page in ROOT_PAGES:
        destination = os.path.join(src, site_path(page))
        shutil.copy(os.path.join(ROOT, page), destination)
        copied[os.path.normpath(destination)] = page

    for dirpath, _, files in os.walk(src):
        for name in files:
            if not name.endswith(".md"):
                continue
            full = os.path.normpath(os.path.join(dirpath, name))
            repo_file = copied.get(full, "docs/" + os.path.relpath(full, src))
            with open(full, encoding="utf-8") as f:
                text = f.read()
            with open(full, "w", encoding="utf-8") as f:
                f.write(rewrite(text, repo_file, repo_url))

    with open(os.path.join(src, "book.toml"), "w", encoding="utf-8") as f:
        f.write(BOOK.format(build=os.path.join(out, "book"), repo=repo_url))


if __name__ == "__main__":
    main()
