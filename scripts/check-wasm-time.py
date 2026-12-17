#!/usr/bin/env python3
"""Fail when the library reads the clock in a way that panics on wasm32-unknown-unknown.

`std::time::Instant::now()` and `SystemTime::now()` panic in the browser, and
`just wasm` only compiles, so nothing else catches them. The library takes
`web_time::Instant`, which is std's own type on native. In `src/`, none of these may
appear (comments and string literals are removed first):

  - a std `Instant`, `SystemTime` or `UNIX_EPOCH` by path (`std::time::Instant`,
    `time::Instant`) or in a grouped import, nested or not (`use std::time::{Duration, Instant};`,
    `use std::{time::{Instant}};`). `UNIX_EPOCH.elapsed()` reads the clock too.
  - an alias of `std::time` (`use std::time as t;`, `use std::{time as t};`)
  - a glob import of `std::time`
  - `SystemTime::now`
  - a bare `Instant::now` in a file that does not import `Instant` from `web_time`

Usage: check-wasm-time.py [repository root]
"""
import os
import re
import sys

NOISE = re.compile(
    r'//[^\n]*|/\*.*?\*/|r(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'',
    re.DOTALL,
)
CLOCK = r"(?:Instant|SystemTime|UNIX_EPOCH)"
STD_PATH = re.compile(r"(?<!web_)\btime::" + CLOCK + r"\b")
STD_GROUP = re.compile(r"(?<!web_)\btime::\{[^}]*\b" + CLOCK + r"\b", re.DOTALL)
STD_ALIAS = re.compile(
    r"\bstd::(?:\{[^;]*?)?\btime\s+as\b|(?<!web_)\btime::\{[^}]*\bself\s+as\b", re.DOTALL
)
STD_GLOB = re.compile(r"\bstd::time::\*")
SYSTEM_NOW = re.compile(r"\bSystemTime::now\b")
BARE_NOW = re.compile(r"(?<![:\w])Instant::now\b")
WEB_IMPORT = re.compile(
    r"\buse\s+web_time::(?:Instant\b|\{[^}]*\bInstant\b[^}]*\})", re.DOTALL
)


def blank(match):
    """Keep newlines so reported line numbers stay right."""
    return "\n" * match.group(0).count("\n")


def violations(text):
    """Every offending `(line, what)` in one file's source."""
    code = NOISE.sub(blank, text)
    found = []

    def line_of(match):
        return code.count("\n", 0, match.start()) + 1

    for pattern, what in (
        (STD_PATH, "std clock item by path; use web_time"),
        (STD_GROUP, "std clock item in a grouped import; import it from web_time"),
        (STD_ALIAS, "alias of std::time hides what is read; import Instant from web_time"),
        (STD_GLOB, "glob import of std::time; import Duration by name"),
        (SYSTEM_NOW, "SystemTime::now panics on wasm32"),
    ):
        found += [(line_of(m), what) for m in pattern.finditer(code)]
    if not WEB_IMPORT.search(code):
        found += [
            (line_of(m), "Instant::now without `use web_time::Instant`")
            for m in BARE_NOW.finditer(code)
        ]
    return sorted(found)


def main(root):
    failures = []
    for folder, _, names in os.walk(os.path.join(root, "src")):
        for name in sorted(names):
            if not name.endswith(".rs"):
                continue
            path = os.path.join(folder, name)
            with open(path, encoding="utf-8") as handle:
                for line, what in violations(handle.read()):
                    failures.append(f"{os.path.relpath(path, root)}:{line}: {what}")
    for failure in sorted(failures):
        print(failure, file=sys.stderr)
    if failures:
        print(
            "error: src/ must not read the clock through std, which panics on wasm32;"
            " use web_time::Instant",
            file=sys.stderr,
        )
        return 1
    print("wasm time: src/ reads the clock only through web_time")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1] if len(sys.argv) > 1 else "."))
