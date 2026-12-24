#!/usr/bin/env python3
"""Check the built website: the HTML, the meta tags, the structured data, the links, the
generated files, the colour contrast and the size budgets.

Standard library only. It reuses the style rules and the link allow-list of check-docs.py.
Prints `path: message` for each problem and exits 1 when there are any.

Usage: check-site.py [DIST]    (default: target/site-out/dist, or $CARGO_TARGET_DIR/site-out/dist)
"""
import gzip
import importlib.util
import json
import os
import re
import struct
import sys
import xml.etree.ElementTree as ET
from html.parser import HTMLParser
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent

_spec = importlib.util.spec_from_file_location("check_docs", HERE / "check-docs.py")
docs = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(docs)

BASE_URL = "https://ui.tokito.dev"
EXTRA_ALLOWED = [BASE_URL, "https://spdx.org/licenses/MIT.html", "https://tokito.dev/tokito-mark.svg"]

# The wasm file's gzip size, in bytes, may not exceed this. It is the real app's measured size
# (3,300,283 with opt-level "z" and wasm-opt -Oz; 3,476,263 with "s", measured before the list row
# and presence components) rounded up to the next 100,000, and never above the hard cap.
WASM_GZIP_BUDGET = 3_400_000
WASM_GZIP_CAP = 3_500_000
BUDGETS = {
    "js_glue": 100_000,
    "boot_js": 8_000,
    "css": 30_000,
    "index_html": 120_000,
    "og_png": 200_000,
    "eager_images": 300_000,
}

SKIP_TEXT = {"pre", "code", "script", "style"}
HEADINGS = {"h1": 1, "h2": 2, "h3": 3, "h4": 4, "h5": 5, "h6": 6}
FOCUSABLE = {"a", "button", "input", "select", "textarea"}
VOID = {"meta", "link", "img", "br", "hr", "input", "source", "area", "base", "col", "embed", "wbr"}
OG_TAGS = [
    "og:type", "og:site_name", "og:title", "og:description", "og:url", "og:image",
    "og:image:width", "og:image:height", "og:image:alt", "og:locale",
]
TWITTER_TAGS = ["twitter:card", "twitter:title", "twitter:description", "twitter:image", "twitter:image:alt"]
LD_TYPES = {"Organization", "WebSite", "WebPage", "SoftwareSourceCode", "FAQPage"}
TEXT_EXTENSIONS = (".wasm", ".js", ".css", ".html", ".md", ".txt", ".xml", ".json", ".ttf")


class Page(HTMLParser):
    """The parts of an HTML file the checks look at."""

    def __init__(self, text):
        super().__init__(convert_charrefs=True)
        self.tags = []  # (tag, attrs dict, line)
        self.text = []  # (visible text, line)
        self.headings = []  # (level, id, text, line)
        self.faq = []  # (question, answer)
        self.stack = []
        self._heading = None
        self._faq_question = None
        self._p = None
        self.ld = []
        self._script = None
        self.title = ""
        self._in_title = False
        self.feed(text)

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        self.tags.append((tag, attrs, self.getpos()[0]))
        if tag == "title":
            self._in_title = True
        if tag == "script" and attrs.get("type") == "application/ld+json":
            self._script = []
        if tag in HEADINGS:
            self._heading = [HEADINGS[tag], attrs.get("id"), "", self.getpos()[0]]
        if tag == "p" and self._faq_question is not None:
            self._p = []
        if tag not in VOID:
            self.stack.append(tag)

    def handle_endtag(self, tag):
        if tag == "title":
            self._in_title = False
        if tag == "script" and self._script is not None:
            self.ld.append("".join(self._script))
            self._script = None
        if tag in HEADINGS and self._heading is not None:
            level, hid, text, line = self._heading
            self.headings.append((level, hid, text.strip(), line))
            if level == 3 and hid and hid.startswith("faq-"):
                self._faq_question = text.strip()
            elif level <= 3:
                self._faq_question = None
            self._heading = None
        if tag == "p" and self._p is not None:
            self.faq.append((self._faq_question, "".join(self._p).strip()))
            self._faq_question = None
            self._p = None
        while self.stack and self.stack.pop() != tag:
            pass

    def handle_data(self, data):
        if self._in_title:
            self.title += data
        if self._script is not None:
            self._script.append(data)
            return
        if self._heading is not None:
            self._heading[2] += data
        if self._p is not None:
            self._p.append(data)
        if not data.strip() or any(t in SKIP_TEXT for t in self.stack):
            return
        self.text.append((data, self.getpos()[0]))

    def meta(self, key):
        for tag, attrs, _ in self.tags:
            if tag == "meta" and key in (attrs.get("name"), attrs.get("property")):
                return attrs.get("content")
        return None

    def ids(self):
        return [attrs["id"] for _, attrs, _ in self.tags if "id" in attrs]


