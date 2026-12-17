#!/usr/bin/env python3
"""Self-tests for check-gallery-coverage.py: each way a name could pass without a
real gallery use must fail, and each real use must pass."""
import importlib.util
import os
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location(
    "coverage", os.path.join(HERE, "check-gallery-coverage.py")
)
coverage = importlib.util.module_from_spec(spec)
spec.loader.exec_module(coverage)

LIBRARY = """
pub fn lonely(ui: &mut Ui) {}
pub struct Panel;
impl Panel {
    pub fn new() -> Self { Self }
    pub fn show(self, ui: &mut Ui) { let _ = format!("{}", 1); }
}
"""
GALLERY_MAIN = "mod pages {\n    pub mod demo;\n}\n"


class Repository:
    """A throwaway repository with one library file and a gallery."""

    def __init__(self, tmp, demo):
        self.root = tmp
        self.write("src/components/family/mod.rs", LIBRARY)
        self.write("examples/gallery/main.rs", GALLERY_MAIN)
        self.write("examples/gallery/pages/demo.rs", demo)

    def write(self, path, text):
        full = os.path.join(self.root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w") as f:
            f.write(text)

    def missing(self):
        return [item.split(":")[1] for item in coverage.find_missing(self.root)]


class CoverageTests(unittest.TestCase):
    def check(self, demo, extra=None):
        with tempfile.TemporaryDirectory() as tmp:
            repo = Repository(tmp, demo)
            for path, text in (extra or {}).items():
                repo.write(path, text)
            return repo.missing()

    def test_calls_count(self):
        demo = "fn f(ui: &mut Ui) { c::lonely(ui); let _ = Panel::new().show(ui); }"
        self.assertEqual(self.check(demo), [])

    def test_unused_component_is_missing(self):
        self.assertEqual(sorted(self.check("fn f() {}")), ["Panel", "lonely"])

    def test_block_comment_is_not_a_use(self):
        demo = "/* lonely(ui); Panel::new() */ fn f() {}"
        self.assertEqual(sorted(self.check(demo)), ["Panel", "lonely"])

    def test_line_comment_and_string_are_not_a_use(self):
        demo = 'fn f() { // lonely(ui); Panel::new()\n let _ = "lonely(ui) Panel::new()"; }'
        self.assertEqual(sorted(self.check(demo)), ["Panel", "lonely"])

    def test_bare_word_is_not_a_use(self):
        demo = "fn f() { let lonely = 1; let Panel = 2; let _ = lonely + Panel; }"
        self.assertEqual(sorted(self.check(demo)), ["Panel", "lonely"])

    def test_method_and_definition_are_not_a_use(self):
        demo = "fn lonely(ui: &mut Ui) {} fn f(x: X) { x.lonely(1); }"
        self.assertEqual(sorted(self.check(demo)), ["Panel", "lonely"])

    def test_orphan_file_is_not_a_use(self):
        extra = {"examples/gallery/pages/orphan.rs": "fn f(ui: &mut Ui) { c::lonely(ui); Panel::new(); }"}
        self.assertEqual(sorted(self.check("fn f() {}", extra)), ["Panel", "lonely"])

    def test_blocks_only_use_is_not_a_use(self):
        extra = {"examples/blocks/main.rs": "fn f(ui: &mut Ui) { c::lonely(ui); Panel::new(); }"}
        self.assertEqual(sorted(self.check("fn f() {}", extra)), ["Panel", "lonely"])

    def test_block_catalog_reached_from_the_gallery_is_not_a_use(self):
        main = "#[path = \"../blocks/mod.rs\"]\nmod catalog;\n" + GALLERY_MAIN
        extra = {
            "examples/gallery/main.rs": main,
            "examples/blocks/mod.rs": "pub mod one;\n",
            "examples/blocks/one.rs": "fn f(ui: &mut Ui) { c::lonely(ui); Panel::new(); }",
        }
        self.assertEqual(sorted(self.check("fn f() {}", extra)), ["Panel", "lonely"])

    def test_module_through_a_path_attribute_counts(self):
        main = "#[path = \"extra/shown.rs\"]\nmod shown;\n"
        extra = {
            "examples/gallery/main.rs": main,
            "examples/gallery/extra/shown.rs": "fn f(ui: &mut Ui) { c::lonely(ui); Panel::new(); }",
        }
        self.assertEqual(self.check("fn f() {}", extra), [])

    def test_builder_after_nested_braces_is_found(self):
        library = """
pub struct Deep;
impl Deep {
    pub fn new() -> Self { if true { Self } else { Self } }
    fn helper() { let _ = match 1 { _ => { 2 } }; }
    pub fn show(self, ui: &mut Ui) {}
}
"""
        with tempfile.TemporaryDirectory() as tmp:
            repo = Repository(tmp, "fn f() {}")
            repo.write("src/components/family/mod.rs", library)
            self.assertEqual(repo.missing(), ["Deep"])

    def test_slot_type_without_new_is_not_a_component(self):
        library = "pub struct Slot;\nimpl Slot {\n    pub fn show(&mut self, ui: &mut Ui) {}\n}\n"
        with tempfile.TemporaryDirectory() as tmp:
            repo = Repository(tmp, "fn f() {}")
            repo.write("src/components/family/mod.rs", library)
            self.assertEqual(repo.missing(), [])


if __name__ == "__main__":
    unittest.main()
