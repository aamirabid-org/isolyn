#!/usr/bin/env python3
"""Check that moving the documentation under /docs/ broke no old address.

  check-legacy-urls.py SITE_DIR
      Checks the output of scripts/build-site.py against
      docs/records/m7/URL_MIGRATION.tsv. The manifest must cover every URL in
      LEGACY_URLS.txt (before L1) and L2_URL_INVENTORY.txt (before L2). Then,
      by action: a landing URL is a website page; a redirect URL is a
      redirect page whose target is the manifest's, exists and is not itself
      a redirect, and agrees with PATH_MANIFEST.tsv for pages L1 moved; a
      copied file has the same bytes as its source under docs/ and as its
      copy under /docs/; a kept file has the bytes served before L2; an
      exempt address is absent and no page refers to it; a hashed or
      generated file is present and equals its /docs/ copy and the bytes served before L2 (L2_URL_INVENTORY.txt).
  check-legacy-urls.py --site URL
      The deployed site, over HTTPS: each URL the manifest keeps answers 200
      directly (no HTTP redirect is followed), each redirect page names the
      manifest's target, which answers 200, and each exempt address answers
      404.
  check-legacy-urls.py --release REF
      Every docs/ path the README at REF links to exists, including its
      section anchors; and every file under docs/ at REF is either still at
      its path or listed in the manifest with its new path present.
"""

import hashlib
import os
import re
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), ".."))
LEGACY = os.path.join(ROOT, "docs", "records", "m7", "LEGACY_URLS.txt")
INVENTORY = os.path.join(ROOT, "docs", "records", "m7", "L2_URL_INVENTORY.txt")
MIGRATION = os.path.join(ROOT, "docs", "records", "m7", "URL_MIGRATION.tsv")
MANIFEST = os.path.join(ROOT, "docs", "records", "PATH_MANIFEST.tsv")
REFRESH = re.compile(r'<meta http-equiv="refresh" content="0; url=([^"]+)">')
SCRIPT = re.compile(r'<script>location\.replace\("([^"]+)" \+ location\.hash\);</script>')
CANONICAL = re.compile(r'<link rel="canonical" href="([^"]+)">')
SITE = "https://isolyn.dev"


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


def listed(path):
    with open(path, encoding="utf-8") as f:
        return {line.split("\t")[0].rstrip("\n") for line in f if line.startswith("/")}


def migration():
    rows = []
    with open(MIGRATION, encoding="utf-8") as f:
        for line in f:
            if not line.startswith(("#", "old_url\t")):
                rows.append(line.rstrip("\n").split("\t"))
    return rows


def contents(path):
    with open(path, "rb") as f:
        return f.read()


def is_redirect(path):
    return path.endswith(".html") and REFRESH.search(contents(path).decode("utf-8", "replace")) is not None


