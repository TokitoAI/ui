#!/usr/bin/env python3
"""Check the Markdown files and the GitHub templates of the repository.

Offline, with the standard library only. Prints `path:line: message` for each
problem and exits 1 when there are any.

What it checks:
  links       relative targets and #fragments exist, external links are on the allow-list
  leaks       names of private repos, hosts, tools and AI models do not appear in a public repo
  style       banned words, dashes, exclamation marks, emoji and TODO-style markers
  naming      prose says TokitoUI; tokito_ui appears only in code
  structure   one H1 first, no skipped heading levels, closed and tagged fences, clean whitespace
  rust        Rust fences only in README.md, which src/lib.rs compiles as a doctest
  forms       a comma in an unquoted value of a { } mapping in an issue form would cut the text short
  images      alt text, a dark <source> in every <picture>, no orphan PNG, size budgets

`--online` also loads every external link. It needs the network, so `just ci` does not run it.

Usage: check-docs.py [--root DIR] [--online]
"""
import argparse
import os
import re
import subprocess
import sys
import urllib.error
import urllib.request

ALLOWED = [
    "https://github.com/TokitoAI/ui",
    "https://tokito.dev",
    "https://crates.io/crates/tokito_ui",
    "https://docs.rs/tokito_ui",
    "https://github.com/emilk/egui",
    "https://www.w3.org/WAI/ARIA/apg/",
    "https://ui.shadcn.com",
    "https://keepachangelog.com/en/1.1.0/",
    "https://semver.org/spec/v2.0.0.html",
    "https://www.contributor-covenant.org/",
    "https://github.com/mozilla/diversity",
    "https://rustup.rs",
    "https://github.com/casey/just",
]
ALLOWED_MAILTO = "mailto:hello@tokito.dev"
SELF_URL = "https://github.com/TokitoAI/ui"

SKIP_DIRS = {".git", "target", "node_modules"}
CODE_OF_CONDUCT = "CODE_OF_CONDUCT.md"

# (pattern, message). TokitoAI/ is allowed only when it names this repository.
LEAKS = [
    (r"tokito-brain", "names the private brain repository"),
    (r"tokito-infra", "names the private infrastructure repository"),
    (r"ledger/", "names the private ledger"),
    (r"Infisical", "names an internal secrets service"),
    (r"Windmill", "names an internal service"),
    (r"VTRON", "names an internal credential"),
    (r"TokitoAI/(?!ui(?![\w-]))[\w.-]+", "links a repository other than TokitoAI/ui"),
    (r"tokito#\d+", "cites an issue in a private repository"),
]
MODEL_NAME_RE = re.compile(r"(?<![\w-])(?:Claude|Sonnet|Opus|Haiku|GPT|Codex|Gemini|ChatGPT)(?!\w)")
LEAK_HOME = (r"/home/", "contains a home directory path")
BRAIN_ALLOWED_IN = {"AGENTS.md"}

BANNED = [
    r"seamless(?:ly)?",
    r"robust(?:ly|ness)?",
    r"leverag(?:e|es|ed|ing)",
    r"effortless(?:ly)?",
    r"blazing(?:ly)?",
    r"cutting-edge",
    r"state-of-the-art",
    r"best-in-class",
    r"world-class",
    r"powerful(?:ly)?",
    r"delv(?:e|es|ed|ing)",
    r"empower(?:s|ed|ing|ment)?",
    r"unlock(?:s|ed|ing)?",
    r"unleash(?:es|ed|ing)?",
    r"elevat(?:e|es|ed|ing)",
    r"supercharg(?:e|es|ed|ing)",
    r"game-chang(?:er|ers|ing)",
    r"revolutioni[sz](?:e|es|ed|ing)",
    r"next-generation",
    r"utili[sz](?:e|es|ed|ing)",
    r"simply",
    r"in order to",
    r"note that",
    r"it's worth noting",
    r"not just\b.*?\bbut\b",
    r"whether you're",
    r"let's",
    r"dive into",
    r"comprehensive(?:ly)?",
]
BANNED_RE = re.compile(r"(?<![\w-])(?:" + "|".join(BANNED) + r")(?![\w-])", re.IGNORECASE)
MARKER_RE = re.compile(r"\b(?:TODO|TBD|FIXME|XXX)\b")
DASH_RE = re.compile("[\u2013\u2014]")
EXCLAIM_RE = re.compile(r"(?<!<)!(?!\[|--)")
EMOJI_RE = re.compile("[\U0001F000-\U0001FAFF\u2600-\u27BF\u2B50\u2B06\uFE0F]")
NAMING_RE = re.compile(r"(?<![\w-])(?:tokito_ui|tokito[- ]ui)(?![\w-])", re.IGNORECASE)

