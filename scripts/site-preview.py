#!/usr/bin/env python3
"""Screenshots, layout checks and an accessibility scan of the built site.

  site-preview.py --chrome CHROME --site SITE_DIR --out OUT_DIR [--axe AXE_JS] [--no-sandbox]

Serves a copy of SITE_DIR on 127.0.0.1 with a small harness page added (the
site itself is not changed) and drives a headless Chrome from the command
line. The harness loads each page in a same-origin iframe of an exact CSS
width, because a headless desktop window cannot be made narrower than the
browser allows. Colour scheme comes from Blink's preferredColorScheme setting
(0 dark, 1 light). The no-JavaScript captures load the page in a sandboxed
iframe without allow-scripts, where scripting is disabled for the page alone.

Writes to OUT_DIR:
  screenshots/NAME.png   the captures listed in CAPTURES
  overflow.tsv           page, width, document width; a row whose document is
                         wider than the viewport is a horizontal overflow
  axe/NAME.json          axe-core results per page and scheme (with --axe)
  axe-summary.tsv        violations by rule, impact and page
  search.tsv             documentation search: query, results, first result
  preview.tsv            each output file and its SHA-256
It exits non-zero when the harness fails, not on findings: findings are
evidence to read and record.
"""

import argparse
import functools
import hashlib
import html
import http.server
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import urllib.parse

HARNESS = r"""<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><title>preview harness</title>
<style>html,body{margin:0;padding:0;background:#777}iframe{border:0;display:block}#out{display:none}</style>
</head><body><iframe id="frame" title="page under test"></iframe><pre id="out"></pre>
<script>
const q = new URLSearchParams(location.search);
const frame = document.getElementById("frame");
const out = document.getElementById("out");
// A sandbox without allow-scripts runs the page with scripting disabled, so
// its <noscript> content shows; allow-same-origin keeps it measurable.
if (q.get("js") === "0") { frame.sandbox = "allow-same-origin"; }
frame.width = q.get("w");
frame.height = q.get("h");
function done(value) { out.textContent = JSON.stringify(value); document.title = "done"; }
function act(doc, win) {
  const what = q.get("act") || "";
  if (what === "focus-skip") { doc.querySelector(".skip-link").focus(); }
  if (what === "docs-nav") { doc.getElementById("mdbook-sidebar-toggle").click(); }
  if (what === "scroll") {
    const el = doc.querySelector(q.get("sel"));
    win.scrollTo(0, el.getBoundingClientRect().top + win.scrollY - 24);
  }
}
frame.addEventListener("load", () => {
  const doc = frame.contentDocument, win = frame.contentWindow;
  setTimeout(() => {
    act(doc, win);
    const mode = q.get("mode");
    if (mode === "measure") {
      done({height: doc.documentElement.scrollHeight, width: doc.documentElement.scrollWidth,
            viewport: doc.documentElement.clientWidth});
    } else if (mode === "search") {
      // mdBook runs the search in ?search= once its index has loaded.
      setTimeout(() => {
        const results = doc.querySelectorAll("#mdbook-searchresults li a");
        done({results: results.length, first: results.length ? results[0].getAttribute("href") : null,
              sidebarLinks: doc.querySelectorAll("#mdbook-sidebar a[href]").length});
      }, 3000);
    } else if (mode === "axe") {
      const s = doc.createElement("script");
      s.src = "/__axe.min.js";
      s.onload = () => win.axe.run(doc, {resultTypes: ["violations", "incomplete"]})
        .then(r => done({url: q.get("u"), violations: r.violations, incomplete: r.incomplete,
                         testEngine: r.testEngine, testEnvironment: r.testEnvironment}))
        .catch(e => done({error: String(e)}));
      doc.head.appendChild(s);
    } else {
      done({});
    }
  }, 400);
});
frame.src = q.get("u");
</script></body></html>
"""

LIGHT, DARK = 1, 0
WEBSITE = ["/", "/architecture/", "/examples/", "/performance/", "/security/", "/faq/", "/404.html"]
DOCS = ["/docs/", "/docs/guide/getting-started.html", "/docs/guide/limitations.html",
        "/docs/performance/benchmarks.html"]
