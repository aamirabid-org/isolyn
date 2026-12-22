#!/usr/bin/env python3
"""Assemble the isolyn.dev site: the website at /, the documentation at /docs/.

  build-site.py BOOK_DIR OUT_DIR

BOOK_DIR is the mdBook output of scripts/build-docs-site.py. OUT_DIR is created
fresh and is what GitHub Pages serves:

  /                  the hand-written pages in website/, with the shared
                     header, footer and head metadata filled in
  /docs/             the book, with a canonical URL, a description and Open
                     Graph metadata added to each page, and the book title
                     linked to the home page
  old URLs           what docs/records/m7/URL_MIGRATION.tsv says: a redirect
                     page for each old page, the same bytes for each old file;
                     a generated file keeps its old URL only with its old bytes
  /sitemap.xml       every indexable page, at its canonical URL
  /robots.txt        allows everything and names the sitemap
  /favicon.ico       the brand favicon

Nothing here fetches from the network, and the output depends only on the
inputs, so a rebuild of the same commit gives the same files.
"""

import hashlib
import html
import os
import re
import shutil
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), ".."))
WEBSITE = os.path.join(ROOT, "website")
MIGRATION = os.path.join(ROOT, "docs", "records", "m7", "URL_MIGRATION.tsv")
INVENTORY = os.path.join(ROOT, "docs", "records", "m7", "L2_URL_INVENTORY.txt")
SITE = "https://isolyn.dev"
IMAGE = SITE + "/docs/assets/brand/social-preview.png"
IMAGE_ALT = "Isolyn logo and the tagline One interface. Multiple runtimes."
# Lets search engines show a large image preview of an indexable page
# (Google Search Central, robots meta tag max-image-preview).
PREVIEW = '<meta name="robots" content="max-image-preview:large">'
# mdBook pages that are not documents in their own right. toc.html, the
# sidebar frame for readers without JavaScript, is already noindex and is
# left as mdBook writes it.
DOCS_HOME_TITLE = "Isolyn documentation"
NOINDEX_DOCS = {"print.html", "404.html"}
FRAME = "toc.html"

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


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


def attribute(value):
    return html.escape(value, quote=True)


def social(title, description, url):
    """Open Graph and card metadata for one page."""
    return "\n".join([
        '<meta property="og:type" content="website">',
        '<meta property="og:site_name" content="Isolyn">',
        f'<meta property="og:title" content="{attribute(title)}">',
        f'<meta property="og:description" content="{attribute(description)}">',
        f'<meta property="og:url" content="{attribute(url)}">',
        f'<meta property="og:image" content="{IMAGE}">',
        '<meta property="og:image:width" content="1280">',
        '<meta property="og:image:height" content="640">',
        f'<meta property="og:image:alt" content="{attribute(IMAGE_ALT)}">',
        '<meta name="twitter:card" content="summary_large_image">',
    ])


def head_value(text, pattern, what, page):
    match = re.search(pattern, text, re.S)
    if not match:
        raise SystemExit(f"build-site: {page} has no {what}")
    return html.unescape(match.group(1)).strip()


def website_pages(out):
    """Copies website/ to the root and fills in the shared parts."""
    header = read(os.path.join(WEBSITE, "_partials", "header.html"))
    footer = read(os.path.join(WEBSITE, "_partials", "footer.html"))
    pages = []
    for directory, dirs, files in os.walk(WEBSITE):
        dirs[:] = sorted(d for d in dirs if not d.startswith("_"))
        for name in sorted(files):
            source = os.path.join(directory, name)
            relative = os.path.relpath(source, WEBSITE)
            target = os.path.join(out, relative)
            if not name.endswith(".html"):
                os.makedirs(os.path.dirname(target), exist_ok=True)
                shutil.copyfile(source, target)
                continue
            text = read(source)
            title = head_value(text, r"<title>(.*?)</title>", "title", relative)
            description = head_value(text, r'<meta name="description" content="(.*?)">', "description", relative)
            noindex = 'name="robots" content="noindex"' in text
            url = None if noindex else head_value(text, r'<link rel="canonical" href="(.*?)">', "canonical link", relative)
            path = "/" + relative[: -len("index.html")] if relative.endswith("index.html") else "/" + relative
            if url is not None and url != SITE + path:
                raise SystemExit(f"build-site: {relative}: canonical {url}, expected {SITE + path}")
            head = "\n".join([
                '<meta name="theme-color" content="#0f172a">',
                '<link rel="icon" href="/docs/theme/favicon.svg" type="image/svg+xml">',
                '<link rel="icon" href="/favicon.ico" sizes="16x16 32x32 48x48 64x64">',
                '<link rel="apple-touch-icon" href="/docs/assets/brand/icon-light.png">',
                '<link rel="stylesheet" href="/assets/site/site.css">',
                social(title, description, url or SITE + path),
            ] + ([] if noindex else [PREVIEW]))
            nav = header
            current = f'<a href="{path}">'
            if path != "/404.html":
                if current not in nav:
                    raise SystemExit(f"build-site: {relative} is not in the navigation")
                nav = nav.replace(current, f'<a href="{path}" aria-current="page">', 1)
            for marker, part in (("<!--#head-->", head), ("<!--#header-->", nav), ("<!--#footer-->", footer)):
                if text.count(marker) != 1:
                    raise SystemExit(f"build-site: {relative} needs exactly one {marker}")
                text = text.replace(marker, part)
            write(target, text)
            if not noindex:
                pages.append(url)
    return pages