FENCE_RE = re.compile(r"^( {0,3})(`{3,}|~{3,})(.*)$")
HEADING_RE = re.compile(r"^ {0,3}(#{1,6})(?:\s+(.*?))?\s*#*\s*$")
CODE_SPAN_RE = re.compile(r"(?<!`)(`+)(?!`)(.+?)(?<!`)\1(?!`)")
INLINE_LINK_RE = re.compile(r"(!?)\[([^\]]*)\]\(\s*(<[^>]*>|[^)\s]+)(?:\s+(?:\"[^\"]*\"|'[^']*'))?\s*\)")
REF_IMAGE_RE = re.compile(r"!\[([^\]]*)\]\[[^\]]*\]")
REF_DEF_RE = re.compile(r"^ {0,3}\[[^\]]+\]:\s*(<[^>]*>|\S+)", re.MULTILINE)
AUTOLINK_RE = re.compile(r"<((?:https?|mailto):[^>\s]+)>")
BARE_URL_RE = re.compile(r"https?://[^\s<>\"'`)\]]+")
ATTR_RE = re.compile(r"\b(src|href)\s*=\s*\"([^\"]*)\"")
SRCSET_RE = re.compile(r"\bsrcset\s*=\s*\"([^\"]*)\"")
IMG_TAG_RE = re.compile(r"<img\b[^>]*>", re.IGNORECASE)
PICTURE_RE = re.compile(r"<picture\b.*?</picture>", re.IGNORECASE | re.DOTALL)
DARK_SOURCE_RE = re.compile(r"<source\b[^>]*media\s*=\s*\"\(prefers-color-scheme:\s*dark\)\"", re.IGNORECASE)

# Size budgets for docs/images, in bytes. The first matching rule applies.
BUDGETS = [
    (re.compile(r"^hero-[^/]*\.png$"), 350_000),
    (re.compile(r"^components-[^/]*\.png$"), 250_000),
    (re.compile(r"^themes\.png$"), 150_000),
    (re.compile(r"^blocks/[^/]*\.png$"), 120_000),
]
TOTAL_BUDGET = 2_500_000
IMAGES_DIR = "docs/images"


class Problems:
    def __init__(self):
        self.items = []

    def add(self, path, line, message):
        self.items.append((path, line, message))

    def lines(self):
        return [f"{p}:{n}: {m}" for p, n, m in sorted(set(self.items))]


class Doc:
    """One text file, split into the parts the checks look at."""

    def __init__(self, root, rel):
        self.rel = rel
        with open(os.path.join(root, rel), "rb") as handle:
            self.raw = handle.read()
        self.text = self.raw.decode("utf-8", errors="replace")
        self.is_markdown = rel.endswith(".md")
        self.lines = self.text.split("\n")
        self.fences = []  # (opening line number, language, closed)
        self.fence_lines = set()  # numbers of lines inside or on a fence
        self.prose = []  # lines with fences and code spans blanked
        self._split()

    def _split(self):
        open_fence = None
        for number, line in enumerate(self.lines, 1):
            line = line.rstrip("\r")
            if not self.is_markdown:
                self.prose.append(line)
                continue
            match = FENCE_RE.match(line)
            if open_fence is not None:
                self.fence_lines.add(number)
                closing = match and match.group(2)[0] == open_fence[0] and len(match.group(2)) >= open_fence[1] and not match.group(3).strip()
                if closing:
                    open_fence = None
                    self.fences[-1] = self.fences[-1][:2] + (True,)
                self.prose.append("")
                continue
            if match:
                info = match.group(3).strip()
                language = re.split(r"[,\s{]", info)[0] if info else ""
                self.fences.append((number, language, False))
                self.fence_lines.add(number)
                open_fence = (match.group(2)[0], len(match.group(2)))
                self.prose.append("")
                continue
            self.prose.append(CODE_SPAN_RE.sub(lambda m: " " * len(m.group(0)), line))

    def prose_text(self):
        return "\n".join(self.prose)

    def line_of(self, offset):
        return self.prose_text().count("\n", 0, offset) + 1


