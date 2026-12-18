#!/usr/bin/env python3
"""Self-tests for check-site.py: each way a built site could break the rules must be reported,
and a good site must pass. Each test builds a small site in a temporary directory."""
import gzip
import importlib.util
import json
import os
import struct
import tempfile
import unittest
import zlib
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("check_site", os.path.join(HERE, "check-site.py"))
check_site = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check_site)

DESCRIPTION = "A component library for native Rust apps, built on egui. Ninety six components, twelve blocks, four themes, and every part keyboard and screen reader ready."
QUESTION = "Is it free?"
ANSWER = "Yes. It is MIT licensed."


def png(width, height):
    def chunk(kind, data):
        body = kind + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body))

    raw = b"".join(b"\0" + b"\0" * (width * 3) for _ in range(height))
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")


def theme(selector, bg="#ffffff", fg="#111111", muted="#444444", card="#f4f4f4", primary="#0b5c5c", primary_fg="#ffffff", border="#767676", ring="#0b5c5c"):
    return f"{selector}{{--bg:{bg};--fg:{fg};--muted-fg:{muted};--card:{card};--primary:{primary};--primary-fg:{primary_fg};--border:{border};--ring:{ring};}}"


def page(title="TokitoUI", body_extra="", head_extra="", description=DESCRIPTION, skip=True, ld_answer=ANSWER, h1=1):
    meta = {
        "og:type": "website", "og:site_name": "TokitoUI", "og:title": "TokitoUI", "og:description": description,
        "og:url": "https://ui.tokito.dev/", "og:image": "https://ui.tokito.dev/og.png", "og:image:width": "1200",
        "og:image:height": "630", "og:image:alt": "The TokitoUI dashboard", "og:locale": "en_GB",
    }
    names = {
        "twitter:card": "summary_large_image", "twitter:title": "TokitoUI", "twitter:description": description,
        "twitter:image": "https://ui.tokito.dev/og.png", "twitter:image:alt": "The TokitoUI dashboard",
    }
    tags = "".join(f'<meta property="{k}" content="{v}">' for k, v in meta.items())
    tags += "".join(f'<meta name="{k}" content="{v}">' for k, v in names.items())
    ld = {"@graph": [
        {"@type": t} for t in ("Organization", "WebSite", "WebPage", "SoftwareSourceCode")
    ] + [{"@type": "FAQPage", "mainEntity": [{"@type": "Question", "name": QUESTION, "acceptedAnswer": {"@type": "Answer", "text": ld_answer}}]}]}
    skip_link = '<a class="skip" href="#main">Skip to content</a>' if skip else ""
    heading = "<h1>TokitoUI</h1>" * h1
    return f"""<!doctype html><html lang="en"><head><meta charset="utf-8"><title>{title}</title>
<meta name="description" content="{description}"><link rel="canonical" href="https://ui.tokito.dev/">
{tags}<link rel="stylesheet" href="assets/site-aaaaaaaaaa.css"><script src="assets/boot-bbbbbbbbbb.js" defer></script>
<script type="application/ld+json">{json.dumps(ld)}</script>{head_extra}</head><body>{skip_link}
<header><nav aria-label="Main"><a href="#faq">FAQ</a></nav></header>
<main id="main">{heading}<h2 id="faq">Questions</h2><h3 id="faq-free">{QUESTION}</h3><p>{ANSWER}</p>{body_extra}</main>
<footer><p>MIT licence.</p></footer></body></html>"""


