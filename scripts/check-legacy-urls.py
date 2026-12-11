#!/usr/bin/env python3
"""Check that the documentation reorganisation broke no old address.

  check-legacy-urls.py BOOK_DIR
      Every URL in docs/records/m7/LEGACY_URLS.txt exists in the built site.
      If it is a redirect page, its target exists, is not itself a redirect,
      and is the page docs/records/PATH_MANIFEST.tsv moved it to.
  check-legacy-urls.py --site URL
      The same against the deployed site, over HTTPS: each URL answers 200.
  check-legacy-urls.py --release REF
      Every docs/ path the README at REF links to exists, including its
      section anchors; and every file under docs/ at REF is either still at
      its path or listed in the manifest with its new path present.
"""

import os
import re
import subprocess
import sys
import urllib.error
import urllib.parse
import urllib.request

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), ".."))
LEGACY = os.path.join(ROOT, "docs", "records", "m7", "LEGACY_URLS.txt")
MANIFEST = os.path.join(ROOT, "docs", "records", "PATH_MANIFEST.tsv")
REFRESH = re.compile(r'<meta http-equiv="refresh" content="0; url=([^"]+)">')


def legacy_paths():
    with open(LEGACY, encoding="utf-8") as f:
        return [line.split("\t")[0] for line in f if line.startswith("/")]


def manifest():
    rows = []
    with open(MANIFEST, encoding="utf-8") as f:
        for line in f:
            if not line.startswith(("#", "old_path\t")):
                rows.append(line.rstrip("\n").split("\t"))
    return rows


def moved_pages():
    """Old site page -> new site page, for every moved Markdown page."""
    pages = {}
    for old, new, *_ in manifest():
        if old.endswith(".md"):
            pages["/" + old[len("docs/"):-len(".md")] + ".html"] = "/" + new[len("docs/"):-len(".md")] + ".html"
    return pages


def check_book(book):
    moved = moved_pages()
    errors, direct, redirected = [], 0, 0
    for url in legacy_paths():
        path = url + "index.html" if url.endswith("/") else url
        local = os.path.join(book, path.lstrip("/"))
        if not os.path.isfile(local):
            errors.append(f"{url}: not in the site")
            continue
        text = open(local, encoding="utf-8", errors="replace").read() if local.endswith(".html") else ""
        target = REFRESH.search(text)
        if not target:
            if url in moved:
                errors.append(f"{url}: moved, but served without a redirect")
            direct += 1
            continue
        resolved = "/" + os.path.normpath(os.path.join(os.path.dirname(path), target.group(1))).lstrip("/")
        if resolved != moved.get(url):
            errors.append(f"{url}: redirects to {resolved}, manifest says {moved.get(url)}")
        elif not os.path.isfile(os.path.join(book, resolved.lstrip("/"))):
            errors.append(f"{url}: redirect target {resolved} is not in the site")
        elif REFRESH.search(open(os.path.join(book, resolved.lstrip("/")), encoding="utf-8").read()):
            errors.append(f"{url}: redirect target {resolved} is itself a redirect")
        else:
            redirected += 1
    return errors, f"{direct} served at their old path, {redirected} redirected to their new page"


def fetch(url):
    request = urllib.request.Request(url, headers={"User-Agent": "isolyn-legacy-url-check"})
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            return response.status, response.read()
    except urllib.error.HTTPError as error:
        return error.code, b""


def check_site(base):
    base = base.rstrip("/")
    moved = moved_pages()
    errors, direct, redirected = [], 0, 0
    for url in legacy_paths():
        status, body = fetch(base + url)
        if status != 200:
            errors.append(f"{url}: HTTP {status}")
            continue
        target = REFRESH.search(body.decode("utf-8", "replace")) if url.endswith(".html") else None
        if not target:
            direct += 1
            continue
        resolved = urllib.parse.urljoin(base + url, target.group(1))
        if resolved != base + moved.get(url, ""):
            errors.append(f"{url}: redirects to {resolved}")
            continue
        status, _ = fetch(resolved)
        if status != 200:
            errors.append(f"{url}: redirect target {resolved} answers HTTP {status}")
        else:
            redirected += 1
    return errors, f"{direct} served at their old path, {redirected} redirected and their targets answer 200"


def slugs(path):
    """GitHub's heading anchors in a Markdown file."""
    found = set()
    with open(path, encoding="utf-8") as f:
        for line in f:
            heading = re.match(r"^#+\s+(.*)$", line)
            if heading:
                text = re.sub(r"[^\w\- ]", "", heading.group(1).strip().lower())
                found.add(text.replace(" ", "-"))
    return found


def check_release(ref):
    errors = []
    readme = subprocess.check_output(["git", "-C", ROOT, "show", f"{ref}:README.md"], text=True)
    links = sorted(set(re.findall(r'(?:\]\(|src=")(docs/[^)"\s]+)', readme)))
    for link in links:
        path, _, anchor = link.partition("#")
        local = os.path.join(ROOT, path)
        if not os.path.isfile(local):
            errors.append(f"README at {ref} links to {path}, which is missing")
        elif anchor and anchor not in slugs(local):
            errors.append(f"README at {ref} links to {link}; {path} has no such section")
    moved = {row[0]: row[1] for row in manifest()}
    files = subprocess.check_output(["git", "-C", ROOT, "ls-tree", "-r", "--name-only", ref, "docs/"], text=True).split()
    kept = relocated = 0
    for path in files:
        if path in moved:
            if os.path.isfile(os.path.join(ROOT, moved[path])):
                relocated += 1
            else:
                errors.append(f"{path} moved to {moved[path]}, which is missing")
        elif os.path.isfile(os.path.join(ROOT, path)):
            kept += 1
        else:
            errors.append(f"{path} from {ref} is neither present nor in the manifest")
    return errors, (f"{len(links)} README links at {ref} resolve; of its {len(files)} files under docs/, "
                    f"{kept} are at their path and {relocated} moved as the manifest records")


def main():
    args = sys.argv[1:]
    if len(args) == 1 and not args[0].startswith("--"):
        errors, summary = check_book(args[0])
    elif len(args) == 2 and args[0] == "--site":
        errors, summary = check_site(args[1])
    elif len(args) == 2 and args[0] == "--release":
        errors, summary = check_release(args[1])
    else:
        raise SystemExit(__doc__)
    for error in errors:
        print(f"legacy URLs: {error}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"legacy URLs: {summary}")


if __name__ == "__main__":
    main()