def slugify(heading):
    heading = re.sub(r"!?\[([^\]]*)\]\([^)]*\)", r"\1", heading)
    heading = heading.strip().lower()
    heading = re.sub(r"[^\w\- ]", "", heading)
    return heading.replace(" ", "-")


def heading_slugs(doc):
    """The anchors GitHub makes for the headings of a Markdown file."""
    seen = {}
    slugs = set()
    for number, line in enumerate(doc.lines, 1):
        match = HEADING_RE.match(line.rstrip("\r"))
        if not match or number in doc.fence_lines:
            continue
        slug = slugify(match.group(2) or "")
        count = seen.get(slug, 0)
        seen[slug] = count + 1
        slugs.add(slug if count == 0 else f"{slug}-{count}")
    return slugs


def collect_links(doc):
    """Every link target in the prose: (line, target)."""
    text = doc.prose_text()
    found = []

    def add(offset, target):
        target = target.strip()
        if target.startswith("<") and target.endswith(">"):
            target = target[1:-1]
        if target:
            found.append((doc.line_of(offset), target))

    for match in INLINE_LINK_RE.finditer(text):
        add(match.start(3), match.group(3))
    for match in REF_DEF_RE.finditer(text):
        add(match.start(1), match.group(1))
    for match in AUTOLINK_RE.finditer(text):
        add(match.start(1), match.group(1))
    for match in ATTR_RE.finditer(text):
        add(match.start(2), match.group(2))
    for match in SRCSET_RE.finditer(text):
        for part in match.group(1).split(","):
            if part.strip():
                add(match.start(1), part.split()[0])
    covered = {(line, target) for line, target in found}
    for match in BARE_URL_RE.finditer(text):
        url = match.group(0).rstrip(".,;:")
        if (doc.line_of(match.start()), url) not in covered:
            add(match.start(), url)
    return sorted(set(found))


def is_allowed(url):
    for allowed in ALLOWED:
        base = allowed.rstrip("/")
        if url == base or (url.startswith(base) and url[len(base)] in "/#?"):
            return True
    return False


def is_repo_file_link(url):
    """A link to a file or folder of this repository, which a relative link can name.

    Pull requests, compare pages, releases and the security policy have no relative form.
    """
    return any(url.startswith(f"{SELF_URL}/{kind}/") for kind in ("blob", "tree", "raw", "blame"))


def check_links(root, docs, problems, online_urls):
    slug_cache = {}
    by_rel = {doc.rel: doc for doc in docs}

    def slugs_of(rel):
        if rel not in slug_cache:
            doc = by_rel.get(rel)
            slug_cache[rel] = heading_slugs(doc) if doc else set()
        return slug_cache[rel]

    referenced = set()
    for doc in docs:
        if not doc.is_markdown:
            continue
        folder = os.path.dirname(doc.rel)
        for line, target in collect_links(doc):
            if target.startswith("#"):
                if target[1:] and target[1:] not in slugs_of(doc.rel):
                    problems.add(doc.rel, line, f"no heading matches the anchor {target}")
                continue
            if re.match(r"^[A-Za-z][A-Za-z0-9+.-]*:", target):
                if target == ALLOWED_MAILTO:
                    continue
                if not target.startswith("https://"):
                    problems.add(doc.rel, line, f"only https:// links are allowed, found {target}")
                    continue
                if is_repo_file_link(target):
                    problems.add(doc.rel, line, f"use a relative link for a file of this repository, not {target}")
                    continue
                if not is_allowed(target):
                    problems.add(doc.rel, line, f"{target} is not on the allow-list; add it to ALLOWED after `just docs-online` shows it loads")
                    continue
                online_urls.setdefault(target, (doc.rel, line))
                continue
            path, _, fragment = target.partition("#")
            path = path.partition("?")[0]
            if not path:
                continue
            joined = os.path.normpath(os.path.join(root, path.lstrip("/")) if path.startswith("/") else os.path.join(root, folder, path))
            rel = os.path.relpath(joined, root).replace(os.sep, "/")
            if rel.startswith("..") or not os.path.exists(joined):
                problems.add(doc.rel, line, f"the link target {target} does not exist")
                continue
            referenced.add(rel)
            if fragment and rel.endswith(".md") and fragment not in slugs_of(rel):
                problems.add(doc.rel, line, f"no heading in {rel} matches the anchor #{fragment}")
    return referenced