def build(root, files=None, gz=True):
    """Write a good site into `root`, then apply `files` (a path to text or bytes, or None to delete)."""
    root = Path(root)
    face = "@font-face{font-family:Inter;src:url(/assets/inter-eeeeeeeeee.ttf) format(\"truetype\");font-display:swap}\n"
    css = face + "".join(theme(f".t{i}") for i in range(8)) + "a{color:red}"
    default = {
        "index.html": page(),
        "404.html": page(),
        "index.md": "# TokitoUI\n\nA component library.\n",
        "llms.txt": "# TokitoUI\n\n> A component library for native Rust apps.\n\n## Docs\n\n- [Guide](https://ui.tokito.dev/index.md): The full page\n",
        "llms-full.txt": "# TokitoUI\n",
        "sitemap.xml": '<?xml version="1.0"?><urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"><url><loc>https://ui.tokito.dev/</loc></url></urlset>',
        "robots.txt": "User-agent: *\nAllow: /\nSitemap: https://ui.tokito.dev/sitemap.xml\n",
        "og.png": png(1200, 630),
        "assets/site-aaaaaaaaaa.css": css,
        "assets/inter-eeeeeeeeee.ttf": b"\0\1\0\0",
        "assets/boot-bbbbbbbbbb.js": "console.log(1)",
        "assets/tokito_ui_site-cccccccccc.js": "export default 1;",
        "assets/tokito_ui_site_bg-dddddddddd.wasm": b"\0asm\1\0\0\0",
    }
    default["release.json"] = json.dumps({"tag": "site-v0.0.0", "wasm": "assets/tokito_ui_site_bg-dddddddddd.wasm"})
    default["assets/boot-bbbbbbbbbb.js"] += "\n//tokito_ui_site-cccccccccc.js tokito_ui_site_bg-dddddddddd.wasm site-aaaaaaaaaa.css\n"
    default["index.html"] = default["index.html"].replace("</body>", "<script type=\"module\" src=\"assets/tokito_ui_site-cccccccccc.js\"></script></body>")
    default.update(files or {})
    for rel, content in default.items():
        path = root / rel
        if content is None:
            continue
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content if isinstance(content, bytes) else content.encode())
    if gz:
        for path in list(root.rglob("*")):
            if path.is_file() and path.suffix in check_site.TEXT_EXTENSIONS and not path.name.endswith(".gz"):
                gzipped = path.with_name(path.name + ".gz")
                if not gzipped.exists():
                    gzipped.write_bytes(gzip.compress(path.read_bytes()))


def run(files=None, gz=True):
    with tempfile.TemporaryDirectory() as tmp:
        dist = Path(tmp) / "dist"
        # An empty source tree so the Rust copy rules have nothing to read.
        root = Path(tmp) / "root"
        (root / "site/src/content").mkdir(parents=True)
        build(dist, files, gz)
        problems = []
        problems += check_site.check_style(dist, root)
        for name in ("index.html", "404.html"):
            problems += check_site.check_structure(dist, name)
            problems += check_site.check_links(dist, name)
        problems += check_site.check_meta(dist)
        problems += check_site.check_artefacts(dist)
        problems += check_site.check_contrast(dist)
        problems += check_site.check_budgets(dist)
        problems += check_site.check_css(dist)
        return problems


class Good(unittest.TestCase):
    def test_a_good_site_passes(self):
        self.assertEqual(run(), [])


class Style(unittest.TestCase):
    def test_a_banned_word_is_reported(self):
        self.assertTrue(any("banned word" in p for p in run({"index.html": page(body_extra="<p>A robust library.</p>")})))

    def test_a_dash_is_reported(self):
        self.assertTrue(any("dash" in p for p in run({"index.html": page(body_extra="<p>One \u2014 two.</p>")})))

    def test_an_exclamation_mark_is_reported(self):
        self.assertTrue(any("exclamation" in p for p in run({"index.html": page(body_extra="<p>Hello!</p>")})))

    def test_code_is_not_style_checked(self):
        self.assertEqual(run({"index.html": page(body_extra="<pre><code>robust!</code></pre>")}), [])

    def test_registry_urls_are_not_prose_but_link_labels_are(self):
        url = "https://crates.io/crates/tokito_ui"
        self.assertEqual(check_site.style_problems("install", f"[TokitoUI]({url})"), [])
        errors = check_site.style_problems("install", f"[tokito_ui]({url})")
        self.assertTrue(any("TokitoUI in prose" in error for error in errors))

    def test_the_crate_name_in_prose_is_reported(self):
        self.assertTrue(any("TokitoUI in prose" in p for p in run({"index.md": "# TokitoUI\n\nUse tokito_ui here.\n"})))


