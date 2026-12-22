#!/usr/bin/env python3
"""Check the assembled isolyn.dev site for search and structure problems.

  check-site.py SITE_DIR

For every HTML page that is not a redirect page:
  - <html lang="en">, a non-empty <title> and description;
  - an indexable page has exactly one <h1>, a canonical URL that is its own
    address (or /docs/ for the book's first chapter), Open Graph title,
    description, URL and image, and a title and description no other
    indexable page uses;
  - every <img> has an alt attribute.
Every redirect page is noindex. robots.txt allows crawling and names the
sitemap. sitemap.xml lists exactly the indexable pages whose canonical URL is
their own address, each once, and nothing that is missing, a redirect or
noindex, and has the sitemap protocol's structure (urlset, url and loc only;
absolute HTTPS URLs). The not-found page is noindex. Every Open Graph image and
every root path a page links to with href or src exists in the site. No page
loads a resource over http://. The website stylesheet has a visible
:focus-visible style and every website page starts with a skip link. The home
and security pages carry the experimental notice (M7 plan §5.3 and §5.4).
"""

import html
import os
import re
import sys
import xml.etree.ElementTree as ET

SITE = "https://isolyn.dev"
NOINDEX = '<meta name="robots" content="noindex">'
REFRESH = '<meta http-equiv="refresh"'


def find(pattern, text):
    match = re.search(pattern, text, re.S)
    return html.unescape(match.group(1)).strip() if match else None


def address(relative):
    if relative == "index.html":
        return SITE + "/"
    if relative.endswith("/index.html"):
        return SITE + "/" + relative[: -len("index.html")]
    return SITE + "/" + relative


def local(site, url_path):
    path = url_path.split("#")[0].split("?")[0]
    if path.endswith("/"):
        path += "index.html"
    return os.path.join(site, path.lstrip("/"))