def check_yaml_links(docs, problems, online_urls):
    for doc in docs:
        if doc.is_markdown:
            continue
        for number, line in enumerate(doc.lines, 1):
            for match in BARE_URL_RE.finditer(line):
                url = match.group(0).rstrip(".,;:")
                if not is_allowed(url):
                    problems.add(doc.rel, number, f"{url} is not on the allow-list; add it to ALLOWED after `just docs-online` shows it loads")
                else:
                    online_urls.setdefault(url, (doc.rel, number))


FLOW_MAPPING_RE = re.compile(r"\{(.*)\}")
FLOW_KEY_RE = re.compile(r"\s*[\w-]+\s*:")


def split_flow_entries(text):
    """The entries of a YAML flow mapping body, split at commas outside quotes."""
    entries, current, quote = [], "", None
    for char in text:
        if quote:
            quote = None if char == quote else quote
        elif char in "\"'" and (not current.strip() or current.rstrip().endswith(":")):
            quote = char
        elif char == ",":
            entries.append(current)
            current = ""
            continue
        current += char
    entries.append(current)
    return entries


def check_flow_mappings(docs, problems):
    """A comma in an unquoted value ends it, so the rest of the text becomes a key with no value."""
    for doc in docs:
        if doc.is_markdown:
            continue
        for number, line in enumerate(doc.lines, 1):
            match = FLOW_MAPPING_RE.search(line)
            if not match:
                continue
            for entry in split_flow_entries(match.group(1)):
                if entry.strip() and not FLOW_KEY_RE.match(entry):
                    problems.add(doc.rel, number, f'in a {{ }} mapping a comma ends the value; quote the text "{entry.strip()}"')


def check_leaks(root, docs, problems):
    for doc in docs:
        for number, line in enumerate(doc.lines, 1):
            for pattern, message in LEAKS:
                if pattern == r"tokito-brain" and doc.rel in BRAIN_ALLOWED_IN:
                    continue
                if re.search(pattern, line):
                    problems.add(doc.rel, number, message)
            if (doc.is_markdown or doc.rel.startswith(".github/")) and re.search(LEAK_HOME[0], line):
                problems.add(doc.rel, number, LEAK_HOME[1])
            if prose_checks_apply(doc):
                for match in MODEL_NAME_RE.finditer(line):
                    problems.add(doc.rel, number, f"{match.group(0)} names an AI model; public files do not")


def prose_checks_apply(doc):
    return doc.rel != CODE_OF_CONDUCT and (doc.is_markdown or doc.rel.startswith(".github/"))


def strip_targets(line):
    line = re.sub(r"\]\([^)]*\)", "]()", line)
    line = ATTR_RE.sub(lambda m: m.group(1) + "=\"\"", line)
    line = SRCSET_RE.sub("srcset=\"\"", line)
    line = re.sub(r"<?https?://[^\s>)\]\"]+", "", line)
    return line


def check_style(docs, problems):
    for doc in docs:
        if not prose_checks_apply(doc):
            continue
        for number, line in enumerate(doc.prose, 1):
            line = line.replace("\u2019", "'")
            for match in BANNED_RE.finditer(line):
                problems.add(doc.rel, number, f"banned word or phrase: {match.group(0)!r}")
            for match in MARKER_RE.finditer(line):
                problems.add(doc.rel, number, f"unfinished-work marker: {match.group(0)}")
            if DASH_RE.search(line):
                problems.add(doc.rel, number, "em or en dash: use a full stop, comma, colon or parentheses, and write ranges as \"1 to 9\"")
            if EXCLAIM_RE.search(line):
                problems.add(doc.rel, number, "exclamation mark")
            if EMOJI_RE.search(line):
                problems.add(doc.rel, number, "emoji")
            if NAMING_RE.search(strip_targets(line)):
                problems.add(doc.rel, number, "write TokitoUI in prose; tokito_ui is for code")


