#!/usr/bin/env python3
"""Check the deployed isolyn.dev against the artifact GitHub Pages deployed.

  verify-live-site.py ARTIFACT_DIR [BASE_URL]

ARTIFACT_DIR is the unpacked github-pages artifact of the deploying run.
BASE_URL defaults to https://isolyn.dev. No HTTP redirect is followed: a
3xx is reported as itself. Checks:
  - every file in the artifact answers 200 directly with the same bytes;
  - every sitemap URL answers 200 with its own canonical link, a title, a
    description, Open Graph data and a reachable Open Graph image;
  - robots.txt, sitemap.xml and favicon.ico are served;
  - the home page's Schema.org data parses and names no URL that fails;
  - paths that never existed answer 404 with the website's not-found page;
  - http:// redirects to https://, www and the github.io address redirect to
    the apex, and the TLS certificate is valid for isolyn.dev;
  - the external links of the v0.1.0 release notes and README, reported
    separately: they are not part of the site.
Prints one line per finding and a summary; exits 1 if a site check fails.
External links never fail the run.
"""

import datetime
import hashlib
import html
import json
import os
import re
import socket
import ssl
import sys
import time
import urllib.error
import urllib.request

UA = {"User-Agent": "isolyn-live-site-check"}


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


OPENER = urllib.request.build_opener(NoRedirect)


def get(url, headers=None):
    request = urllib.request.Request(url, headers={**UA, **(headers or {})})
    for attempt in range(3):
        try:
            with OPENER.open(request, timeout=30) as response:
                return response.status, response.headers, response.read()
        except urllib.error.HTTPError as error:
            return error.code, error.headers, error.read() if error.fp else b""
        except (urllib.error.URLError, OSError) as error:
            if attempt == 2:
                return 0, {}, str(error).encode()
            time.sleep(2)


def find(pattern, text):
    match = re.search(pattern, text, re.S)
    return html.unescape(match.group(1)).strip() if match else None


