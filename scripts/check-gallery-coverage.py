#!/usr/bin/env python3
"""Fail when a public component is missing from the gallery.

A component is a public fn that takes `&mut Ui`, `&Context` or a trigger
`&Response`, or a struct whose impl has a `show` or `ui` method. Pure helpers,
engine helpers and the utility modules do not count (see SKIP). A component
counts as shown when its name appears in the code (not a comment or a string) of an
example source file.
"""
import glob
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

LITERAL_OR_COMMENT = re.compile(
    r"""\br(#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])'|//[^\n]*""", re.S
)


def code_only(text):
    """Drop strings, char literals and `//` comments so prose is not a use."""
    return LITERAL_OR_COMMENT.sub("", text)


examples = "".join(
    code_only(open(f).read()) for f in glob.glob("examples/**/*.rs", recursive=True)
)
sources = (
    glob.glob("src/components/**/*.rs", recursive=True)
    + glob.glob("src/studio/**/*.rs", recursive=True)
    + ["src/brand.rs"]
)
missing = []
for path in sorted(sources):
    if "engine" in path or path.endswith("chart/gallery.rs"):
        continue
    text = open(path).read()
    builders = set(
        re.findall(
            r"impl(?:<[^>]*>)? (\w+)(?:<[^>]*>)? \{[^}]*?pub fn (?:show|ui)\b", text, re.S
        )
    )
    for m in re.finditer(r"^pub fn (\w+)[^{]*?\(([^)]*)\)", text, re.M | re.S):
        name = m.group(1)
        paints = re.search(r"Ui\b|Context\b|&Response", m.group(2))
        if name not in SKIP and paints and not re.search(r"\b" + name + r"\b", examples):
            missing.append(f"{path}:{name}")
    for name in builders:
        if not re.search(r"\b" + name + r"\b", examples):
            missing.append(f"{path}:{name}")
for item in sorted(set(missing)):
    print(item)
if missing:
    print(f"{len(set(missing))} public components are missing from the gallery", file=sys.stderr)
    sys.exit(1)