def check_structure(docs, problems):
    for doc in docs:
        if not doc.is_markdown:
            continue
        if b"\r" in doc.raw:
            problems.add(doc.rel, 1, "CRLF line endings")
        if not doc.raw.endswith(b"\n"):
            problems.add(doc.rel, len(doc.lines), "the file does not end with a newline")
        for number, line in enumerate(doc.lines, 1):
            if line.rstrip("\r") != line.rstrip("\r").rstrip():
                problems.add(doc.rel, number, "trailing whitespace")
        for number, language, closed in doc.fences:
            if not closed:
                problems.add(doc.rel, number, "this fence is never closed")
        if doc.rel == CODE_OF_CONDUCT or doc.rel.startswith(".github/"):
            continue
        for number, language, _ in doc.fences:
            if not language:
                problems.add(doc.rel, number, "this fence has no language tag")
        first = next((n for n, line in enumerate(doc.lines, 1) if line.strip()), None)
        if first is not None and not re.match(r"^# \S", doc.lines[first - 1]):
            problems.add(doc.rel, first, "the first line must be a # heading")
        previous = 0
        h1 = 0
        for number, line in enumerate(doc.prose, 1):
            match = HEADING_RE.match(line)
            if not match or number in doc.fence_lines:
                continue
            level = len(match.group(1))
            if level == 1:
                h1 += 1
                if h1 > 1:
                    problems.add(doc.rel, number, "more than one # heading")
            if previous and level > previous + 1:
                problems.add(doc.rel, number, f"the heading level jumps from {previous} to {level}")
            previous = level


def check_rust_fences(root, docs, problems):
    readme_has_rust = False
    for doc in docs:
        if not doc.is_markdown:
            continue
        for number, language, _ in doc.fences:
            if language.lower() not in ("rust", "rs"):
                continue
            if doc.rel == "README.md":
                readme_has_rust = True
            else:
                problems.add(doc.rel, number, "Rust fences belong in README.md only, where the doctest compiles them")
    if readme_has_rust:
        lib = os.path.join(root, "src", "lib.rs")
        content = ""
        if os.path.exists(lib):
            with open(lib, encoding="utf-8") as handle:
                content = handle.read()
        if 'include_str!("../README.md")' not in content:
            problems.add("src/lib.rs", 1, "README.md has Rust fences, so src/lib.rs must include it with include_str!(\"../README.md\")")


def check_images(root, docs, referenced, problems):
    for doc in docs:
        if not doc.is_markdown:
            continue
        text = doc.prose_text()
        for match in INLINE_LINK_RE.finditer(text):
            if match.group(1) and not match.group(2).strip():
                problems.add(doc.rel, doc.line_of(match.start()), "this image has no alt text")
        for match in REF_IMAGE_RE.finditer(text):
            if not match.group(1).strip():
                problems.add(doc.rel, doc.line_of(match.start()), "this image has no alt text")
        for match in IMG_TAG_RE.finditer(text):
            alt = re.search(r"\balt\s*=\s*\"([^\"]*)\"", match.group(0))
            if not alt or not alt.group(1).strip():
                problems.add(doc.rel, doc.line_of(match.start()), "this <img> has no alt text")
        for match in PICTURE_RE.finditer(text):
            line = doc.line_of(match.start())
            if not DARK_SOURCE_RE.search(match.group(0)):
                problems.add(doc.rel, line, "this <picture> has no <source media=\"(prefers-color-scheme: dark)\">")
            if not IMG_TAG_RE.search(match.group(0)):
                problems.add(doc.rel, line, "this <picture> has no <img>")
    base = os.path.join(root, IMAGES_DIR)
    total = 0
    for folder, dirs, files in os.walk(base):
        for name in sorted(files):
            if name.endswith(".new.png"):
                continue
            path = os.path.join(folder, name)
            rel = os.path.relpath(path, root).replace(os.sep, "/")
            inside = os.path.relpath(path, base).replace(os.sep, "/")
            if not name.endswith(".png"):
                problems.add(rel, 1, "docs images are PNGs rendered by just screenshots; delete this file")
                continue
            size = os.path.getsize(path)
            total += size
            if rel not in referenced:
                problems.add(rel, 1, "no Markdown file uses this image")
            for pattern, budget in BUDGETS:
                if pattern.match(inside):
                    if size > budget:
                        problems.add(rel, 1, f"{size} bytes is over this image's budget of {budget}")
                    break
    if total > TOTAL_BUDGET:
        problems.add(IMAGES_DIR, 1, f"the images total {total} bytes, over the budget of {TOTAL_BUDGET}")