def main():
    if len(sys.argv) != 2:
        raise SystemExit(__doc__)
    site = sys.argv[1]
    errors = []
    indexable, redirects, noindex = {}, 0, 0
    titles, descriptions = {}, {}
    for directory, _, files in os.walk(site):
        for name in sorted(files):
            if not name.endswith(".html"):
                continue
            full = os.path.join(directory, name)
            relative = os.path.relpath(full, site).replace(os.sep, "/")
            with open(full, encoding="utf-8") as f:
                text = f.read()
            if REFRESH in text:
                redirects += 1
                if NOINDEX not in text:
                    errors.append(f"{relative}: redirect page without noindex")
                continue
            if relative == "docs/toc.html":
                # mdBook's sidebar frame for readers without JavaScript.
                if NOINDEX not in text:
                    errors.append(f"{relative}: not noindex")
                noindex += 1
                continue
            if not re.search(r'<html lang="en"', text):
                errors.append(f"{relative}: no lang=\"en\" on <html>")
            title = find(r"<title>(.*?)</title>", text)
            description = find(r'<meta name="description" content="(.*?)">', text)
            if not title:
                errors.append(f"{relative}: no title")
            if not description:
                errors.append(f"{relative}: no description")
            for resource in re.findall(r'(?:<script[^>]+src|<img[^>]+src|<link[^>]+href|<iframe[^>]+src|srcset)="(http://[^"]*)"', text):
                errors.append(f"{relative}: loads {resource} over http://")
            if not relative.startswith("docs/") and '<a class="skip-link" href="#main">' not in text:
                errors.append(f"{relative}: no skip link")
            for img in re.findall(r"<img\b[^>]*>", text):
                if " alt=" not in img:
                    errors.append(f"{relative}: image without alt: {img[:80]}")
            for _, path in re.findall(r'(?:href|src)="(/(?!/)([^"]*))"', text):
                if not os.path.exists(local(site, "/" + path)):
                    errors.append(f"{relative}: links to /{path}, which is not in the site")
            if NOINDEX in text:
                noindex += 1
                continue
            if relative in ("404.html", "docs/404.html"):
                errors.append(f"{relative}: not-found page is indexable")
            h1 = len(re.findall(r"<h1[\s>]", text))
            if h1 != 1:
                errors.append(f"{relative}: {h1} <h1> elements")
            canonical = find(r'<link rel="canonical" href="(.*?)">', text)
            own = address(relative)
            if canonical not in (own, SITE + "/docs/" if relative.startswith("docs/") else own):
                errors.append(f"{relative}: canonical {canonical}, expected {own}")
            for prop in ("og:title", "og:description", "og:url", "og:image"):
                if not find(rf'<meta property="{prop}" content="(.*?)">', text):
                    errors.append(f"{relative}: no {prop}")
            if '<meta name="twitter:card" content="summary_large_image">' not in text:
                errors.append(f"{relative}: no twitter:card summary_large_image")
            if '<meta name="robots" content="max-image-preview:large">' not in text:
                errors.append(f"{relative}: no robots max-image-preview:large")
            image = find(r'<meta property="og:image" content="(.*?)">', text) or ""
            if image.startswith(SITE) and not os.path.isfile(local(site, image[len(SITE):])):
                errors.append(f"{relative}: Open Graph image {image} is not in the site")
            if canonical == own:
                indexable[own] = relative
                titles.setdefault(title, []).append(relative)
                descriptions.setdefault(description, []).append(relative)
    for page in ("index.html", "security/index.html"):
        with open(os.path.join(site, page), encoding="utf-8") as f:
            if "experimental pre-release" not in f.read().lower():
                errors.append(f"{page}: no experimental notice")
    with open(os.path.join(site, "assets", "site", "site.css"), encoding="utf-8") as f:
        css = f.read()
    focus = re.search(r":focus-visible\s*\{([^}]*)\}", css)
    if not focus or "outline" not in focus.group(1) or re.search(r"outline:\s*(none|0)\b", focus.group(1)):
        errors.append("assets/site/site.css: no visible :focus-visible outline")

    for value, pages in list(titles.items()) + list(descriptions.items()):
        if len(pages) > 1:
            errors.append(f"pages share a title or description: {', '.join(pages)}: {value[:60]}")

    with open(os.path.join(site, "robots.txt"), encoding="utf-8") as f:
        robots = f.read()
    if "Disallow: /\n" in robots or f"Sitemap: {SITE}/sitemap.xml" not in robots:
        errors.append("robots.txt: must not disallow the site and must name the sitemap")
    tree = ET.parse(os.path.join(site, "sitemap.xml"))
    namespace = "{http://www.sitemaps.org/schemas/sitemap/0.9}"
    urlset = tree.getroot()
    if urlset.tag != namespace + "urlset":
        errors.append("sitemap.xml: root is not a sitemap urlset")
    for url in urlset:
        if url.tag != namespace + "url" or [child.tag for child in url] != [namespace + "loc"]:
            errors.append("sitemap.xml: every entry must be a url with one loc")
    listed = [loc.text for loc in urlset.iter(namespace + "loc")]
    for url in listed:
        if not url.startswith(SITE + "/") or len(url) > 2048:
            errors.append(f"sitemap.xml: {url} is not an absolute https://isolyn.dev URL")
    if len(listed) != len(set(listed)):
        errors.append("sitemap.xml: a URL is listed twice")
    for url in sorted(set(listed) - set(indexable)):
        errors.append(f"sitemap.xml: {url} is not an indexable page at its canonical address")
    for url in sorted(set(indexable) - set(listed)):
        errors.append(f"sitemap.xml: indexable page {url} is missing")

    for error in errors:
        print(f"check-site: {error}", file=sys.stderr)
    if errors:
        sys.exit(1)
    print(f"check-site: {len(indexable)} indexable pages, all in sitemap.xml; "
          f"{noindex} noindex pages; {redirects} redirect pages, all noindex")


if __name__ == "__main__":
    main()
