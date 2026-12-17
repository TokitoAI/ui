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
IMPORTS = "use tokito_ui::components as c;\nuse tokito_ui::components::*;\n"
GALLERY_MAIN = """mod pages {
    pub mod demo;
}
fn ui(&mut self) {
    let pages = ["Demo"];
    match self.page {
        0 => self.demo(ui),
        _ => unreachable!(),
    }
}
"""


class Repository:
    """A throwaway repository with one library file and a gallery."""

    def __init__(self, tmp, demo):
        self.root = tmp
        self.write("src/components/family/mod.rs", LIBRARY)
        self.write("examples/gallery/main.rs", GALLERY_MAIN)
        self.write("examples/gallery/pages/demo.rs", IMPORTS + demo)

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
            "examples/gallery/extra/shown.rs": IMPORTS + "fn f(ui: &mut Ui) { c::lonely(ui); Panel::new(); }",
        }
        self.assertEqual(self.check("fn f() {}", extra), [])

    def test_code_behind_cfg_any_is_not_a_use(self):
        demo = "#[cfg(any())]\nfn dead(ui: &mut Ui) { c::lonely(ui); Panel::new(); }\nfn f() {}"
        self.assertEqual(sorted(self.check(demo)), ["Panel", "lonely"])

    def test_cfg_any_with_a_block_and_following_code(self):
        demo = (
            "#[cfg(any())]\nmod dead { fn g(ui: &mut Ui) { c::lonely(ui); } }\n"
            "fn f(ui: &mut Ui) { let _ = Panel::new().show(ui); }"
        )
        self.assertEqual(self.check(demo), ["lonely"])

    def test_cfg_all_with_an_empty_any_is_off(self):
        demo = (
            '#[cfg(all(any(), feature = "x"))]\n'
            "fn dead(ui: &mut Ui) { c::lonely(ui); Panel::new(); }\nfn f() {}"
        )
        self.assertEqual(sorted(self.check(demo)), ["Panel", "lonely"])

    def test_cfg_not_of_an_empty_all_is_off(self):
        demo = "#[cfg(not(all()))]\nfn dead(ui: &mut Ui) { c::lonely(ui); Panel::new(); }\nfn f() {}"
        self.assertEqual(sorted(self.check(demo)), ["Panel", "lonely"])

    def test_cfg_that_can_be_on_still_counts(self):
        demo = (
            '#[cfg(all(feature = "x"))]\nfn a(ui: &mut Ui) { c::lonely(ui); }\n'
            "#[cfg(not(any()))]\nfn b(ui: &mut Ui) { let _ = Panel::new().show(ui); }"
        )
        self.assertEqual(self.check(demo), [])

    def test_a_local_struct_with_the_same_name_is_not_a_use(self):
        demo = (
            "struct Panel;\nimpl Panel { fn new() -> Self { Self } fn show(self, ui: &mut Ui) {} }\n"
            "fn f(ui: &mut Ui) { c::lonely(ui); let _ = Panel::new().show(ui); }"
        )
        self.assertEqual(self.check(demo), ["Panel"])

    def test_a_local_enum_with_the_same_name_is_not_a_use(self):
        demo = "enum Panel { A }\nfn f(ui: &mut Ui) { c::lonely(ui); let _ = Panel::new(); }"
        self.assertEqual(self.check(demo), ["Panel"])

    def test_macro_rules_body_is_not_a_use(self):
        demo = "macro_rules! m { () => { c::lonely(ui); Panel::new(); }; }\nfn f() {}"
        self.assertEqual(sorted(self.check(demo)), ["Panel", "lonely"])

    def test_a_macro_invocation_outside_the_definition_is_a_use(self):
        demo = "macro_rules! m { () => { 1 }; }\nfn f(ui: &mut Ui) { c::lonely(ui); let _ = Panel::new().show(ui); }"
        self.assertEqual(self.check(demo), [])

    def test_a_path_that_is_not_tokito_ui_is_not_a_use(self):
        demo = "fn f(ui: &mut Ui) { other::lonely(ui); other::Panel::new(); }"
        self.assertEqual(sorted(self.check(demo)), ["Panel", "lonely"])

    def test_a_full_tokito_ui_path_is_a_use(self):
        demo = "fn f(ui: &mut Ui) { tokito_ui::components::lonely(ui); let _ = tokito_ui::components::Panel::new().show(ui); }"
        self.assertEqual(self.check(demo), [])

    def test_a_local_function_with_the_same_name_is_not_a_use(self):
        extra = {"examples/gallery/pages/demo.rs": "fn lonely(ui: &mut Ui) {}\nfn f(ui: &mut Ui) { lonely(ui); }"}
        self.assertEqual(sorted(self.check("fn f() {}", extra)), ["Panel", "lonely"])

    def test_a_bare_call_needs_an_import_from_tokito_ui(self):
        extra = {"examples/gallery/pages/demo.rs": "fn f(ui: &mut Ui) { lonely(ui); Panel::new(); }"}
        self.assertEqual(sorted(self.check("fn f() {}", extra)), ["Panel", "lonely"])

    def test_a_named_import_makes_a_bare_call_a_use(self):
        extra = {
            "examples/gallery/pages/demo.rs": "use tokito_ui::components::{lonely, Panel};\n"
            "fn f(ui: &mut Ui) { lonely(ui); let _ = Panel::new().show(ui); }"
        }
        self.assertEqual(self.check("fn f() {}", extra), [])

    def test_a_page_declared_but_not_in_the_navigation_fails(self):
        main = GALLERY_MAIN.replace("pub mod demo;", "pub mod demo;\n    pub mod orphan;")
        extra = {
            "examples/gallery/main.rs": main,
            "examples/gallery/pages/orphan.rs": "fn f() {}",
        }
        demo = "fn f(ui: &mut Ui) { c::lonely(ui); let _ = Panel::new().show(ui); }"
        self.assertEqual(self.check(demo, extra), ["page-orphan"])

    def test_a_page_in_the_list_but_never_drawn_fails(self):
        main = GALLERY_MAIN.replace("0 => self.demo(ui),", "")
        demo = "fn f(ui: &mut Ui) { c::lonely(ui); let _ = Panel::new().show(ui); }"
        self.assertEqual(self.check(demo, {"examples/gallery/main.rs": main}), ["page-demo"])

    def test_a_page_drawn_but_missing_from_the_list_fails(self):
        main = GALLERY_MAIN.replace('["Demo"]', "[]")
        demo = "fn f(ui: &mut Ui) { c::lonely(ui); let _ = Panel::new().show(ui); }"
        self.assertEqual(self.check(demo, {"examples/gallery/main.rs": main}), ["page-demo"])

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