def tracked_files(root):
    """The files git tracks under `root`, staged ones included, or None outside a git checkout."""
    try:
        top = subprocess.run(["git", "-C", root, "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True).stdout.strip()
        if os.path.realpath(top) != os.path.realpath(root):
            return None
        listed = subprocess.run(["git", "-C", root, "ls-files", "-z"], capture_output=True, check=True).stdout
    except (OSError, subprocess.CalledProcessError):
        return None
    names = listed.decode("utf-8").split("\0")
    return sorted(name for name in names if name and os.path.exists(os.path.join(root, name)))


def candidate_files(root):
    """Every file the checks may read: the git index when there is one, else the whole tree."""
    tracked = tracked_files(root)
    if tracked is not None:
        return tracked
    found = []
    for folder, dirs, files in os.walk(root):
        dirs[:] = sorted(d for d in dirs if d not in SKIP_DIRS)
        for name in sorted(files):
            found.append(os.path.relpath(os.path.join(folder, name), root).replace(os.sep, "/"))
    return found


def walk(root):
    markdown, templates, leak_only = [], [], []
    for rel in candidate_files(root):
        name = rel.rsplit("/", 1)[-1]
        if name.endswith(".md"):
            markdown.append(rel)
        elif rel.startswith(".github/workflows/"):
            leak_only.append(rel)
        elif rel.startswith(".github/") and name.endswith((".yml", ".yaml")):
            templates.append(rel)
        elif rel == "justfile" or rel.startswith(".buildkite/") or rel in ("Cargo.toml", "rust-toolchain.toml"):
            leak_only.append(rel)
    return markdown, templates, leak_only


def fetch_status(url):
    """The HTTP status of a URL: HEAD first, then GET when HEAD is refused."""
    for method in ("HEAD", "GET"):
        request = urllib.request.Request(url, method=method, headers={"User-Agent": "docs-check", "Accept": "text/html, */*;q=0.8"})
        try:
            with urllib.request.urlopen(request, timeout=15) as response:
                return response.status
        except urllib.error.HTTPError as error:
            if method == "HEAD":
                continue
            return error.code
        except (urllib.error.URLError, OSError) as error:
            if method == "HEAD":
                continue
            return str(error)
    return "no answer"


def check_online(online_urls, problems):
    for url, (rel, line) in sorted(online_urls.items()):
        if "..." in url:
            continue
        status = fetch_status(url)
        if not (isinstance(status, int) and 200 <= status < 400):
            problems.add(rel, line, f"{url} did not load ({status})")


def check(root, online=False):
    """The problems under `root`, as `path:line: message` strings."""
    problems = Problems()
    markdown, templates, leak_only = walk(root)
    docs = [Doc(root, rel) for rel in markdown + templates + leak_only]
    prose_docs = [doc for doc in docs if doc.rel in markdown or doc.rel in templates]
    online_urls = {}
    referenced = check_links(root, prose_docs, problems, online_urls)
    check_yaml_links(prose_docs, problems, online_urls)
    check_flow_mappings(prose_docs, problems)
    check_leaks(root, docs, problems)
    check_style(prose_docs, problems)
    check_structure(prose_docs, problems)
    check_rust_fences(root, prose_docs, problems)
    check_images(root, prose_docs, referenced, problems)
    if online:
        check_online(online_urls, problems)
    return problems.lines()


def main(argv):
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--root", default=os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    parser.add_argument("--online", action="store_true", help="also load every external link")
    args = parser.parse_args(argv[1:])
    found = check(os.path.abspath(args.root), online=args.online)
    for line in found:
        print(line)
    if found:
        print(f"{len(found)} documentation problems", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
