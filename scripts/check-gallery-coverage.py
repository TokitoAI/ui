#!/usr/bin/env python3
"""Fail when a public component is missing from the gallery.

A component is a public fn that takes `&mut Ui`, `&Context` or a trigger
`&Response`, or a struct with a `new` and a `show` or `ui` method. Pure
helpers, engine helpers and the utility modules do not count (see SKIP).

A component counts as shown when the gallery calls it: `name(` or `path::name(`
for a function, `Name::` for a builder. The call has to resolve to `tokito_ui`:
a path that starts with `tokito_ui` or with an alias of it (`use tokito_ui::components as c;`),
or a bare name that the file imports from `tokito_ui` and does not define itself.
Only code the gallery compiles counts: the files reachable from
`examples/gallery/main.rs` through its `mod` tree, minus the block catalog
(`examples/blocks`), which has its own example. Comments, string literals and char
literals are removed first, as are `macro_rules!` bodies and items behind
`#[cfg(any())]`, so a name in prose, a variable with the same name, a file the
gallery does not declare or code that never compiles is not a use.

Every page module in the gallery's `mod pages { ... }` must also be in the
navigation: a title in the page list and a branch that draws it. A page that is
declared but unreachable shows nothing, so it does not count.

Usage: check-gallery-coverage.py [repository root]
"""
import os
import re
import sys