class Structure(unittest.TestCase):
    def test_two_h1_are_reported(self):
        self.assertTrue(any("exactly one h1" in p for p in run({"index.html": page(h1=2)})))

    def test_a_skipped_heading_level_is_reported(self):
        self.assertTrue(any("skipped" in p for p in run({"index.html": page(body_extra="<h5>Deep</h5>")})))

    def test_a_missing_skip_link_is_reported(self):
        self.assertTrue(any("skip link" in p for p in run({"index.html": page(skip=False)})))

    def test_an_image_without_alt_is_reported(self):
        found = run({"index.html": page(body_extra='<img src="x.png" width="1" height="1">')})
        self.assertTrue(any("no alt" in p for p in found))

    def test_a_table_without_a_caption_is_reported(self):
        found = run({"index.html": page(body_extra='<table><tr><th scope="col">A</th></tr></table>')})
        self.assertTrue(any("caption" in p for p in found))

    def test_a_th_without_scope_is_reported(self):
        found = run({"index.html": page(body_extra="<table><caption>c</caption><tr><th>A</th></tr></table>")})
        self.assertTrue(any("no scope" in p for p in found))

    def test_a_dead_anchor_is_reported(self):
        self.assertTrue(any("points at no id" in p for p in run({"index.html": page(body_extra='<a href="#nowhere">x</a>')})))

    def test_a_duplicate_id_is_reported(self):
        self.assertTrue(any("more than once" in p for p in run({"index.html": page(body_extra='<p id="faq">x</p>')})))

    def test_a_picture_needs_a_dark_source(self):
        extra = '<picture><source media="(max-width: 600px)" srcset="a.png"><img src="a.png" alt="a" width="1" height="1"></picture>'
        self.assertTrue(any("dark" in p for p in run({"index.html": page(body_extra=extra)})))


class ContentSecurityPolicy(unittest.TestCase):
    def test_an_inline_style_attribute_is_reported(self):
        found = run({"index.html": page(body_extra='<p style="color:red">x</p>')})
        self.assertTrue(any("inline style" in p for p in found))

    def test_a_style_element_is_reported(self):
        found = run({"index.html": page(head_extra="<style>p{color:red}</style>")})
        self.assertTrue(any("inline style" in p for p in found))

    def test_an_inline_script_is_reported(self):
        found = run({"index.html": page(head_extra="<script>alert(1)</script>")})
        self.assertTrue(any("inline script" in p for p in found))

    def test_an_event_handler_is_reported(self):
        found = run({"index.html": page(body_extra='<button onclick="go()">x</button>')})
        self.assertTrue(any("handler" in p for p in found))


class Meta(unittest.TestCase):
    def test_a_long_title_is_reported(self):
        self.assertTrue(any("title" in p for p in run({"index.html": page(title="T" * 61)})))

    def test_a_short_description_is_reported(self):
        self.assertTrue(any("description" in p for p in run({"index.html": page(description="Short.")})))

    def test_a_missing_og_tag_is_reported(self):
        html = page().replace('<meta property="og:locale" content="en_GB">', "")
        self.assertTrue(any("og:locale" in p for p in run({"index.html": html})))

    def test_a_wrong_sized_og_image_is_reported(self):
        self.assertTrue(any("1200 by 630" in p for p in run({"og.png": png(10, 10)})))

    def test_json_ld_that_differs_from_the_faq_is_reported(self):
        self.assertTrue(any("differ" in p for p in run({"index.html": page(ld_answer="No.")})))

    def test_a_wrong_canonical_is_reported(self):
        html = page().replace('href="https://ui.tokito.dev/"', 'href="https://example.org/"')
        self.assertTrue(any("canonical" in p for p in run({"index.html": html})))