# name, page, width, height (None: the whole page), scheme, scripts, action, selector
CAPTURES = [
    ("home-desktop-light", "/", 1280, 900, LIGHT, True, "", ""),
    ("home-desktop-light-full", "/", 1280, None, LIGHT, True, "", ""),
    ("home-desktop-dark", "/", 1280, 900, DARK, True, "", ""),
    ("home-desktop-dark-full", "/", 1280, None, DARK, True, "", ""),
    ("home-wide-light", "/", 1920, 1080, LIGHT, True, "", ""),
    ("home-tablet-light", "/", 768, 1024, LIGHT, True, "", ""),
    ("home-tablet-light-full", "/", 768, None, LIGHT, True, "", ""),
    ("home-mobile-light", "/", 360, 800, LIGHT, True, "", ""),
    ("home-mobile-light-full", "/", 360, None, LIGHT, True, "", ""),
    ("home-mobile-dark", "/", 360, 800, DARK, True, "", ""),
    ("home-keyboard-focus", "/", 1280, 400, LIGHT, True, "focus-skip", ""),
    ("architecture-diagram-light", "/", 1280, 900, LIGHT, True, "scroll", ".diagram"),
    ("architecture-diagram-dark", "/", 1280, 900, DARK, True, "scroll", ".diagram"),
    ("security-notice-home", "/", 1280, 700, LIGHT, True, "scroll", ".notice"),
    ("architecture-page-full", "/architecture/", 1280, None, LIGHT, True, "", ""),
    ("examples-code", "/examples/", 1280, 900, LIGHT, True, "scroll", "pre"),
    ("examples-page-full", "/examples/", 1280, None, LIGHT, True, "", ""),
    ("performance-page-full", "/performance/", 1280, None, LIGHT, True, "", ""),
    ("performance-page-mobile-full", "/performance/", 360, None, LIGHT, True, "", ""),
    ("security-page-notice", "/security/", 1280, 900, LIGHT, True, "", ""),
    ("security-page-full", "/security/", 1280, None, DARK, True, "", ""),
    ("faq-page-full", "/faq/", 1280, None, LIGHT, True, "", ""),
    ("faq-page-mobile-full", "/faq/", 360, None, DARK, True, "", ""),
    ("not-found", "/404.html", 1280, 700, LIGHT, True, "", ""),
    ("docs-landing-light", "/docs/", 1280, 900, LIGHT, True, "", ""),
    ("docs-landing-dark", "/docs/", 1280, 900, DARK, True, "", ""),
    ("docs-page-light", "/docs/guide/getting-started.html", 1280, 900, LIGHT, True, "", ""),
    ("docs-page-dark", "/docs/guide/getting-started.html", 1280, 900, DARK, True, "", ""),
    ("docs-page-mobile", "/docs/guide/getting-started.html", 360, 800, LIGHT, True, "", ""),
    ("docs-mobile-navigation", "/docs/guide/getting-started.html", 360, 800, LIGHT, True, "docs-nav", ""),
    ("docs-page-no-javascript", "/docs/guide/getting-started.html", 1280, 900, LIGHT, False, "", ""),
    ("home-mobile-no-javascript", "/", 360, 800, LIGHT, False, "", ""),
    ("legacy-redirect-no-javascript", "/GVISOR.html", 1280, 400, LIGHT, False, "", ""),
]
WIDTHS = [360, 768, 1280, 1920]
SEARCHES = ["gvisor", "cleanup_failed", "quarantine", "getting started", "threat model"]
MAX_HEIGHT = 16000


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def serve(directory):
    handler = functools.partial(Quiet, directory=directory)
    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return server, f"http://127.0.0.1:{server.server_address[1]}"


class Chrome:
    def __init__(self, binary, base, sandbox):
        self.binary, self.base, self.sandbox = binary, base, sandbox

    def flags(self, width, height, scheme):
        flags = ["--headless", "--disable-gpu", "--hide-scrollbars", "--no-first-run",
                 "--disable-extensions", "--mute-audio", f"--window-size={width},{height}",
                 f"--blink-settings=preferredColorScheme={scheme}", "--virtual-time-budget=20000"]
        if not self.sandbox:
            flags.append("--no-sandbox")
        return flags

    def harness(self, **params):
        return f"{self.base}/__preview.html?" + urllib.parse.urlencode(params)

    def run(self, args):
        return subprocess.run([self.binary, *args], capture_output=True, text=True, timeout=180)

    def evaluate(self, page, width, height, scheme, scripts=True, mode="measure", act="", sel=""):
        url = self.harness(u=page, w=width, h=height, mode=mode, act=act, sel=sel, js="1" if scripts else "0")
        result = self.run(self.flags(width, height, scheme) + ["--dump-dom", url])
        start = result.stdout.find('<pre id="out">')
        end = result.stdout.find("</pre>", start)
        if start < 0 or end < 0:
            raise SystemExit(f"site-preview: no result for {page} ({mode}): {result.stderr[-500:]}")
        text = html.unescape(result.stdout[start + len('<pre id="out">'):end])
        if not text:
            raise SystemExit(f"site-preview: the harness did not finish for {page} ({mode})")
        return json.loads(text)

    def screenshot(self, path, page, width, height, scheme, scripts, act, sel):
        target = self.harness(u=page, w=width, h=height, mode="show", act=act, sel=sel, js="1" if scripts else "0")
        args = self.flags(width, height, scheme) + [f"--screenshot={path}", target]
        result = self.run(args)
        if not os.path.isfile(path):
            raise SystemExit(f"site-preview: no screenshot {path}: {result.stderr[-500:]}")


