#!/usr/bin/env python3
"""Fail when a public component is missing from the gallery.

A component is a public fn that takes `&mut Ui`, `&Context` or a trigger
`&Response`, or a struct with a `new` and a `show` or `ui` method. Pure
helpers, engine helpers and the utility modules do not count (see SKIP).

A component counts as shown when the gallery calls it: `name(` or `path::name(`
for a function, `Name::` for a builder. Only code the gallery compiles counts:
the files reachable from `examples/gallery/main.rs` through its `mod` tree,
minus the block catalog (`examples/blocks`), which has its own example. Comments,
string literals and char literals are removed first, so a name in prose, a
variable with the same name or a file the gallery does not declare is not a use.

Usage: check-gallery-coverage.py [repository root]
"""
import os
import re
import sys

SKIP = set(
    """initials avatar_color tier_fraction nearest_tier tier_step place_tier_labels
    pagination_range normalize_code has_non_ascii_digits chip_layout card_total_id
    matching_notices expanded_body_estimate notices_laid_out settings_shortcut_hint
    text_button_width header_min_widths column_widths caption_job
    chat_composer_card_height chat_composer_editor_height surface_frame paint_arrow
    frame_inset arrow_points set_open is_open any_open close_all any_modal_open
    overlay_tokens set_overlay_tokens set_tooltip_provider""".split()
)

GALLERY_MAIN = "examples/gallery/main.rs"
BLOCK_CATALOG = "examples/blocks"

# Strings and char literals are matched before comments so `"//"` stays a string.
LITERAL_OR_COMMENT = re.compile(
    r"""\br(#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'|//[^\n]*|/\*.*?\*/""", re.S
)
MODULE = re.compile(
    r"""[{}]|(?:#\[path\s*=\s*"([^"]*)"\]\s*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*([;{])"""
)


def read(root, path):
    with open(os.path.join(root, path)) as f:
        return f.read()


def code_only(text):
    """Drop strings, char literals and comments so prose is not a use."""
    return LITERAL_OR_COMMENT.sub("", text)


def structure_only(text):
    """Like `code_only`, but keep string contents (minus braces) for `#[path]`."""

    def keep(m):
        s = m.group(0)
        if s.startswith(("//", "/*")):
            return ""
        return re.sub(r"[{}]", "_", s)

    return LITERAL_OR_COMMENT.sub(keep, text)


def module_files(root, path):
    """The files a source file declares with `mod name;`, `#[path]` included."""
    base = os.path.dirname(path)
    is_root = os.path.basename(path) in ("main.rs", "lib.rs", "mod.rs")
    own_dir = base if is_root else os.path.join(base, os.path.splitext(os.path.basename(path))[0])
    text = structure_only(read(root, path))
    inline = []  # names of the inline modules around the cursor
    open_braces = []  # for each open `{`: True when it opened an inline module
    found = []
    for m in MODULE.finditer(text):
        token = m.group(0)
        if token == "{":
            open_braces.append(False)
        elif token == "}":
            if open_braces and open_braces.pop():
                inline.pop()
        else:
            attr, name, end = m.group(1), m.group(2), m.group(3)
            if end == "{":
                open_braces.append(True)
                inline.append(name)
                continue
            if attr:
                found.append(os.path.normpath(os.path.join(base, attr)))
                continue
            directory = os.path.join(own_dir, *inline)
            for candidate in (f"{name}.rs", os.path.join(name, "mod.rs")):
                if os.path.exists(os.path.join(root, directory, candidate)):
                    found.append(os.path.join(directory, candidate))
                    break
    return found


def gallery_files(root):
    """Every file the gallery compiles, as repository-relative paths."""
    seen, queue = set(), [GALLERY_MAIN]
    while queue:
        path = queue.pop()
        if path in seen:
            continue
        seen.add(path)
        queue.extend(module_files(root, path))
    return sorted(seen)


def gallery_code(root):
    files = [f for f in gallery_files(root) if not f.startswith(BLOCK_CATALOG + "/")]
    return "".join(code_only(read(root, f)) for f in files)


def matching_brace(text, start):
    """Index just past the `}` that closes the `{` at `start`."""
    depth = 0
    for i in range(start, len(text)):
        if text[i] == "{":
            depth += 1
        elif text[i] == "}":
            depth -= 1
            if depth == 0:
                return i + 1
    return len(text)


def parameters(text, open_paren):
    """The text between the parenthesis at `open_paren` and its partner."""
    depth = 0
    for i in range(open_paren, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return text[open_paren + 1 : i]
    return text[open_paren + 1 :]


def builders(text):
    """Structs that a caller constructs with `new` and paints with `show` or `ui`.

    Slot types that only exist as closure arguments have no `new`, so they are
    reached through the function that hands them out.
    """
    shows, news = set(), set()
    for m in re.finditer(r"\bimpl\b(?:<[^{]*?>)?\s+(\w+)(?:<[^{]*?>)?\s*\{", text):
        start = m.end() - 1
        body = text[start : matching_brace(text, start)]
        depth, top = 0, []
        for ch in body:
            depth += ch == "{"
            depth -= ch == "}"
            top.append(ch if depth == 1 else " ")
        top = "".join(top)
        if re.search(r"\bpub fn (?:show|ui)\b", top):
            shows.add(m.group(1))
        if re.search(r"\bpub fn new\b", top):
            news.add(m.group(1))
    return shows & news


def painters(text):
    """Public free functions that take a `Ui`, a `Context` or a trigger `Response`."""
    names = set()
    for m in re.finditer(r"^pub fn (\w+)\s*(?:<[^(]*>)?\s*\(", text, re.M):
        if re.search(r"\bUi\b|\bContext\b|&Response", parameters(text, m.end() - 1)):
            names.add(m.group(1))
    return names


def used_function(name, code):
    return re.search(r"(?<![.\w])(?<!fn )" + name + r"\s*(?:::<[^>]*>)?\s*\(", code)


def used_builder(name, code):
    return re.search(r"(?<![.\w])" + name + r"\s*::", code)


def find_missing(root):
    code = gallery_code(root)
    sources = []
    for family in ("src/components", "src/studio"):
        for directory, _, files in os.walk(os.path.join(root, family)):
            sources += [os.path.relpath(os.path.join(directory, f), root) for f in files]
    if os.path.exists(os.path.join(root, "src/brand.rs")):
        sources.append("src/brand.rs")
    missing = set()
    for path in sorted(p for p in sources if p.endswith(".rs")):
        if "engine" in path or path.endswith("chart/gallery.rs"):
            continue
        text = code_only(read(root, path))
        for name in painters(text) - SKIP:
            if not used_function(name, code):
                missing.add(f"{path}:{name}")
        for name in builders(text):
            if not used_builder(name, code):
                missing.add(f"{path}:{name}")
    return sorted(missing)


def main(argv):
    root = argv[1] if len(argv) > 1 else "."
    missing = find_missing(root)
    for item in missing:
        print(item)
    if missing:
        print(f"{len(missing)} public components are missing from the gallery", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