def read(dist, name):
    return (dist / name).read_text(encoding="utf-8")


def strip_inline_code(text):
    return re.sub(r"`[^`]*`", "", text)


def style_problems(label, text, naming=True):
    """The style rules of check-docs.py on one piece of prose."""
    out = []
    for number, line in enumerate(text.splitlines(), 1):
        if docs.BANNED_RE.search(line):
            out.append(f"{label}:{number}: banned word `{docs.BANNED_RE.search(line).group(0)}`")
        if docs.DASH_RE.search(line):
            out.append(f"{label}:{number}: em or en dash")
        if docs.EXCLAIM_RE.search(line):
            out.append(f"{label}:{number}: exclamation mark")
        if docs.EMOJI_RE.search(line):
            out.append(f"{label}:{number}: emoji")
        if docs.MARKER_RE.search(line):
            out.append(f"{label}:{number}: TODO-style marker")
        if naming and docs.NAMING_RE.search(docs.strip_targets(line)):
            out.append(f"{label}:{number}: write TokitoUI in prose; tokito_ui is for code")
        for pattern, message in docs.LEAKS:
            if re.search(pattern, line):
                out.append(f"{label}:{number}: {message}")
    return out


def check_style(dist, root):
    out = []
    for name in ("index.html", "404.html"):
        if (dist / name).exists():
            page = Page(read(dist, name))
            text = "\n".join(t for t, _ in page.text)
            # Meta text reads like prose too.
            for key in ("description", "og:title", "og:description", "og:image:alt"):
                text += "\n" + (page.meta(key) or "")
            out += style_problems(name, text)
    for name in ("index.md", "llms.txt"):
        if (dist / name).exists():
            text = re.sub(r"^```.*?^```", "", read(dist, name), flags=re.S | re.M)
            out += style_problems(name, strip_inline_code(text))
    # llms-full.txt carries the README and the blocks guide, which check-docs.py already covers.
    sources = [root / "site/src/content.rs", *sorted((root / "site/src/content").glob("*.rs"))]
    for path in sources:
        if path.name == "code.rs" or not path.exists():
            continue
        source = path.read_text(encoding="utf-8")
        for match in re.finditer(r'r#*"(.*?)"#*|"((?:[^"\\]|\\.)*)"', source, flags=re.S):
            literal = match.group(1) if match.group(1) is not None else match.group(2)
            line = source.count("\n", 0, match.start()) + 1
            for problem in style_problems(f"{path.relative_to(root)}", strip_inline_code(literal), naming=True):
                out.append(re.sub(r":\d+:", f":{line}:", problem, count=1))
    return out