def main():
    if len(sys.argv) not in (2, 3):
        raise SystemExit(__doc__)
    artifact = sys.argv[1]
    base = (sys.argv[2] if len(sys.argv) == 3 else "https://isolyn.dev").rstrip("/")
    failures = []

    def fail(message):
        failures.append(message)
        print(f"FAIL {message}")

    # 1. Every deployed file, byte for byte.
    files = sorted(
        os.path.relpath(os.path.join(d, n), artifact).replace(os.sep, "/")
        for d, _, names in os.walk(artifact) for n in names)
    same = 0
    for relative in files:
        status, _, body = get(f"{base}/{relative}")
        with open(os.path.join(artifact, relative), "rb") as f:
            expected = f.read()
        if status != 200:
            fail(f"/{relative}: HTTP {status}")
        elif hashlib.sha256(body).digest() != hashlib.sha256(expected).digest():
            fail(f"/{relative}: live bytes differ from the artifact")
        else:
            same += 1
    print(f"artifact: {same} of {len(files)} files answer 200 directly with the artifact's bytes")

    # 2. Sitemap pages and their metadata.
    status, _, sitemap = get(f"{base}/sitemap.xml")
    locs = re.findall(r"<loc>([^<]+)</loc>", sitemap.decode())
    images = set()
    for loc in locs:
        status, _, body = get(loc)
        text = body.decode("utf-8", "replace")
        if status != 200:
            fail(f"{loc}: HTTP {status}")
            continue
        canonical = find(r'<link rel="canonical" href="(.*?)">', text)
        if canonical != loc:
            fail(f"{loc}: canonical {canonical}")
        for label, pattern in (("title", r"<title>(.*?)</title>"),
                               ("description", r'<meta name="description" content="(.*?)">'),
                               ("og:title", r'<meta property="og:title" content="(.*?)">'),
                               ("og:url", r'<meta property="og:url" content="(.*?)">'),
                               ("og:image", r'<meta property="og:image" content="(.*?)">')):
            if not find(pattern, text):
                fail(f"{loc}: no {label}")
        if 'name="robots" content="noindex"' in text:
            fail(f"{loc}: in the sitemap but noindex")
        images.add(find(r'<meta property="og:image" content="(.*?)">', text))
    print(f"sitemap: {len(locs)} URLs checked for status, canonical link, title, description and Open Graph data")
    for image in sorted(i for i in images if i):
        status, headers, body = get(image)
        kind = headers.get("Content-Type", "")
        if status != 200 or not kind.startswith("image/"):
            fail(f"Open Graph image {image}: HTTP {status} {kind}")
        else:
            print(f"social preview: {image} HTTP 200 {kind}, {len(body)} bytes")

    # 3. robots.txt, favicon.
    status, _, robots = get(f"{base}/robots.txt")
    print(f"robots.txt: HTTP {status}: " + " | ".join(robots.decode().strip().splitlines()))
    if status != 200 or f"Sitemap: {base}/sitemap.xml" not in robots.decode():
        fail("robots.txt")
    status, headers, _ = get(f"{base}/favicon.ico")
    print(f"favicon.ico: HTTP {status} {headers.get('Content-Type', '')}")
    if status != 200:
        fail("favicon.ico")

    # 4. Structured data.
    _, _, home = get(f"{base}/")
    block = json.loads(find(r'<script type="application/ld\+json">(.*?)</script>', home.decode()))
    # One object (L2) or an @graph of WebSite and SoftwareSourceCode (L4).
    nodes = block.get("@graph", [block])
    software = [node for node in nodes if node.get("@type") == "SoftwareSourceCode"]
    if len(software) != 1:
        fail(f"structured data: {len(software)} SoftwareSourceCode nodes, expected 1")
        software = []
    checks = []
    for data in software:
        print(f"structured data: {data['@type']} {data['name']} {data['version']}, licence {data['license']}")
        checks += [(key, data[key]) for key in ("url", "codeRepository", "image")]
        print(f"structured data sameAs (reported only): {', '.join(data.get('sameAs', []))}")
    for node in nodes:
        if node.get("@type") == "WebSite":
            print(f"structured data: WebSite {node['name']}")
            checks.append(("WebSite url", node["url"]))
    for key, url in checks:
        status, _, _ = get(url)
        print(f"structured data {key}: {url} HTTP {status}")
        if status != 200:
            fail(f"structured data {key} {url}: HTTP {status}")

    # 5. Genuine 404s.
    for path in ("/no-such-page", "/docs/no-such-page.html", "/guide/no-such-page.html",
                 "/assets/no-such-file.png", "/toc-e35b3f83.js", "/searchindex-449b4964.js",
                 "/toc-7e539e4a.js", "/book.toml"):
        status, _, body = get(base + path)
        page = "website not-found page" if "Page not found" in body.decode("utf-8", "replace") else "other body"
        print(f"404 check {path}: HTTP {status}, {page}")
        if status != 404:
            fail(f"{path}: HTTP {status}, expected 404")

    # 6. Domain behaviour and TLS.
    host = base.split("//", 1)[1]
    for url, expected in ((f"http://{host}/", f"https://{host}/"),
                          (f"http://{host}/docs/", f"https://{host}/docs/"),
                          (f"https://www.{host}/", f"https://{host}/"),
                          (f"http://www.{host}/", None),
                          ("https://aamirabid-org.github.io/isolyn/", f"https://{host}/")):
        status, headers, _ = get(url)
        location = headers.get("Location")
        print(f"redirect {url}: HTTP {status} -> {location}")
        if expected and (status not in (301, 308) or location != expected):
            fail(f"{url}: HTTP {status} -> {location}, expected a permanent redirect to {expected}")
    context = ssl.create_default_context()
    with socket.create_connection((host, 443), timeout=30) as raw:
        with context.wrap_socket(raw, server_hostname=host) as tls:
            cert = tls.getpeercert()
            version = tls.version()
    not_after = datetime.datetime.strptime(cert["notAfter"], "%b %d %H:%M:%S %Y %Z")
    issuer = dict(item[0] for item in cert["issuer"])
    names = [value for key, value in cert.get("subjectAltName", ()) if key == "DNS"]
    print(f"TLS: {version}, verified for {host} by the system trust store; issuer {issuer.get('organizationName')} "
          f"{issuer.get('commonName')}; names {', '.join(names)}; valid until {not_after:%Y-%m-%d}")
    status, headers, _ = get(f"{base}/")
    print(f"HSTS header: {headers.get('Strict-Transport-Security', 'none')}")

    # 7. External links of the release notes and README (reported only).
    for url in ("https://crates.io/crates/isolyn/0.1.0", "https://crates.io/api/v1/crates/isolyn/0.1.0",
                "https://docs.rs/isolyn/0.1.0", "https://docs.rs/crate/isolyn/0.1.0",
                "https://github.com/aamirabid-org/isolyn/releases/tag/v0.1.0",
                "https://github.com/aamirabid-org/isolyn/blob/v0.1.0/README.md",
                "https://github.com/aamirabid-org/isolyn/discussions",
                "https://github.com/aamirabid-org/isolyn/security/advisories/new"):
        status, headers, _ = get(url)
        note = f" -> {headers.get('Location')}" if 300 <= status < 400 else ""
        print(f"external {url}: HTTP {status}{note}")

    print(f"live site: {len(failures)} failures")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