SKIP = set(
    """initials avatar_color tier_fraction nearest_tier tier_step place_tier_labels
    pagination_range normalize_code has_non_ascii_digits chip_layout card_total_id
    matching_notices expanded_body_estimate notices_laid_out settings_shortcut_hint
    text_button_width name_tag_size header_min_widths column_widths caption_job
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


def skip_item(text, start):
    """Index just past the item that begins at `start`: through its braces or its `;`."""
    depth = 0
    for i in range(start, len(text)):
        ch = text[i]
        if ch in "([":
            depth += 1
        elif ch in ")]":
            depth -= 1
        elif ch == ";" and depth == 0:
            return i + 1
        elif ch == "{" and depth == 0:
            return matching_brace(text, i)
    return len(text)


MACRO_RULES = re.compile(r"\bmacro_rules\s*!\s*\w+")
CFG_ATTRIBUTE = re.compile(r"#\[\s*cfg\s*\(")


def balanced(text, open_paren):
    """Index just past the `)` that closes the `(` at `open_paren`."""
    depth = 0
    for i in range(open_paren, len(text)):
        if text[i] == "(":
            depth += 1
        elif text[i] == ")":
            depth -= 1
            if depth == 0:
                return i + 1
    return len(text)


def truth(predicate):
    """A `cfg` predicate as True, False or None (it depends on the build).

    Only `any()`, `all()`, `true`, `false` and `not`, `all` and `any` of those
    are known; a feature or a target is None.
    """
    predicate = predicate.strip()
    call = re.fullmatch(r"(any|all|not)\s*\((.*)\)", predicate, re.S)
    if not call:
        return {"true": True, "false": False}.get(predicate)
    name, inner = call.groups()
    args, depth, start = [], 0, 0
    for i, ch in enumerate(inner):
        depth += ch == "("
        depth -= ch == ")"
        if ch == "," and depth == 0:
            args.append(inner[start:i])
            start = i + 1
    if inner[start:].strip():
        args.append(inner[start:])
    values = [truth(a) for a in args]
    if name == "not":
        return None if len(values) != 1 or values[0] is None else not values[0]
    if name == "any":
        if True in values:
            return True
        return False if all(v is False for v in values) else None
    if False in values:
        return False
    return True if all(v is True for v in values) else None


def active_code(text):
    """`code_only` without `macro_rules!` bodies and items behind a `cfg` that is always off."""
    text = code_only(text)
    while True:
        found = []
        macro = MACRO_RULES.search(text)
        if macro:
            found.append((macro.start(), skip_item(text, macro.end())))
        for m in CFG_ATTRIBUTE.finditer(text):
            close = balanced(text, m.end() - 1)
            tail = re.match(r"\s*\]", text[close:])
            if tail and truth(text[m.end() : close - 1]) is False:
                found.append((m.start(), skip_item(text, close + tail.end())))
                break
        if not found:
            return text
        start, end = min(found)
        text = text[:start] + text[end:]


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


def gallery_tree(root):
    """Every file the gallery compiles, mapped to the file that declares it."""
    parents, queue = {GALLERY_MAIN: None}, [GALLERY_MAIN]
    while queue:
        path = queue.pop()
        for child in module_files(root, path):
            if child not in parents:
                parents[child] = path
                queue.append(child)
    return parents


def gallery_files(root):
    """Every file the gallery compiles, as repository-relative paths."""
    return sorted(gallery_tree(root))


def split_top(text):
    """Split on the commas that are not inside braces."""
    parts, depth, start = [], 0, 0
    for i, ch in enumerate(text):
        depth += ch == "{"
        depth -= ch == "}"
        if ch == "," and depth == 0:
            parts.append(text[start:i])
            start = i + 1
    parts.append(text[start:])
    return [p.strip() for p in parts if p.strip()]


def expand_use(tree):
    """The `(path segments, alias)` pairs of a `use` tree such as `a::{b, c as d}`."""
    tree = tree.strip()
    brace = tree.find("{")
    if brace < 0:
        name, _, alias = tree.partition(" as ")
        return [([s.strip() for s in name.split("::") if s.strip()], alias.strip() or None)]
    prefix = [s.strip() for s in tree[:brace].split("::") if s.strip()]
    inner = tree[brace + 1 : matching_brace(tree, brace) - 1]
    out = []
    for part in split_top(inner):
        for segments, alias in expand_use(part):
            out.append((prefix + segments, alias))
    return out


class Imports:
    """What a file can name from `tokito_ui`: aliases of the crate, items, globs."""

    def __init__(self):
        self.aliases = {"tokito_ui"}
        self.items = {}  # local name -> imported name
        self.glob = False
        self.local = set()  # functions, structs and enums the file defines itself

    def inherit(self, other):
        self.aliases |= other.aliases
        self.items.update(other.items)
        self.glob |= other.glob


def file_imports(code, parent):
    """Imports of one file. `use super::...` or `use crate::...` brings in the parent's."""
    imports = Imports()
    imports.local = set(re.findall(r"\b(?:fn|struct|enum)\s+(\w+)", code))
    statements = []
    for m in re.finditer(r"\buse\s+([^;]+);", code):
        for segments, alias in expand_use(re.sub(r"\s+", " ", m.group(1))):
            if segments:
                statements.append((segments, alias))
    if parent is not None and any(s[0] in ("super", "crate") for s, _ in statements):
        imports.inherit(parent)
    # An alias such as `c` can start a later import (`use c::{...}`), so go until stable.
    pending = [(s, a) for s, a in statements if s[0] not in ("super", "crate", "self")]
    while pending:
        rest = []
        for segments, alias in pending:
            if segments[0] not in imports.aliases:
                rest.append((segments, alias))
                continue
            last = segments[-1]
            if last == "*":
                imports.glob = True
            elif alias == "_":
                continue
            elif alias:
                imports.aliases.add(alias)
                imports.items[alias] = last
            else:
                if last.islower():  # a module may start a path; a type or function may not
                    imports.aliases.add(last)
                imports.items[last] = last
        if len(rest) == len(pending):
            break
        pending = rest
    return imports


def gallery_sources(root):
    """`(code, imports)` for every gallery file outside the block catalog."""
    tree = gallery_tree(root)
    codes = {f: active_code(read(root, f)) for f in tree}
    resolved = {}

    def imports_of(path):
        if path not in resolved:
            parent = tree[path]
            resolved[path] = file_imports(
                codes[path], imports_of(parent) if parent is not None else None
            )
        return resolved[path]

    return [
        (codes[f], imports_of(f))
        for f in sorted(tree)
        if not f.startswith(BLOCK_CATALOG + "/")
    ]


def gallery_code(root):
    return "".join(code for code, _ in gallery_sources(root))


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


def resolves(path, name, imports):
    """Whether `path::name` (or the bare `name`) names a `tokito_ui` item."""
    if path:
        return path[0] in imports.aliases
    return name not in imports.local and (imports.glob or name in imports.items)


def used(name, sources, call):
    """Whether some gallery file uses `name`: `call` is the pattern after the name."""
    for code, imports in sources:
        renamed = {alias for alias, item in imports.items.items() if item == name}
        for candidate in {name} | renamed:
            pattern = r"(?<![.\w:])(?<!fn )((?:\w+::)*)" + candidate + call
            for m in re.finditer(pattern, code):
                path = [seg for seg in m.group(1).split("::") if seg]
                if resolves(path, candidate, imports):
                    return True
    return False


def used_function(name, sources):
    return used(name, sources, r"\s*(?:::<[^>]*>)?\s*\(")


def used_builder(name, sources):
    return used(name, sources, r"\s*::")


def unregistered_pages(root):
    """Page modules the gallery declares but its navigation does not reach."""
    text = code_only(read(root, GALLERY_MAIN))
    block = re.search(r"\bmod\s+pages\s*\{", text)
    if not block:
        return []
    body = text[block.end() - 1 : matching_brace(text, block.end() - 1)]
    modules = re.findall(r"\bpub\s+mod\s+(\w+)\s*;", body)
    raw = re.sub(r"//[^\n]*|/\*.*?\*/", "", read(root, GALLERY_MAIN), flags=re.S)
    listed = re.search(r"\blet\s+pages\s*=\s*\[(.*?)\];", raw, re.S)
    titles = {t.lower() for t in re.findall(r'"([^"]*)"', listed.group(1))} if listed else set()
    dispatch = re.search(r"\bmatch\s+self\.page\s*\{", text)
    arms = text[dispatch.end() - 1 : matching_brace(text, dispatch.end() - 1)] if dispatch else ""
    missing = []
    for name in modules:
        in_list = name in titles
        drawn = re.search(r"\bself\." + name + r"(?:_page)?\s*\(", arms) is not None
        if not (in_list and drawn):
            missing.append(f"{GALLERY_MAIN}:page-{name}")
    return missing


def find_missing(root):
    gallery = gallery_sources(root)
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
            if not used_function(name, gallery):
                missing.add(f"{path}:{name}")
        for name in builders(text):
            if not used_builder(name, gallery):
                missing.add(f"{path}:{name}")
    missing.update(unregistered_pages(root))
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