def check_structure(dist, name):
    page = Page(read(dist, name))
    out = []
    html = [a for t, a, _ in page.tags if t == "html"]
    if not html or not html[0].get("lang"):
        out.append(f"{name}: <html> has no lang")
    h1 = [h for h in page.headings if h[0] == 1]
    if len(h1) != 1:
        out.append(f"{name}: expected exactly one h1, found {len(h1)}")
    previous = 0
    for level, _, text, line in page.headings:
        if level > previous + 1:
            out.append(f"{name}:{line}: heading level skipped before `{text}`")
        previous = level
    tags = {t for t, _, _ in page.tags}
    for required in ("header", "footer"):
        if required not in tags:
            out.append(f"{name}: no <{required}>")
    if not any(t == "nav" and a.get("aria-label") for t, a, _ in page.tags):
        out.append(f"{name}: no <nav aria-label>")
    if not any(t == "main" and a.get("id") == "main" for t, a, _ in page.tags):
        out.append(f"{name}: no <main id=main>")
    first = next(
        ((t, a) for t, a, _ in page.tags
         if (t in FOCUSABLE and "hidden" not in a and (t != "a" or "href" in a)) or a.get("tabindex", "-1") not in ("-1",)),
        None,
    )
    if not first or first[0] != "a" or "skip" not in first[1].get("class", "") or first[1].get("href") != "#main":
        out.append(f"{name}: the first focusable element is not the skip link to #main")
    for tag, attrs, line in page.tags:
        if tag == "img":
            for attr in ("alt", "width", "height"):
                if attr not in attrs:
                    out.append(f"{name}:{line}: <img> has no {attr}")
    picture_sources = []
    for tag, attrs, _ in page.tags:
        if tag == "picture":
            picture_sources.append([])
        elif tag == "source" and picture_sources:
            picture_sources[-1].append(attrs.get("media", ""))
    for sources in picture_sources:
        if not any("prefers-color-scheme: dark" in m for m in sources):
            out.append(f"{name}: a <picture> has no dark <source>")
    tables = sum(1 for t, _, _ in page.tags if t == "table")
    captions = sum(1 for t, _, _ in page.tags if t == "caption")
    if tables != captions:
        out.append(f"{name}: every table needs a caption")
    for tag, attrs, line in page.tags:
        if tag == "th" and "scope" not in attrs:
            out.append(f"{name}:{line}: <th> has no scope")
    for tag, attrs, line in page.tags:
        # The server sends `style-src 'self'; script-src 'self'`, which refuse all of these.
        if "style" in attrs or tag == "style":
            out.append(f"{name}:{line}: inline style is not allowed by the content security policy")
        if tag == "script" and "src" not in attrs and attrs.get("type") != "application/ld+json":
            out.append(f"{name}:{line}: an inline script is not allowed by the content security policy")
        for attr in attrs:
            if attr.startswith("on"):
                out.append(f"{name}:{line}: the `{attr}` handler is not allowed by the content security policy")
    ids = page.ids()
    for dup in sorted({i for i in ids if ids.count(i) > 1}):
        out.append(f"{name}: id `{dup}` is used more than once")
    for tag, attrs, line in page.tags:
        href = attrs.get("href", "")
        if tag == "a" and href.startswith("#") and len(href) > 1 and href[1:] not in ids:
            out.append(f"{name}:{line}: {href} points at no id")
        label = attrs.get("aria-labelledby")
        if label and label not in ids:
            out.append(f"{name}:{line}: aria-labelledby `{label}` points at no id")
    return out


def check_meta(dist):
    page = Page(read(dist, "index.html"))
    out = []
    title = page.title.strip()
    if not title or len(title) > 60:
        out.append(f"index.html: the title must be 1 to 60 characters, it has {len(title)}")
    description = page.meta("description") or ""
    if not 120 <= len(description) <= 160:
        out.append(f"index.html: the description must be 120 to 160 characters, it has {len(description)}")
    canonical = [a.get("href") for t, a, _ in page.tags if t == "link" and a.get("rel") == "canonical"]
    if canonical != [BASE_URL + "/"]:
        out.append(f"index.html: the canonical link must be {BASE_URL}/, found {canonical}")
    for key in OG_TAGS + TWITTER_TAGS:
        if not page.meta(key):
            out.append(f"index.html: missing meta {key}")
    og = dist / "og.png"
    if not og.exists():
        out.append("og.png: missing")
    else:
        data = og.read_bytes()
        if data[:8] != b"\x89PNG\r\n\x1a\n" or data[12:16] != b"IHDR":
            out.append("og.png: not a PNG")
        elif struct.unpack(">II", data[16:24]) != (1200, 630):
            out.append(f"og.png: must be 1200 by 630, it is {struct.unpack('>II', data[16:24])}")
    if len(page.ld) != 1:
        out.append(f"index.html: expected one JSON-LD script, found {len(page.ld)}")
        return out
    try:
        graph = json.loads(page.ld[0])["@graph"]
    except (ValueError, KeyError) as error:
        return out + [f"index.html: the JSON-LD does not parse: {error}"]
    types = {node.get("@type") for node in graph}
    if types != LD_TYPES:
        out.append(f"index.html: the JSON-LD types are {sorted(map(str, types))}, expected {sorted(LD_TYPES)}")
    faq = next((n for n in graph if n.get("@type") == "FAQPage"), {})
    ld_pairs = [(q.get("name"), q.get("acceptedAnswer", {}).get("text")) for q in faq.get("mainEntity", [])]
    if ld_pairs != page.faq or not ld_pairs:
        out.append("index.html: the JSON-LD questions and answers differ from the visible FAQ")
    return out


