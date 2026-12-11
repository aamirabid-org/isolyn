#!/usr/bin/env python3
"""Prepare the mdBook source for the documentation site.

Copies docs/ and the root community files into OUT, rewrites relative links so
they resolve inside the site, and points links to other repository files at
GitHub. Every page moved in M7 (docs/records/PATH_MANIFEST.tsv) gets a redirect
page at its old address, so old URLs keep working; mdBook copies these HTML
files into the site unchanged. Usage: build-docs-site.py OUT [REPOSITORY_URL]
"""

import html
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
SITE = "https://isolyn.dev/"
MANIFEST = os.path.join(ROOT, "docs", "records", "PATH_MANIFEST.tsv")
# GitHub Pages cannot send HTTP redirects. The script keeps the fragment, so
# links to a section of an old page land on the same section; the refresh and
# the plain link cover clients without JavaScript.
REDIRECT = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>{title} has moved</title>
<meta name="robots" content="noindex">
<link rel="canonical" href="{canonical}">
<script>location.replace("{target}" + location.hash);</script>
<meta http-equiv="refresh" content="0; url={target}">
</head>
<body>
<p>This page has moved to <a href="{target}">{title}</a>.</p>
</body>
</html>
"""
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
"""


def site_path(repo_path):
    """The page's path in the site, or None if it is not part of the site."""
    if repo_path.startswith("docs/"):
        return repo_path[len("docs/"):]
    if repo_path == "README.md":
        # The first chapter is also copied to index.html at the site root, so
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


def write_redirects(src):
    """Writes a redirect page at the old address of every moved page."""
    count = 0
    with open(MANIFEST, encoding="utf-8") as f:
        for line in f:
            if line.startswith(("#", "old_path\t")):
                continue
            old, new = line.split("\t")[:2]
            if not (old.endswith(".md") and new.endswith(".md")):
                continue
            old_page = site_path(old)[: -len(".md")] + ".html"
            new_page = site_path(new)[: -len(".md")] + ".html"
            destination = os.path.join(src, old_page)
            if os.path.exists(destination):
                raise SystemExit(f"redirect would replace {old_page}")
            with open(os.path.join(ROOT, new), encoding="utf-8") as page:
                title = page.readline().lstrip("#").strip()
            target = os.path.relpath(new_page, os.path.dirname(old_page) or ".")
            os.makedirs(os.path.dirname(destination), exist_ok=True)
            with open(destination, "w", encoding="utf-8") as out:
                out.write(REDIRECT.format(
                    title=html.escape(title),
                    canonical=SITE + new_page,
                    target=html.escape(target),
                ))
            count += 1
    return count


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

    write_redirects(src)
    with open(os.path.join(src, "book.toml"), "w", encoding="utf-8") as f:
        f.write(BOOK.format(build=os.path.join(out, "book"), repo=repo_url))


if __name__ == "__main__":
    main()