class Links(unittest.TestCase):
    def test_an_unlisted_host_is_reported(self):
        self.assertTrue(any("allow-list" in p for p in run({"index.html": page(body_extra='<a href="https://example.org/">x</a>')})))

    def test_a_listed_host_passes(self):
        self.assertEqual(run({"index.html": page(body_extra='<a href="https://github.com/TokitoAI/ui">x</a>')}), [])

    def test_a_third_party_script_is_reported(self):
        found = run({"index.html": page(head_extra='<script src="https://cdn.example.org/x.js"></script>')})
        self.assertTrue(any("same-origin" in p for p in found))


class Artefacts(unittest.TestCase):
    def test_llms_txt_without_a_blockquote_is_reported(self):
        self.assertTrue(any("blockquote" in p for p in run({"llms.txt": "# TokitoUI\n\n## Docs\n\n- [a](https://ui.tokito.dev/): b\n"})))

    def test_a_bad_sitemap_is_reported(self):
        self.assertTrue(any("sitemap.xml" in p for p in run({"sitemap.xml": "<urlset>"})))

    def test_robots_needs_a_sitemap_line(self):
        self.assertTrue(any("Sitemap" in p for p in run({"robots.txt": "User-agent: *\n"})))

    def test_an_orphan_asset_is_reported(self):
        self.assertTrue(any("nothing refers" in p for p in run({"assets/orphan-eeeeeeeeee.png": png(1, 1)})))

    def test_a_missing_gzip_copy_is_reported(self):
        self.assertTrue(any("no .gz copy" in p for p in run(gz=False)))

    def test_a_wrong_gzip_copy_is_reported(self):
        self.assertTrue(any("does not decompress" in p for p in run({"robots.txt.gz": gzip.compress(b"other")})))


class Stylesheet(unittest.TestCase):
    FACE = "@font-face{font-family:Inter;src:url(/assets/inter-eeeeeeeeee.ttf) format(\"truetype\");font-display:swap}\n"

    def css(self, rules, face=FACE):
        return {"assets/site-aaaaaaaaaa.css": face + "".join(theme(f".t{i}") for i in range(8)) + rules}

    def test_a_hard_coded_size_is_reported(self):
        self.assertTrue(any("hard-coded 14px" in p for p in run(self.css(".card{padding:14px}"))))

    def test_the_hairline_is_allowed(self):
        self.assertEqual(run(self.css(".a{width:1px;margin:-1px}")), [])

    def test_a_breakpoint_in_a_media_query_is_allowed(self):
        self.assertEqual(run(self.css("@media (max-width:639px){.a{color:red}}")), [])

    def test_a_custom_property_may_hold_a_length(self):
        self.assertEqual(run(self.css(":root{--x:4px;--ring-width:2px;--y:0 0 8px rgba(0,0,0,.2)}\n[data-theme=dark]{--z:12px}\n")), [])

    def test_a_rule_beside_a_custom_property_is_still_checked(self):
        found = run(self.css(".a{--x:4px;margin:4px}\n"))
        self.assertTrue(any("hard-coded 4px" in p for p in found))

    def test_a_rule_with_a_hard_coded_size_is_reported(self):
        self.assertTrue(any("hard-coded 4px" in p for p in run(self.css(".a{margin:4px}\n"))))

    def test_a_missing_font_face_is_reported(self):
        self.assertTrue(any("no @font-face" in p for p in run(self.css("a{color:red}", face=""))))

    def test_a_font_that_does_not_swap_is_reported(self):
        face = self.FACE.replace("font-display:swap", "font-display:block")
        self.assertTrue(any("font-display:swap" in p for p in run(self.css("a{color:red}", face=face))))

    def test_a_missing_font_file_is_reported(self):
        self.assertTrue(any("does not exist" in p for p in run({**self.css("a{color:red}"), "assets/inter-eeeeeeeeee.ttf": None})))