def first_paragraph(text):
    main = re.search(r"<main>(.*?)</main>", text, re.S)
    for paragraph in re.findall(r"<p>(.*?)</p>", main.group(1) if main else "", re.S):
        plain = " ".join(html.unescape(re.sub(r"<[^>]+>", "", paragraph)).split())
        if len(plain) >= 40:
            return plain if len(plain) <= 160 else plain[:157].rsplit(" ", 1)[0] + "…"
    return ""


def docs_pages(book, out):
    """Copies the book to /docs/ and adds page metadata."""
    docs = os.path.join(out, "docs")
    shutil.copytree(book, docs)
    # mdBook also writes the first chapter as index.html; both copies name
    # /docs/ as their canonical URL and only /docs/ is in the sitemap.
    home = re.search(r"<main>(.*?)</main>", read(os.path.join(docs, "index.html")), re.S).group(1)
    pages = []
    for directory, _, files in os.walk(docs):
        for name in sorted(files):
            if not name.endswith(".html"):
                continue
            full = os.path.join(directory, name)
            relative = os.path.relpath(full, docs).replace(os.sep, "/")
            if relative == FRAME:
                continue
            text = read(full)
            if '<meta http-equiv="refresh"' in text:
                raise SystemExit(f"build-site: the book contains a redirect page, {relative}")
            title = head_value(text, r"<title>(.*?)</title>", "title", relative)
            main = re.search(r"<main>(.*?)</main>", text, re.S)
            first = relative == "index.html" or (main is not None and main.group(1) == home)
            url = f"{SITE}/docs/" + ("" if first else relative)
            if first:
                # mdBook titles the first chapter "Isolyn - Isolyn".
                old_title = f"<title>{html.escape(title, quote=False)}</title>"
                if old_title not in text:
                    raise SystemExit(f"build-site: docs/{relative}: cannot find {old_title}")
                text = text.replace(old_title, f"<title>{DOCS_HOME_TITLE}</title>", 1)
                title = DOCS_HOME_TITLE
            # A page may set its description in a Markdown comment,
            # <!-- description: ... -->, when its first paragraph is a poor summary.
            stated = re.search(r"<!-- description: (.*?) -->", main.group(1) if main else "", re.S)
            description = (" ".join(stated.group(1).split()) if stated else first_paragraph(text)) or f"{title}: Isolyn documentation."
            if '<meta name="description" content="">' not in text:
                raise SystemExit(f"build-site: docs/{relative}: unexpected description markup")
            text = text.replace('<meta name="description" content="">',
                                f'<meta name="description" content="{attribute(description)}">', 1)
            extra = social(title, description, url)
            if relative in NOINDEX_DOCS:
                extra = '<meta name="robots" content="noindex">\n' + extra
            else:
                extra = f'<link rel="canonical" href="{url}">\n{PREVIEW}\n' + extra
                if url not in pages:
                    pages.append(url)
            text = text.replace("<!-- Custom HTML head -->", "<!-- Custom HTML head -->\n" + extra, 1)
            # Accessibility fixes to mdBook's page frame (axe-core findings,
            # M7 L2): the sidebar toggle is a <label> that mdBook's script
            # drives as a button and gives aria-expanded and aria-label, which
            # need a button role; the menu bar becomes the banner landmark; and
            # code blocks and tables, which scroll sideways, can take keyboard
            # focus.
            for old, new in (('<label id="mdbook-sidebar-toggle" class="icon-button"',
                              '<label id="mdbook-sidebar-toggle" role="button" class="icon-button"'),
                             ('<div id="mdbook-menu-bar" class="menu-bar sticky">',
                              '<div id="mdbook-menu-bar" class="menu-bar sticky" role="banner">')):
                if text.count(old) != 1:
                    raise SystemExit(f"build-site: docs/{relative}: expected one {old}")
                text = text.replace(old, new)
            # mdBook's sidebar toggle cannot take keyboard focus, and below
            # 1080 px the sidebar starts closed. The first tab stop of every
            # page is a link to the documentation index, which lists every
            # page, so keyboard users can reach all pages without the sidebar.
            if text.count("<body>") != 1:
                raise SystemExit(f"build-site: docs/{relative}: expected one <body>")
            text = text.replace("<body>", '<body>\n<nav aria-label="Documentation index link">'
                                          '<a class="isolyn-skip" href="/docs/README.html">'
                                          "Skip to the documentation index (every page)</a></nav>")
            text = text.replace("<pre><code", '<pre><code tabindex="0"')
            text = text.replace('<div class="table-wrapper">', '<div class="table-wrapper" tabindex="0">')
            # One h1 per page: the book title in the menu bar becomes a link home.
            text, count = re.subn(r'<h1 class="menu-title">(.*?)</h1>',
                                  r'<p class="menu-title"><a href="/">\1</a></p>', text, count=1)
            if count != 1:
                raise SystemExit(f"build-site: docs/{relative}: no menu title")
            write(full, text)
    return pages