def is_allowed(url):
    for allowed in docs.ALLOWED + EXTRA_ALLOWED:
        base = allowed.rstrip("/")
        if url == base or (url.startswith(base) and url[len(base)] in "/#?"):
            return True
    return False


def same_origin(url):
    return not re.match(r"^(?:[a-z][a-z0-9+.-]*:|//)", url) or url.startswith(BASE_URL + "/")


def check_links(dist, name):
    page = Page(read(dist, name))
    out = []
    for tag, attrs, line in page.tags:
        href = attrs.get("href")
        if tag == "a" and href and re.match(r"^https?://", href) and not is_allowed(href):
            out.append(f"{name}:{line}: {href} is not on the allow-list")
        if tag == "a" and href and href.startswith("mailto:") and href != docs.ALLOWED_MAILTO:
            out.append(f"{name}:{line}: {href} is not on the allow-list")
        if tag == "script" and attrs.get("src") and not same_origin(attrs["src"]):
            out.append(f"{name}:{line}: script {attrs['src']} is not same-origin")
        if tag == "link" and attrs.get("rel") in ("stylesheet", "icon", "apple-touch-icon") and not same_origin(href or ""):
            out.append(f"{name}:{line}: link {href} is not same-origin")
        if tag == "img" and not same_origin(attrs.get("src", "")):
            out.append(f"{name}:{line}: image {attrs.get('src')} is not same-origin")
        if tag == "source":
            for part in attrs.get("srcset", "").split(","):
                url = part.strip().split(" ")[0]
                if url and not same_origin(url):
                    out.append(f"{name}:{line}: source {url} is not same-origin")
    return out


def check_library_refs(dist, root=ROOT):
    """While the library has no release tag, LIB_REF is `master`, and no page or generated file may
    link to a tag or tell a reader to depend on one."""
    config = Path(root) / "site/src/config.rs"
    found = re.search(r'pub const LIB_REF: &str = "([^"]*)";', config.read_text()) if config.exists() else None
    if not found or found.group(1) != "master":
        return []
    out = []
    pattern = re.compile(r'github\.com/TokitoAI/ui/(?:blob|tree)/v\d|\btag\s*=\s*"')
    for path in sorted(dist.rglob("*")):
        if path.is_file() and path.suffix in (".html", ".md", ".txt", ".xml", ".json"):
            for number, line in enumerate(path.read_text().splitlines(), 1):
                if pattern.search(line):
                    out.append(f"{path.relative_to(dist)}:{number}: names a library tag, but LIB_REF is master")
    return out


def check_tree(dist):
    """The deploy host refuses an archive with anything but plain files and directories."""
    out = []
    for path in sorted(dist.rglob("*")):
        if path.is_symlink() or not (path.is_file() or path.is_dir()):
            out.append(f"{path.relative_to(dist)}: is a symlink or special file; dist holds plain files only")
    return out