def check_dir(site):
    rows = migration()
    errors = []
    covered = {row[0] for row in rows}
    for name, urls in (("LEGACY_URLS.txt", listed(LEGACY)), ("L2_URL_INVENTORY.txt", listed(INVENTORY))):
        for url in sorted(urls - covered):
            errors.append(f"{url} from {name} is not in URL_MIGRATION.tsv")
    moved = moved_pages()
    before = {}
    with open(INVENTORY, encoding="utf-8") as f:
        for line in f:
            if line.startswith("/"):
                fields = line.rstrip("\n").split("\t")
                before[fields[0]] = fields[3]
    counts = {}
    absent = []
    for old, action, new, *_ in rows:
        local = os.path.join(site, old.lstrip("/"))
        if old.endswith("/"):
            local = os.path.join(local, "index.html")
        present = os.path.isfile(local)
        if action == "landing":
            if not present or is_redirect(local):
                errors.append(f"{old}: should be a website page")
        elif action == "redirect":
            if not present:
                errors.append(f"{old}: no redirect page")
                continue
            text = contents(local).decode("utf-8")
            targets = {m.group(1) for m in (REFRESH.search(text), SCRIPT.search(text)) if m}
            canonical = CANONICAL.search(text)
            if targets != {new}:
                errors.append(f"{old}: redirects to {sorted(targets)}, manifest says {new}")
            elif not canonical or canonical.group(1) != SITE + new:
                errors.append(f"{old}: canonical link is not {SITE + new}")
            elif '<meta name="robots" content="noindex">' not in text:
                errors.append(f"{old}: redirect page is not noindex")
            elif old in moved and new != "/docs" + moved[old]:
                errors.append(f"{old}: PATH_MANIFEST.tsv moved it to {moved[old]}, manifest says {new}")
            elif not os.path.isfile(os.path.join(site, new.lstrip("/"))):
                errors.append(f"{old}: target {new} is not in the site")
            elif is_redirect(os.path.join(site, new.lstrip("/"))):
                errors.append(f"{old}: target {new} is itself a redirect")
        elif action == "copy":
            source = os.path.join(ROOT, "docs", old.lstrip("/"))
            copy = os.path.join(site, "docs", old.lstrip("/"))
            if not present:
                errors.append(f"{old}: not in the site")
            elif contents(local) != contents(source):
                errors.append(f"{old}: differs from docs{old}")
            elif not os.path.isfile(copy) or contents(copy) != contents(local):
                errors.append(f"{old}: differs from or is missing at /docs{old}")
        elif action == "kept":
            if not present:
                errors.append(f"{old}: not in the site")
            elif hashlib.sha256(contents(local)).hexdigest() != before.get(old):
                errors.append(f"{old}: bytes differ from those served before L2")
        elif action == "exempt":
            if present:
                errors.append(f"{old}: exempt, but still in the site")
            absent.append(old)
        elif action in ("hashed", "generated"):
            if not present:
                errors.append(f"{old}: missing, and not an approved exemption")
                continue
            copy = os.path.join(site, new.lstrip("/"))
            if not os.path.isfile(copy) or contents(copy) != contents(local):
                errors.append(f"{old}: differs from or is missing at {new}")
            elif hashlib.sha256(contents(local)).hexdigest() != before.get(old):
                errors.append(f"{old}: bytes differ from those served before L2")
        else:
            errors.append(f"{old}: unknown action {action}")
            continue
        counts[action] = counts.get(action, 0) + 1
    # No page may still load an exempt address.
    exempt = set(absent)
    for directory, _, files in os.walk(site):
        for name in files:
            if not name.endswith(".html"):
                continue
            page = os.path.join(directory, name)
            base = "/" + os.path.relpath(page, site).replace(os.sep, "/")
            for ref in re.findall(r'(?:href|src)="([^"#?]+)', contents(page).decode("utf-8", "replace")):
                if "://" in ref or ref.startswith(("mailto:", "data:")):
                    continue
                resolved = urllib.parse.urljoin(base, ref)
                if resolved in exempt:
                    errors.append(f"{base} refers to the exempt address {resolved}")
    legacy = listed(LEGACY)
    for url in sorted(exempt):
        print(f"legacy URLs: exempt, answers 404: {url}" + (" (listed in LEGACY_URLS.txt)" if url in legacy else ""))
    summary = ", ".join(f"{n} {a}" for a, n in sorted(counts.items()))
    served = len(legacy - exempt)
    return errors, (f"{len(rows)} URLs: {summary}; {served} of the {len(legacy)} in LEGACY_URLS.txt served, "
                    f"no page refers to an exempt address")


class NoRedirect(urllib.request.HTTPRedirectHandler):
    """Report an HTTP redirect as its status instead of following it."""

    def redirect_request(self, *args, **kwargs):
        return None


OPENER = urllib.request.build_opener(NoRedirect)


def fetch(url):
    """Status and body of one GET, without following redirects. A network
    failure is retried twice, then reported as status 0."""
    request = urllib.request.Request(url, headers={"User-Agent": "isolyn-legacy-url-check"})
    for attempt in range(3):
        try:
            with OPENER.open(request, timeout=30) as response:
                return response.status, response.read()
        except urllib.error.HTTPError as error:
            return error.code, b""
        except (urllib.error.URLError, OSError):
            if attempt == 2:
                return 0, b""
            time.sleep(2)


def check_site(base):
    base = base.rstrip("/")
    errors, served, redirected, skipped = [], 0, 0, 0
    for old, action, new, *_ in migration():
        status, body = fetch(base + old)
        if action == "exempt":
            if status != 404:
                errors.append(f"{old}: exempt, but answers HTTP {status} instead of 404")
            else:
                skipped += 1
            continue
        if status != 200:
            errors.append(f"{old}: HTTP {status}")
            continue
        if action != "redirect":
            served += 1
            continue
        target = REFRESH.search(body.decode("utf-8", "replace"))
        if not target or target.group(1) != new:
            errors.append(f"{old}: redirect page does not point to {new}")
            continue
        status, _ = fetch(base + new)
        if status != 200:
            errors.append(f"{old}: redirect target {new} answers HTTP {status}")
        else:
            redirected += 1
    return errors, (f"{served} served at their old URL, {redirected} redirect pages whose targets answer 200, "
                    f"{skipped} exempt addresses answering 404")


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
    occurrences = re.findall(r'(?:\]\(|src="|srcset=")(docs/[^)"\s]+)', readme)
    links = sorted(set(occurrences))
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
    return errors, (f"{len(occurrences)} README links at {ref} to docs/, {len(links)} distinct, all resolve; of its {len(files)} files under docs/, "
                    f"{kept} are at their path and {relocated} moved as the manifest records")


def main():
    args = sys.argv[1:]
    if len(args) == 1 and not args[0].startswith("--"):
        errors, summary = check_dir(args[0])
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