def served_before():
    """SHA-256 of each file served before L2, from L2_URL_INVENTORY.txt."""
    digests = {}
    for line in read(INVENTORY).splitlines():
        if line.startswith("/"):
            fields = line.split("\t")
            digests[fields[0]] = fields[3]
    return digests


def sha256(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def migrate(out):
    """Redirect pages and kept files at the old URLs."""
    before = served_before()
    counts = {"landing": 0, "redirect": 0, "copy": 0, "kept": 0, "exempt": 0, "hashed": 0, "generated": 0}
    for line in read(MIGRATION).splitlines():
        if line.startswith(("#", "old_url\t")):
            continue
        old, action, new = line.split("\t")[:3]
        target = os.path.join(out, old.lstrip("/"))
        if action == "exempt":
            counts[action] += 1
            continue
        if action == "landing":
            page = new.lstrip("/") + ("index.html" if new.endswith("/") else "")
            if not os.path.isfile(os.path.join(out, page)):
                raise SystemExit(f"build-site: {old} should be the website page {new}, which is missing")
            counts[action] += 1
            continue
        if os.path.exists(target):
            raise SystemExit(f"build-site: {old} would replace a website file")
        if action == "copy":
            source = os.path.join(ROOT, "docs", old.lstrip("/"))
        elif action == "kept":
            source = os.path.join(WEBSITE, "_legacy", old.lstrip("/"))
            if sha256(source) != before.get(old):
                raise SystemExit(f"build-site: website/_legacy{old} is not the file served before L2")
        elif action in ("hashed", "generated"):
            source = os.path.join(out, new.lstrip("/"))
            # An old name keeps its exact old bytes or nothing.
            if not os.path.isfile(source) or sha256(source) != before.get(old):
                raise SystemExit(f"build-site: {old} would change or disappear, and it is not an approved exemption")
        else:
            source = None
        if source is not None:
            os.makedirs(os.path.dirname(target), exist_ok=True)
            shutil.copyfile(source, target)
            counts[action] += 1
            continue
        if action != "redirect":
            raise SystemExit(f"build-site: {old}: unknown action {action}")
        page = os.path.join(out, new.lstrip("/"))
        if not os.path.isfile(page):
            raise SystemExit(f"build-site: {old} would redirect to {new}, which is missing")
        found = re.search(r"<title>(.*?)</title>", read(page), re.S)
        # toc.html, the sidebar frame, has no title of its own.
        title = re.sub(r" - Isolyn$", "", html.unescape(found.group(1).strip())) if found else "Isolyn documentation contents"
        write(target, REDIRECT.format(title=html.escape(title), canonical=SITE + new, target=html.escape(new)))
        counts[action] += 1
    return counts


def main():
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    book, out = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
    if os.path.exists(out):
        shutil.rmtree(out)
    os.makedirs(out)
    site_pages = website_pages(out)
    doc_pages = docs_pages(book, out)
    counts = migrate(out)
    shutil.copyfile(os.path.join(ROOT, "docs", "assets", "brand", "favicon.ico"), os.path.join(out, "favicon.ico"))
    urls = site_pages + sorted(doc_pages)
    write(os.path.join(out, "sitemap.xml"),
          '<?xml version="1.0" encoding="UTF-8"?>\n'
          '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
          + "".join(f"  <url><loc>{html.escape(url)}</loc></url>\n" for url in urls)
          + "</urlset>\n")
    write(os.path.join(out, "robots.txt"), f"User-agent: *\nAllow: /\n\nSitemap: {SITE}/sitemap.xml\n")
    print(f"build-site: {len(site_pages)} website pages, {len(doc_pages)} documentation pages in the sitemap; "
          f"old URLs: {counts['redirect']} redirect pages, {counts['landing']} website pages, "
          f"{counts['copy']} documentation files, {counts['kept']} kept old files, {counts['hashed']} hashed and {counts['generated']} generated "
          f"build files kept, {counts['exempt']} exempt")


if __name__ == "__main__":
    main()