def check_artefacts(dist):
    out = []
    llms = read(dist, "llms.txt") if (dist / "llms.txt").exists() else ""
    lines = [l for l in llms.splitlines() if l.strip()]
    if not lines or not re.match(r"^# \S", lines[0]):
        out.append("llms.txt: must start with an H1")
    elif len(lines) < 2 or not lines[1].startswith("> "):
        out.append("llms.txt: the H1 must be followed by a blockquote")
    section = False
    for number, line in enumerate(llms.splitlines(), 1):
        if line.startswith("## "):
            section = True
        elif section and line.startswith("- ") and not re.match(r"^- \[[^\]]+\]\(https?://[^)\s]+\)(: .+)?$", line):
            out.append(f"llms.txt:{number}: list items must be links with notes")
    if not section:
        out.append("llms.txt: no H2 section")
    try:
        ET.fromstring(read(dist, "sitemap.xml"))
    except (ET.ParseError, FileNotFoundError) as error:
        out.append(f"sitemap.xml: {error}")
    robots = read(dist, "robots.txt") if (dist / "robots.txt").exists() else ""
    if not re.search(r"^Sitemap: https?://\S+$", robots, flags=re.M):
        out.append("robots.txt: no Sitemap line")
    assets = sorted(p.name for p in (dist / "assets").glob("*") if not p.name.endswith(".gz")) if (dist / "assets").exists() else []
    referring = ""
    for path in dist.rglob("*"):
        if path.is_file() and path.suffix in (".html", ".js", ".css") and "assets" not in path.parts[len(dist.parts):-1] or path.name.endswith((".js", ".css")) and path.is_file():
            referring += path.read_text(encoding="utf-8", errors="replace")
    for asset in assets:
        if asset not in referring:
            out.append(f"assets/{asset}: nothing refers to it")
    if not assets:
        out.append("assets: empty")
    for path in sorted(dist.rglob("*")):
        rel = path.relative_to(dist).as_posix()
        if path.is_file() and rel.endswith(".gz"):
            source = dist / rel[:-3]
            if not source.exists():
                out.append(f"{rel}: its source is missing")
            elif gzip.decompress(path.read_bytes()) != source.read_bytes():
                out.append(f"{rel}: does not decompress to {source.name}")
        elif path.is_file() and rel.endswith(TEXT_EXTENSIONS) and not (dist / (rel + ".gz")).exists():
            out.append(f"{rel}: has no .gz copy")
    release = dist / "release.json"
    if release.exists():
        data = json.loads(release.read_text())
        if not (dist / data.get("wasm", "missing")).exists():
            out.append("release.json: names a wasm file that does not exist")
    else:
        out.append("release.json: missing")
    return out


def luminance(hex_colour):
    r, g, b = (int(hex_colour[i:i + 2], 16) / 255 for i in (1, 3, 5))
    lin = lambda c: c / 12.92 if c <= 0.03928 else ((c + 0.055) / 1.055) ** 2.4
    return 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b)


