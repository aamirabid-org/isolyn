#!/usr/bin/env python3
"""Crawl a site and list every same-origin URL it serves.

Starts at the base URL (and any extra start paths), follows href, src, srcset
and content attributes of HTML pages, and prints one line per URL that answers
200: path, tab, content type. URLs that answer anything else are reported on
stderr and make the exit status 1. Fragments and query strings are ignored.

  crawl-site.py BASE_URL [START_PATH ...]
  crawl-site.py --dir BOOK_DIR [START_PATH ...]

With --dir it crawls a built site on disk instead, with the same rules a static
host applies: a path ending in / serves its index.html.
"""

import mimetypes
import os
import re
import sys
import urllib.error
import urllib.parse
import urllib.request
from html.parser import HTMLParser

ATTRIBUTES = {"href", "src", "srcset", "content"}


class Links(HTMLParser):
    def __init__(self):
        super().__init__()
        self.found = []

    def handle_starttag(self, tag, attrs):
        for name, value in attrs:
            if name not in ATTRIBUTES or not value:
                continue
            if name == "content":
                # Only refresh targets and absolute URLs carry links.
                refresh = re.match(r"\s*\d+\s*;\s*url=(.+)", value, re.I)
                if refresh:
                    self.found.append(refresh.group(1).strip())
                elif value.startswith(("http://", "https://", "/")):
                    self.found.append(value)
            elif name == "srcset":
                self.found.extend(part.strip().split()[0] for part in value.split(",") if part.strip())
            else:
                self.found.append(value)


def fetch_http(url):
    request = urllib.request.Request(url, headers={"User-Agent": "isolyn-site-crawl"})
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            if urllib.parse.urlsplit(response.geturl()).path != urllib.parse.urlsplit(url).path:
                return 301, "", b""
            return response.status, response.headers.get_content_type(), response.read()
    except urllib.error.HTTPError as error:
        return error.code, "", b""


def fetch_dir(root):
    def fetch(url):
        path = urllib.parse.unquote(urllib.parse.urlsplit(url).path)
        local = os.path.join(root, path.lstrip("/"))
        if path.endswith("/"):
            local = os.path.join(local, "index.html")
        if not os.path.isfile(local):
            return 404, "", b""
        kind = mimetypes.guess_type(local)[0] or "application/octet-stream"
        with open(local, "rb") as f:
            return 200, kind, f.read()
    return fetch


def main():
    args = sys.argv[1:]
    if args[:1] == ["--dir"] and len(args) >= 2:
        base, fetch, starts = "https://local.invalid/", fetch_dir(args[1]), args[2:]
    elif args and not args[0].startswith("--"):
        base, fetch, starts = args[0].rstrip("/") + "/", fetch_http, args[1:]
    else:
        raise SystemExit(__doc__)
    origin = urllib.parse.urlsplit(base).netloc
    queue = [urllib.parse.urljoin(base, path) for path in ["/", *starts]]
    seen, served, failed = set(queue), {}, {}
    while queue:
        url = queue.pop()
        status, kind, body = fetch(url)
        path = urllib.parse.urlsplit(url).path
        if status != 200:
            failed[path] = status
            continue
        served[path] = kind
        if kind != "text/html":
            continue
        parser = Links()
        parser.feed(body.decode("utf-8", "replace"))
        for link in parser.found:
            target = urllib.parse.urljoin(url, link)
            parts = urllib.parse.urlsplit(target)
            if parts.scheme not in ("http", "https") or parts.netloc != origin:
                continue
            clean = urllib.parse.urlunsplit((parts.scheme, parts.netloc, parts.path or "/", "", ""))
            if clean not in seen:
                seen.add(clean)
                queue.append(clean)
    for path in sorted(served):
        print(f"{path}\t{served[path]}")
    for path in sorted(failed):
        print(f"crawl: {path}: HTTP {failed[path]}", file=sys.stderr)
    print(f"crawl: {len(served)} URLs served, {len(failed)} not", file=sys.stderr)
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