class LibraryRefs(unittest.TestCase):
    def check(self, ref, text):
        with tempfile.TemporaryDirectory() as tmp:
            root, dist = Path(tmp) / "root", Path(tmp) / "dist"
            (root / "site/src").mkdir(parents=True)
            (root / "site/src/config.rs").write_text(f'pub const LIB_REF: &str = "{ref}";\n')
            dist.mkdir()
            (dist / "llms.txt").write_text(text)
            return check_site.check_library_refs(dist, root)

    def test_a_tag_link_is_reported_while_the_ref_is_master(self):
        found = self.check("master", "[Source](https://github.com/TokitoAI/ui/blob/v1.0.0/README.md)\n")
        self.assertEqual(len(found), 1)

    def test_a_tag_in_an_install_line_is_reported(self):
        self.assertEqual(len(self.check("master", 'tokito_ui = { git = "x", tag = "v1.0.0" }\n')), 1)

    def test_master_links_pass(self):
        self.assertEqual(self.check("master", "[Source](https://github.com/TokitoAI/ui/blob/master/README.md)\n"), [])

    def test_a_tag_ref_is_left_to_the_release_step(self):
        self.assertEqual(self.check("v1.0.0", "[Source](https://github.com/TokitoAI/ui/blob/v1.0.0/README.md)\n"), [])


class ReleaseTag(unittest.TestCase):
    def release(self, tag):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        dist = Path(tmp.name)
        (dist / "release.json").write_text(json.dumps({"tag": tag, "wasm": "assets/a.wasm"}))
        return dist

    def test_a_matching_tag_passes(self):
        self.assertEqual(check_site.check_release_tag(self.release("site-v1.0.0"), "site-v1.0.0"), [])

    def test_a_dev_build_is_reported_when_a_tag_is_expected(self):
        problems = check_site.check_release_tag(self.release("dev"), "site-v1.0.0")
        self.assertEqual(len(problems), 1)
        self.assertIn("'dev'", problems[0])

    def test_a_missing_release_file_is_reported(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.assertEqual(check_site.check_release_tag(Path(tmp.name), "site-v1.0.0"), ["release.json: missing"])


class Tree(unittest.TestCase):
    def test_a_symlink_is_reported(self):
        with tempfile.TemporaryDirectory() as root:
            build(root)
            os.symlink("index.html", Path(root) / "alias.html")
            self.assertTrue(any("alias.html" in p for p in check_site.run(root)))


class Contrast(unittest.TestCase):
    def test_low_contrast_is_reported(self):
        css = "".join(theme(f".t{i}") for i in range(7)) + theme(".bad", fg="#cccccc")
        self.assertTrue(any("--fg on --bg" in p for p in run({"assets/site-aaaaaaaaaa.css": css})))

    def test_a_missing_theme_block_is_reported(self):
        self.assertTrue(any("8 theme blocks" in p for p in run({"assets/site-aaaaaaaaaa.css": theme(".only")})))


class Budgets(unittest.TestCase):
    def test_an_oversized_css_is_reported(self):
        css = "".join(theme(f".t{i}") for i in range(8)) + "a{}" * 20000
        self.assertTrue(any("budget" in p for p in run({"assets/site-aaaaaaaaaa.css": css})))

    def test_an_oversized_wasm_is_reported(self):
        original = check_site.WASM_GZIP_BUDGET
        check_site.WASM_GZIP_BUDGET = 10
        try:
            found = run({"assets/tokito_ui_site_bg-dddddddddd.wasm": b"\0asm\1\0\0\0" + os.urandom(5000)})
        finally:
            check_site.WASM_GZIP_BUDGET = original
        self.assertTrue(any(".wasm.gz" in p for p in found))

    def test_an_oversized_og_image_is_reported(self):
        big = png(1200, 630) + b"\0" * 250_000
        self.assertTrue(any("og.png" in p and "budget" in p for p in run({"og.png": big})))


if __name__ == "__main__":
    unittest.main()