def ratio(a, b):
    la, lb = sorted((luminance(a), luminance(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def check_contrast(dist):
    out = []
    css_files = sorted((dist / "assets").glob("site-*.css"))
    if not css_files:
        return ["assets: no stylesheet"]
    css = css_files[0].read_text()
    blocks = [m for m in re.finditer(r"([^{}]*)\{([^{}]*--bg:[^{}]*)\}", css)]
    if len(blocks) < 8:
        out.append(f"{css_files[0].name}: expected 8 theme blocks, found {len(blocks)}")
    rules = [
        ("--fg", "--bg", 4.5), ("--muted-fg", "--bg", 4.5), ("--muted-fg", "--card", 4.5),
        ("--primary", "--bg", 4.5), ("--primary-fg", "--primary", 4.5),
        ("--border", "--bg", 3.0), ("--ring", "--bg", 3.0),
    ]
    for match in blocks:
        selector = match.group(1).strip().split("}")[-1].strip() or ":root"
        values = dict(re.findall(r"(--[a-z-]+):([^;]+);", match.group(2)))
        for fg, bg, minimum in rules:
            a, b = values.get(fg, ""), values.get(bg, "")
            if not (re.fullmatch(r"#[0-9a-f]{6}", a) and re.fullmatch(r"#[0-9a-f]{6}", b)):
                out.append(f"{selector}: {fg} or {bg} is not an opaque hex colour")
            elif ratio(a, b) < minimum:
                out.append(f"{selector}: {fg} on {bg} is {ratio(a, b):.2f}, needs {minimum}")
    return out


def size(path):
    return path.stat().st_size if path.exists() else 0


def check_budgets(dist):
    out = []

    def limit(label, value, maximum):
        if value > maximum:
            out.append(f"{label}: {value} bytes is over the {maximum} budget")

    for wasm in (dist / "assets").glob("*.wasm"):
        gz = size(wasm.with_name(wasm.name + ".gz"))
        limit(f"{wasm.name}.gz", gz, min(WASM_GZIP_BUDGET, WASM_GZIP_CAP))
    for glue in (dist / "assets").glob("tokito_ui_site-*.js"):
        limit(glue.name, size(glue), BUDGETS["js_glue"])
    for boot in (dist / "assets").glob("boot-*.js"):
        limit(boot.name, size(boot), BUDGETS["boot_js"])
    for css in (dist / "assets").glob("site-*.css"):
        limit(css.name, size(css), BUDGETS["css"])
    limit("index.html", size(dist / "index.html"), BUDGETS["index_html"])
    limit("og.png", size(dist / "og.png"), BUDGETS["og_png"])
    page = Page(read(dist, "index.html")) if (dist / "index.html").exists() else None
    if page:
        eager = 0
        for tag, attrs, _ in page.tags:
            if tag == "img" and attrs.get("loading") != "lazy":
                eager = max(eager, size(dist / attrs.get("src", "?").lstrip("/")))
        limit("the eager images", eager, BUDGETS["eager_images"])
    return out


def check_css(dist):
    """The stylesheet takes every length from a custom property the generator wrote from the
    tokens. A pixel literal in a rule is a hard-coded size, except the one-pixel hairline. The
    font has to be there, and has to swap, so the text shows before it loads."""
    out = []
    for css in sorted((dist / "assets").glob("site-*.css")):
        text = css.read_text()
        for number, line in enumerate(text.splitlines(), 1):
            # A length is allowed as the value of a custom property, which is where the generator
            # writes the tokens, and in the condition of a media query.
            body = re.sub(r"--[\w-]+:[^;}]*", "", re.sub(r"@media[^{]*", "", line))
            for found in re.finditer(r"(?<![\w.-])(-?\d+(?:\.\d+)?)px", body):
                if found.group(1) not in ("1", "-1"):
                    out.append(f"{css.name}:{number}: a hard-coded {found.group(0)}; use a token variable")
        face = re.search(r"@font-face\{([^}]*)\}", text)
        if not face:
            out.append(f"{css.name}: no @font-face for Inter")
        else:
            if "font-display:swap" not in face.group(1):
                out.append(f"{css.name}: the @font-face does not set font-display:swap")
            url = re.search(r"url\(/assets/([^)]+)\)", face.group(1))
            if not url or not (dist / "assets" / url.group(1)).exists():
                out.append(f"{css.name}: the @font-face names a font file that does not exist")
    return out


def check_release_tag(dist, expect_tag):
    """The deploy host's probe compares release.json's tag with the release it deployed, so a
    site built without the tag in its environment must not be published."""
    release = dist / "release.json"
    if not release.exists():
        return ["release.json: missing"]
    tag = json.loads(release.read_text()).get("tag")
    if tag != expect_tag:
        return [f"release.json: tag is {tag!r}, expected {expect_tag!r}"]
    return []


def run(dist, root=ROOT, expect_tag=None):
    dist = Path(dist)
    problems = []
    if not (dist / "index.html").exists():
        return [f"{dist}: no index.html; run `just site-dist` first"]
    problems += check_tree(dist)
    problems += check_library_refs(dist, root)
    problems += check_css(dist)
    problems += check_style(dist, root)
    for name in ("index.html", "404.html"):
        if (dist / name).exists():
            problems += check_structure(dist, name)
            problems += check_links(dist, name)
        else:
            problems.append(f"{name}: missing")
    problems += check_meta(dist)
    problems += check_artefacts(dist)
    problems += check_contrast(dist)
    problems += check_budgets(dist)
    if expect_tag is not None:
        problems += check_release_tag(dist, expect_tag)
    return problems


def main(argv):
    default = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "site-out" / "dist"
    args = list(argv[1:])
    expect_tag = None
    if "--expect-tag" in args:
        at = args.index("--expect-tag")
        if at + 1 >= len(args):
            print("check-site: --expect-tag needs a value", file=sys.stderr)
            return 2
        expect_tag = args[at + 1]
        del args[at : at + 2]
    dist = Path(args[0]) if args else default
    problems = run(dist, expect_tag=expect_tag)
    for problem in sorted(set(problems)):
        print(problem)
    if problems:
        print(f"check-site: {len(set(problems))} problem(s)", file=sys.stderr)
        return 1
    print("check-site: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
