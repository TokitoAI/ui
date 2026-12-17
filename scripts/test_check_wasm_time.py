#!/usr/bin/env python3
"""Self-tests for check-wasm-time.py: each way std's clock could reach src/ must
fail, and each sound use must pass."""
import contextlib
import importlib.util
import io
import os
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location(
    "wasm_time", os.path.join(HERE, "check-wasm-time.py")
)
wasm_time = importlib.util.module_from_spec(spec)
spec.loader.exec_module(wasm_time)

WEB = "use web_time::Instant;\n"


class Violations(unittest.TestCase):
    def fails(self, source):
        self.assertTrue(wasm_time.violations(source), source)

    def passes(self, source):
        self.assertEqual(wasm_time.violations(source), [], source)

    def test_a_path_to_the_std_instant_fails(self):
        self.fails("fn f() { let _ = std::time::Instant::now(); }")
        self.fails("fn f(_: std::time::Instant) {}")

    def test_an_import_of_the_std_instant_fails(self):
        self.fails("use std::time::Instant;\nfn f() { Instant::now(); }")
        self.fails("use std::time::{Duration, Instant};")
        self.fails("use std::time::{\n    Duration,\n    Instant,\n};")
        self.fails("use std::time::{Duration, SystemTime};")
        self.fails("use std::time;\nfn f(_: time::Instant) {}")

    def test_a_nested_group_import_fails_wherever_it_is(self):
        self.fails("use std::{time::{Instant}};")
        self.fails("use std::{time::{Duration, SystemTime}};")
        self.fails(WEB + "mod m {\n    use std::{\n        time::{Duration, Instant},\n    };\n}")

    def test_an_alias_of_std_time_fails(self):
        self.fails("use std::time as t;\nfn f() { let _ = t::Instant::now(); }")
        self.fails("use std::{time as t};")
        self.fails("use std::{io, time as t};")
        self.passes("fn f(time: f64) -> f32 { time as f32 }")
        self.fails(WEB + "use std::time::{self as t};")

    def test_the_std_epoch_fails_because_elapsed_reads_the_clock(self):
        self.fails("fn f() { let _ = std::time::UNIX_EPOCH.elapsed(); }")
        self.fails("use std::time::UNIX_EPOCH;")
        self.fails("use std::time::{Duration, UNIX_EPOCH};")
        self.fails(WEB + "use std::{time::{UNIX_EPOCH}};")

    def test_a_glob_import_of_std_time_fails(self):
        self.fails("use std::time::*;")

    def test_system_time_now_fails(self):
        self.fails("fn f() { let _ = std::time::SystemTime::now(); }")
        self.fails("use web_time::Instant;\nfn f() { SystemTime::now(); }")

    def test_a_bare_instant_now_needs_the_web_time_import(self):
        self.fails("fn f() { let _ = Instant::now(); }")
        self.fails("use some::Instant;\nfn f() { let _ = Instant::now(); }")

    def test_the_web_time_instant_passes(self):
        self.passes(WEB + "fn f() { let _ = Instant::now(); }")
        self.passes("use web_time::{Duration, Instant};\nfn f() { Instant::now(); }")
        self.passes("fn f() { let _ = web_time::Instant::now(); }")
        self.passes("fn f(_: web_time::SystemTime) {}")

    def test_durations_are_not_clock_reads(self):
        self.passes("use std::time::Duration;\nconst D: Duration = Duration::ZERO;")
        self.passes("use std::time::{self, Duration};\nfn f(_: time::Duration) {}")
        self.passes("use web_time::{Duration, UNIX_EPOCH};")
        self.passes("fn f() { let _ = web_time::UNIX_EPOCH.elapsed(); }")

    def test_prose_and_strings_are_not_code(self):
        self.passes("// std::time::Instant::now() panics\nfn f() {}")
        self.passes("/// Uses `std::time::Instant`.\nfn f() {}")
        self.passes("/* SystemTime::now() */ fn f() {}")
        self.passes('fn f() { let _ = "std::time::Instant"; }')
        self.passes('fn f() { let _ = r#"SystemTime::now"#; }')

    def test_a_quote_char_does_not_hide_the_rest_of_the_file(self):
        self.fails("fn f(c: char) { let _ = c == '\"'; std::time::Instant::now(); }")

    def test_a_violation_reports_its_line(self):
        found = wasm_time.violations("fn a() {}\n\n/* x\ny */\nuse std::time::Instant;")
        self.assertEqual([line for line, _ in found], [5])


class Tree(unittest.TestCase):
    def run_main(self, files):
        with tempfile.TemporaryDirectory() as root:
            for name, text in files.items():
                path = os.path.join(root, name)
                os.makedirs(os.path.dirname(path), exist_ok=True)
                with open(path, "w", encoding="utf-8") as handle:
                    handle.write(text)
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(
                io.StringIO()
            ):
                return wasm_time.main(root)

    def test_a_clean_tree_passes(self):
        self.assertEqual(self.run_main({"src/a/b.rs": WEB + "fn f() { Instant::now(); }"}), 0)

    def test_a_nested_offender_fails(self):
        self.assertEqual(
            self.run_main({"src/a/b.rs": "use std::time::Instant;"}), 1
        )

    def test_only_src_is_checked(self):
        files = {"src/a.rs": "fn f() {}", "examples/g.rs": "use std::time::SystemTime;"}
        self.assertEqual(self.run_main(files), 0)


if __name__ == "__main__":
    unittest.main()