def sha256(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--chrome", required=True)
    parser.add_argument("--site", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--axe")
    parser.add_argument("--no-sandbox", action="store_true")
    options = parser.parse_args()

    root = tempfile.mkdtemp(prefix="site-preview-")
    served = os.path.join(root, "site")
    shutil.copytree(options.site, served)
    with open(os.path.join(served, "__preview.html"), "w", encoding="utf-8") as f:
        f.write(HARNESS)
    if options.axe:
        shutil.copyfile(options.axe, os.path.join(served, "__axe.min.js"))
    server, base = serve(served)
    chrome = Chrome(options.chrome, base, not options.no_sandbox)
    out = options.out
    shots = os.path.join(out, "screenshots")
    os.makedirs(shots, exist_ok=True)

    version = chrome.run(["--version"]).stdout.strip()
    print(f"site-preview: {version}")

    with open(os.path.join(out, "overflow.tsv"), "w", encoding="utf-8") as f:
        f.write("page\twidth\tdocument_width\toverflow\n")
        overflowing = 0
        for page in WEBSITE + DOCS:
            for width in WIDTHS:
                m = chrome.evaluate(page, width, 900, LIGHT)
                over = m["width"] > m["viewport"]
                overflowing += over
                f.write(f"{page}\t{width}\t{m['width']}\t{'yes' if over else 'no'}\n")
    print(f"site-preview: horizontal overflow on {overflowing} of {len(WEBSITE + DOCS) * len(WIDTHS)} page widths")

    with open(os.path.join(out, "search.tsv"), "w", encoding="utf-8") as f:
        f.write("query\tresults\tfirst_result\tsidebar_links\n")
        empty = 0
        for query in SEARCHES:
            r = chrome.evaluate(f"/docs/?search={query}", 1280, 900, LIGHT, mode="search")
            empty += r["results"] == 0
            f.write(f"{query}\t{r['results']}\t{r['first']}\t{r['sidebarLinks']}\n")
    print(f"site-preview: documentation search: {len(SEARCHES) - empty} of {len(SEARCHES)} queries found results")

    for name, page, width, height, scheme, scripts, act, sel in CAPTURES:
        if height is None:
            height = min(chrome.evaluate(page, width, 900, scheme, scripts)["height"], MAX_HEIGHT)
        chrome.screenshot(os.path.join(shots, name + ".png"), page, width, height, scheme, scripts, act, sel)
    print(f"site-preview: {len(CAPTURES)} screenshots")

    if options.axe:
        os.makedirs(os.path.join(out, "axe"), exist_ok=True)
        rows = []
        for page in WEBSITE + DOCS:
            for scheme_name, scheme in (("light", LIGHT), ("dark", DARK)):
                result = chrome.evaluate(page, 1280, 900, scheme, mode="axe")
                if "error" in result:
                    raise SystemExit(f"site-preview: axe failed on {page}: {result['error']}")
                slug = page.strip("/").replace("/", "_").replace(".html", "") or "home"
                with open(os.path.join(out, "axe", f"{slug}-{scheme_name}.json"), "w", encoding="utf-8") as f:
                    json.dump(result, f, indent=1, sort_keys=True)
                for v in result["violations"]:
                    rows.append((page, scheme_name, v["id"], v["impact"] or "", len(v["nodes"])))
        with open(os.path.join(out, "axe-summary.tsv"), "w", encoding="utf-8") as f:
            f.write(f"# axe-core {result['testEngine']['version']}; {version}\n")
            f.write("page\tscheme\trule\timpact\tnodes\n")
            for row in rows:
                f.write("\t".join(map(str, row)) + "\n")
        print(f"site-preview: axe-core {result['testEngine']['version']}: {len(rows)} rule violations "
              f"over {len(WEBSITE + DOCS) * 2} page scans")

    server.shutdown()
    with open(os.path.join(out, "preview.tsv"), "w", encoding="utf-8") as f:
        f.write(f"# {version}\n")
        for directory, _, files in sorted(os.walk(out)):
            for name in sorted(files):
                path = os.path.join(directory, name)
                if name != "preview.tsv":
                    f.write(f"{os.path.relpath(path, out)}\t{sha256(path)}\n")
    shutil.rmtree(root)


if __name__ == "__main__":
    main()
