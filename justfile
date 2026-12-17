# ui build recipes.
#
# CI calls these; it does not inline build logic of its own. That keeps the
# pipeline definition a thin caller, makes a CI migration mechanical rather than
# interpretive, and means `just ci` locally runs exactly what CI runs.
#
# CI runs on Linux only.

export CARGO_TERM_COLOR := "always"
export RUST_BACKTRACE := "1"

# The oldest Rust the crate supports, read from Cargo.toml so the two cannot drift.
rust_version := `sed -n 's/^rust-version = "\(.*\)"$/\1/p' Cargo.toml`

_default:
    @just --list --unsorted

# `check` is deliberately not part of `ci`: cargo check and cargo clippy keep
# separate build fingerprints, so running both type-checks the crate twice, and
# `clippy --all-targets` already covers everything check does.
# Everything CI runs.
ci: fmt-check docs-check scripts-test gallery-coverage clippy test doc msrv wasm wasm-time package

# The fast inner loop: what you want before pushing.
pre-push: fmt-check clippy test

# Formatting is clean.
fmt-check:
    cargo fmt --all -- --check

# Formats in place. Not part of any CI aggregate.
fmt:
    cargo fmt --all

# `--locked` matters here: without it clippy will quietly update Cargo.lock, and
# a later `--locked` command then passes against the rewritten lock, so a
# dependency drift lands with nothing failing.
# Lints, denying warnings.
clippy:
    cargo clippy --locked --all-targets -- -D warnings
    cargo clippy --locked --all-targets --all-features -- -D warnings

# Runs the whole suite, screenshot tests included, on software Vulkan when ~/.local/lavapipe/env.sh exists.
# Test suite.
test:
    #!/usr/bin/env bash
    set -eo pipefail
    if [[ -f "$HOME/.local/lavapipe/env.sh" ]]; then
        source "$HOME/.local/lavapipe/env.sh"
    fi
    export RUST_TEST_THREADS="${RUST_TEST_THREADS:-2}"
    cargo test --locked --all-features
    # The doctests again with default features: an example that needs a feature must say so, or this fails to build.
    cargo test --locked --doc

# Review the changed PNGs before committing them. Also rewrites docs/images.
snapshots:
    UPDATE_SNAPSHOTS=1 just test

# Rewrite the README and docs/blocks.md images in docs/images. Look at them before committing.
screenshots:
    #!/usr/bin/env bash
    set -eo pipefail
    if [[ -f "$HOME/.local/lavapipe/env.sh" ]]; then source "$HOME/.local/lavapipe/env.sh"; fi
    UPDATE_SNAPSHOTS=1 cargo test --locked --all-features --test blocks docs_images

# Broken intra-doc links are errors here, not warnings.
# Documentation builds clean.
doc:
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked
    RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --all-features

# Every public component that paints UI is called by the gallery (examples/gallery).
gallery-coverage:
    python3 scripts/check-gallery-coverage.py

# Links, images, naming and style in every Markdown file. Offline.
docs-check:
    python3 scripts/check-docs.py

# The same, and every external link must load. Needs the network; not part of ci.
docs-online:
    python3 scripts/check-docs.py --online

# The scripts' own tests.
scripts-test:
    python3 -W error -m unittest discover -s scripts -p 'test_*.py'

# Crate resolves without changing the lockfile. Fast local inner loop only.
check:
    cargo check --locked

# The oldest Rust the crate supports is `rust-version` in Cargo.toml. This builds
# the library on it, with and without every feature.
msrv:
    rustup toolchain install {{rust_version}} --profile minimal --no-self-update
    cargo +{{rust_version}} check --locked --lib
    cargo +{{rust_version}} check --locked --lib --all-features

# The library builds for the web, with every optional feature except the test harness.
wasm:
    #!/usr/bin/env bash
    set -euo pipefail
    rustup target add wasm32-unknown-unknown
    # Every feature in Cargo.toml except `default` and `testing` (which pulls in a native test harness), so a new feature cannot drift out of this check.
    features="$(awk '/^\[features\]/ {in_features=1; next} /^\[/ {in_features=0} in_features && /^[A-Za-z0-9_.+-]+[ \t]*=/ {name=$0; sub(/[ \t]*=.*/, "", name); if (name != "default" && name != "testing") {printf "%s%s", sep, name; sep=","}}' Cargo.toml)"
    test -n "$features"
    echo "wasm features: $features"
    cargo build --locked --lib --target wasm32-unknown-unknown
    cargo build --locked --lib --target wasm32-unknown-unknown --features "$features"

# `std::time::Instant::now()` and `SystemTime::now()` panic on wasm32-unknown-unknown, and `just wasm` only compiles, so this
# fails when `src/` names either. The library takes `web_time::Instant`, which is std's own type on native.
# The library reads the clock only through web_time.
wasm-time:
    python3 scripts/check-wasm-time.py
    python3 -W error -m unittest scripts/test_check_wasm_time.py

# The crates.io package holds only the library, its licences and its docs, and builds on its own.
package:
    #!/usr/bin/env bash
    set -euo pipefail
    listing="$(cargo package --locked --allow-dirty --list)"
    if grep -v -E '^(src/|licenses/|Cargo\.toml(\.orig)?$|Cargo\.lock$|README\.md$|CHANGELOG\.md$|LICENSE$|\.cargo_vcs_info\.json$)' <<<"$listing"; then
        echo "error: the files listed above do not belong in the crates.io package" >&2
        exit 1
    fi
    cargo package --locked --allow-dirty
