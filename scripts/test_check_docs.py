#!/usr/bin/env python3
"""Self-tests for check-docs.py: each way a document could break the rules must
be reported, and each way it can follow them must pass."""
import importlib.util
import os
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("check_docs", os.path.join(HERE, "check-docs.py"))
check_docs = importlib.util.module_from_spec(spec)
spec.loader.exec_module(check_docs)

PNG = b"\x89PNG\r\n\x1a\n"


def run(files, online=False, sizes=None):
    """Check a temporary tree. `files` maps a path to text, or to bytes."""
    with tempfile.TemporaryDirectory() as root:
        for rel, content in files.items():
            path = os.path.join(root, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            mode = "wb" if isinstance(content, bytes) else "w"
            with open(path, mode, **({} if mode == "wb" else {"newline": "", "encoding": "utf-8"})) as handle:
                handle.write(content)
        for rel, size in (sizes or {}).items():
            with open(os.path.join(root, rel), "ab") as handle:
                handle.write(b"\0" * size)
        return check_docs.check(root, online=online)


def doc(body):
    return "# Title\n\n" + body + "\n"


class Links(unittest.TestCase):
    def test_a_good_tree_passes(self):
        self.assertEqual(run({"README.md": doc("See [guide](docs/guide.md#setup).\n"), "docs/guide.md": doc("## Setup\n")}), [])

    def test_a_broken_relative_link_is_reported(self):
        found = run({"README.md": doc("[gone](docs/gone.md)")})
        self.assertEqual(found, ["README.md:3: the link target docs/gone.md does not exist"])

    def test_a_directory_link_passes(self):
        self.assertEqual(run({"README.md": doc("[src](src/)"), "src/lib.rs": ""}), [])

    def test_a_bad_anchor_is_reported(self):
        found = run({"README.md": doc("[x](other.md#nope)"), "other.md": doc("## Real\n")})
        self.assertEqual(found, ["README.md:3: no heading in other.md matches the anchor #nope"])

    def test_a_bad_anchor_in_the_same_file_is_reported(self):
        self.assertEqual(run({"README.md": doc("[x](#nope)")}), ["README.md:3: no heading matches the anchor #nope"])

    def test_anchors_follow_github_slugs_and_duplicates(self):
        other = doc("## Same\n\n## Same\n\n## Setup: `just ci`\n")
        body = "[a](other.md#same) [b](other.md#same-1) [c](other.md#setup-just-ci)"
        self.assertEqual(run({"README.md": doc(body), "other.md": other}), [])
        self.assertEqual(len(run({"README.md": doc("[d](other.md#same-2)"), "other.md": other})), 1)

    def test_an_allowed_host_passes(self):
        self.assertEqual(run({"README.md": doc("[tokito](https://tokito.dev/security/)")}), [])

    def test_a_disallowed_host_names_the_fix(self):
        found = run({"README.md": doc("[x](https://example.com/a)")})
        self.assertEqual(len(found), 1)
        self.assertIn("add it to ALLOWED after `just docs-online` shows it loads", found[0])

    def test_an_allowed_prefix_stops_at_a_path_boundary(self):
        self.assertEqual(len(run({"README.md": doc("[x](https://github.com/emilk/egui_kittest)")})), 1)
        self.assertEqual(run({"README.md": doc("[x](https://github.com/emilk/egui/issues/1)")}), [])

    def test_http_is_reported(self):
        found = run({"README.md": doc("[x](http://tokito.dev)")})
        self.assertEqual(found, ["README.md:3: only https:// links are allowed, found http://tokito.dev"])

    def test_an_absolute_link_to_a_repository_file_is_reported_in_markdown_but_not_in_templates(self):
        found = run({"README.md": doc("[x](https://github.com/TokitoAI/ui/blob/master/src/lib.rs)")})
        self.assertIn("use a relative link", found[0])
        for page in ("pull/1", "issues/2", "compare/v1.0.0...HEAD", "releases/tag/v1.0.0"):
            self.assertEqual(run({"README.md": doc(f"[x](https://github.com/TokitoAI/ui/{page})")}), [], page)
        template = "contact_links:\n  - url: https://github.com/TokitoAI/ui/security/policy\n"
        self.assertEqual(run({".github/ISSUE_TEMPLATE/config.yml": template}), [])

    def test_a_comma_in_an_unquoted_flow_value_is_reported(self):
        path = ".github/ISSUE_TEMPLATE/feature.yml"
        bad = "body:\n  - attributes: { label: What, description: The screen, and what it does. }\n"
        found = run({path: bad})
        self.assertEqual(len(found), 1)
        apostrophe = "body:\n  - attributes: { label: Tried, description: What you've tried, and why it doesn't fit. }\n"
        self.assertEqual(len(run({path: apostrophe})), 1)
        self.assertIn("quote the text", found[0])
        self.assertIn(":2:", found[0])
        good = [
            'body:\n  - attributes: { label: What, description: "The screen, and what it does." }\n',
            "body:\n  - attributes: { label: What, description: 'The screen, and what it does.' }\n",
            "body:\n  - validations: { required: true }\n",
            "labels: [bug, feature]\n",
            "body:\n  - attributes: { label: What you've tried, description: They don't fit. }\n",
        ]
        for text in good:
            self.assertEqual(run({path: text}), [], text)

    def test_mailto_is_allowed_for_one_address(self):
        self.assertEqual(run({"README.md": doc("[a](mailto:hello@tokito.dev)")}), [])
        self.assertEqual(len(run({"README.md": doc("[a](mailto:someone@example.com)")})), 1)

    def test_reference_style_definitions_are_checked(self):
        found = run({"README.md": doc("[x][a]\n\n[a]: docs/gone.md\n[b]: https://example.com\n")})
        self.assertEqual(len(found), 2)

    def test_html_attributes_and_bare_urls_are_checked(self):
        found = run({"README.md": doc('<a href="gone.md">x</a>\n\nSee https://example.com/x.\n')})
        self.assertEqual(len(found), 2)

    def test_the_code_of_conduct_is_exempt_from_style_but_not_from_links(self):
        text = "Contact us \u2014 simply! [x](https://example.com/y)\n"
        found = run({"CODE_OF_CONDUCT.md": text})
        self.assertEqual(len(found), 1)
        self.assertIn("allow-list", found[0])

    def test_online_mode_reports_links_that_do_not_load(self):
        original = check_docs.fetch_status
        check_docs.fetch_status = lambda url: 404 if url.endswith("/gone") else 200
        try:
            found = run({"README.md": doc("[a](https://tokito.dev/gone) [b](https://tokito.dev/ok)")}, online=True)
        finally:
            check_docs.fetch_status = original
        self.assertEqual(found, ["README.md:3: https://tokito.dev/gone did not load (404)"])
        self.assertEqual(run({"README.md": doc("[a](https://tokito.dev/gone)")}), [])


class Leaks(unittest.TestCase):
    def test_the_brain_is_allowed_in_agents_md_only(self):
        self.assertEqual(run({"AGENTS.md": doc("Read ../tokito-brain/AGENTS.md.")}), [])
        found = run({"README.md": doc("Read tokito-brain.")})
        self.assertEqual(found, ["README.md:3: names the private brain repository"])

    def test_private_repositories_and_issues_are_reported(self):
        self.assertEqual(len(run({"README.md": doc("[x](https://github.com/TokitoAI/tokito)")})), 2)
        self.assertEqual(len(run({"README.md": doc("Fixed in tokito#785.")})), 1)
        self.assertEqual(run({"README.md": doc("[x](https://github.com/TokitoAI/ui)")}), [])

    def test_internal_names_are_reported_in_scripts_and_the_justfile(self):
        self.assertEqual(len(run({".buildkite/steps/run.sh": "# Infisical is listening\n"})), 1)
        self.assertEqual(len(run({"justfile": "# see tokito-infra\n"})), 1)
        self.assertEqual(run({".buildkite/steps/run.sh": "HOME=/home/build\n"}), [])

    def test_workflows_are_build_scripts_not_issue_forms(self):
        path = ".github/workflows/publish.yml"
        self.assertEqual(run({path: "run: cargo publish -p tokito_ui\n"}), [])
        self.assertEqual(len(run({path: "# see tokito-infra\n"})), 1)

    def test_a_home_directory_is_reported_in_markdown(self):
        self.assertEqual(len(run({"README.md": doc("Open /home/someone/x.")})), 1)


    def test_ai_model_names_are_reported_in_markdown_and_templates(self):
        for name in ("Claude", "Sonnet", "Opus", "Haiku", "GPT", "Codex", "Gemini", "ChatGPT"):
            found = run({"README.md": doc(f"Written with {name} today.")})
            self.assertEqual(found, [f"README.md:3: {name} names an AI model; public files do not"], name)
        self.assertEqual(len(run({".github/PULL_REQUEST_TEMPLATE.md": "# T\n\nAsk Claude.\n"})), 1)
        for text in ("GPT-4o", "Claude-3", "Gemini-Pro"):
            name = text.split("-")[0]
            found = run({"README.md": doc(f"We tried {text} once.")})
            self.assertEqual(found, [f"README.md:3: {name} names an AI model; public files do not"], text)
        self.assertEqual(run({"README.md": doc("The Opusculum and gptx are fine.")}), [])
        self.assertEqual(run({"CODE_OF_CONDUCT.md": "# Code\n\nClaude is named here.\n"}), [])


class GitIndex(unittest.TestCase):
    def git(self, root, *args):
        subprocess.run(["git", "-C", root, "-c", "user.name=t", "-c", "user.email=t@example.com", *args], check=True, capture_output=True)

    def test_only_tracked_and_staged_files_are_read_inside_a_git_checkout(self):
        with tempfile.TemporaryDirectory() as root:
            self.git(root, "init", "-q")
            with open(os.path.join(root, "README.md"), "w", encoding="utf-8") as handle:
                handle.write(doc("Fine."))
            with open(os.path.join(root, "scratch.md"), "w", encoding="utf-8") as handle:
                handle.write("not a heading\n")
            self.git(root, "add", "README.md")
            self.assertEqual(check_docs.check(root), [])
            self.git(root, "add", "scratch.md")
            self.assertEqual(len(check_docs.check(root)), 1)

    def test_a_tree_that_is_not_a_checkout_is_walked(self):
        self.assertEqual(len(run({"scratch.md": "not a heading\n"})), 1)


class Style(unittest.TestCase):
    def test_an_em_dash_is_reported_in_prose_and_allowed_in_a_code_span(self):
        self.assertEqual(len(run({"README.md": doc("Fast \u2014 and small.")})), 1)
        self.assertEqual(len(run({"README.md": doc("A range 1\u20139.")})), 1)
        self.assertEqual(run({"README.md": doc("The text `a \u2014 b` is code.")}), [])

    def test_banned_words_are_reported_whatever_the_case(self):
        for text in ("A robust thing.", "It SEAMLESSLY works.", "We leverage it.", "Let\u2019s go.", "Not just a, but b."):
            with self.subTest(text=text):
                self.assertEqual(len(run({"README.md": doc(text)})), 1)
        self.assertEqual(run({"README.md": doc("A strong thing, simplified.")}), [])

    def test_markers_exclamation_marks_and_emoji_are_reported(self):
        self.assertEqual(len(run({"README.md": doc("TODO write this.")})), 1)
        self.assertEqual(len(run({"README.md": doc("Great!")})), 1)
        self.assertEqual(len(run({"README.md": doc("Nice \U0001F680.")})), 1)
        self.assertEqual(run({"README.md": doc("![alt](a.png)\n\n<!-- a comment -->"), "a.png": PNG}), [])

    def test_prose_in_issue_templates_is_checked(self):
        self.assertEqual(len(run({".github/ISSUE_TEMPLATE/bug.yml": "description: A robust form\n"})), 1)

    def test_tokito_ui_in_prose_is_reported_and_in_backticks_is_not(self):
        found = run({"README.md": doc("Use tokito_ui here.")})
        self.assertEqual(found, ["README.md:3: write TokitoUI in prose; tokito_ui is for code"])
        self.assertEqual(run({"README.md": doc("Use `tokito_ui` here.")}), [])
        for text in ("Tokito UI is", "the tokito-ui crate", "Tokito-UI is"):
            with self.subTest(text=text):
                self.assertEqual(len(run({"README.md": doc(text)})), 1)
        self.assertEqual(run({"README.md": doc("TokitoUI is a library.")}), [])

    def test_link_targets_do_not_count_as_naming(self):
        self.assertEqual(run({"README.md": doc("[x](docs/tokito-ui.md)"), "docs/tokito-ui.md": doc("Text.")}), [])


class Structure(unittest.TestCase):
    def test_the_first_line_must_be_a_heading(self):
        self.assertEqual(len(run({"README.md": "Text first.\n\n# Title\n"})), 1)

    def test_one_h1_and_no_skipped_levels(self):
        self.assertEqual(len(run({"README.md": doc("# Second\n")})), 1)
        self.assertEqual(len(run({"README.md": doc("### Skipped\n")})), 1)
        self.assertEqual(run({"README.md": doc("## A\n\n### B\n\n## C\n")}), [])

    def test_a_hash_comment_in_a_fence_is_not_a_heading(self):
        self.assertEqual(run({"README.md": doc("```sh\n# comment\n```\n")}), [])

    def test_an_unclosed_fence_is_reported(self):
        found = run({"README.md": doc("```sh\necho hi\n")})
        self.assertEqual(found, ["README.md:3: this fence is never closed"])

    def test_a_fence_with_no_language_is_reported(self):
        found = run({"README.md": doc("```\necho hi\n```\n")})
        self.assertEqual(found, ["README.md:3: this fence has no language tag"])

    def test_a_longer_fence_may_hold_a_shorter_one(self):
        self.assertEqual(run({"README.md": doc("````markdown\n```sh\nx\n```\n````\n")}), [])

    def test_whitespace_rules(self):
        self.assertEqual(len(run({"README.md": doc("trailing ")})), 1)
        self.assertEqual(run({"README.md": "# Title\r\n\r\nText.\r\n"}), ["README.md:1: CRLF line endings"])
        self.assertEqual(len(run({"README.md": "# Title\n\nNo newline."})), 1)

    def test_the_code_of_conduct_and_templates_skip_structure(self):
        self.assertEqual(run({"CODE_OF_CONDUCT.md": "## Pledge\n\n```\nx\n```\n"}), [])
        self.assertEqual(run({".github/PULL_REQUEST_TEMPLATE.md": "## What\n\nText.\n"}), [])


class RustFences(unittest.TestCase):
    LIB = 'src/lib.rs'

    def test_a_rust_fence_outside_the_readme_is_reported(self):
        found = run({"docs/a.md": doc("```rust\nlet x = 1;\n```\n")})
        self.assertEqual(found, ["docs/a.md:3: Rust fences belong in README.md only, where the doctest compiles them"])

    def test_the_readme_needs_the_doctest_hook(self):
        readme = doc("```rust,no_run\nlet x = 1;\n```\n")
        self.assertEqual(len(run({"README.md": readme, self.LIB: "pub fn a() {}\n"})), 1)
        hook = '#[doc = include_str!("../README.md")]\nstruct ReadmeDoctests;\n'
        self.assertEqual(run({"README.md": readme, self.LIB: hook}), [])

    def test_rs_and_tilde_fences_are_rust_too(self):
        for fence in ("```rs\nlet x = 1;\n```\n", "~~~rs\nlet x = 1;\n~~~\n", "```Rust,no_run\nlet x = 1;\n```\n"):
            found = run({"docs/a.md": doc(fence)})
            self.assertEqual(len(found), 1, fence)
            self.assertIn("Rust fences belong in README.md only", found[0])

    def test_other_languages_are_fine_anywhere(self):
        self.assertEqual(run({"docs/a.md": doc("```toml\nx = 1\n```\n")}), [])


class Images(unittest.TestCase):
    PICTURE = (
        '<picture>\n  <source media="(prefers-color-scheme: dark)" srcset="docs/images/a-dark.png">\n'
        '  <img alt="A chart" src="docs/images/a.png">\n</picture>\n'
    )

    def files(self, readme, extra=None):
        files = {"README.md": doc(readme), "docs/images/a.png": PNG, "docs/images/a-dark.png": PNG}
        files.update(extra or {})
        return files

    def test_a_full_picture_passes(self):
        self.assertEqual(run(self.files(self.PICTURE)), [])

    def test_an_orphan_image_is_reported(self):
        found = run(self.files(self.PICTURE, {"docs/images/stray.png": PNG}))
        self.assertEqual(found, ["docs/images/stray.png:1: no Markdown file uses this image"])

    def test_a_reference_style_image_needs_alt_text(self):
        for image in ("![][a]", "![ ][a]"):
            found = run(self.files(self.PICTURE + f"\n{image}\n\n[a]: docs/images/a.png\n"))
            self.assertEqual(found, ["README.md:8: this image has no alt text"], image)
        self.assertEqual(run(self.files(self.PICTURE + "\n![A chart][a]\n\n[a]: docs/images/a.png\n")), [])

    def test_a_file_that_is_not_a_png_in_the_images_folder_is_reported(self):
        for name in ("docs/images/a.jpg", "docs/images/.DS_Store", "docs/images/blocks/notes.txt"):
            found = run(self.files(self.PICTURE, {name: b"x"}))
            self.assertEqual(found, [f"{name}:1: docs images are PNGs rendered by just screenshots; delete this file"], name)

    def test_a_new_png_is_not_an_orphan(self):
        self.assertEqual(run(self.files(self.PICTURE, {"docs/images/a.new.png": PNG})), [])

    def test_an_image_over_budget_is_reported(self):
        readme = self.PICTURE + "\n![hero](docs/images/hero-dark.png)\n"
        found = run(self.files(readme, {"docs/images/hero-dark.png": PNG}), sizes={"docs/images/hero-dark.png": 350_001})
        self.assertEqual(len(found), 1)
        self.assertIn("over this image's budget of 350000", found[0])

    def test_the_total_budget_is_checked(self):
        found = run(self.files(self.PICTURE), sizes={"docs/images/a.png": 1_400_000, "docs/images/a-dark.png": 1_400_000})
        self.assertEqual(len(found), 1)
        self.assertIn("over the budget of 2500000", found[0])

    def test_missing_alt_text_is_reported(self):
        self.assertEqual(len(run({"README.md": doc("![](a.png)"), "a.png": PNG})), 1)
        self.assertEqual(len(run({"README.md": doc('<img src="a.png">'), "a.png": PNG})), 1)
        self.assertEqual(len(run({"README.md": doc('<img alt=" " src="a.png">'), "a.png": PNG})), 1)

    def test_a_picture_needs_a_dark_source_and_an_img(self):
        light_only = '<picture>\n  <img alt="A chart" src="docs/images/a.png">\n</picture>\n'
        found = run(self.files(light_only))
        self.assertTrue(any("no <source" in line for line in found))
        no_img = '<picture>\n  <source media="(prefers-color-scheme: dark)" srcset="docs/images/a-dark.png">\n</picture>\n'
        self.assertTrue(any("no <img>" in line for line in run(self.files(no_img))))


if __name__ == "__main__":
    unittest.main()
