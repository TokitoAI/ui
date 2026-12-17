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

# Where cargo writes. CI sets CARGO_TARGET_DIR; the site recipes put their output under it.
target := env_var_or_default("CARGO_TARGET_DIR", "target")
site_out := target + "/site-out"

_default:
    @just --list --unsorted

# `check` is deliberately not part of `ci`: cargo check and cargo clippy keep
# separate build fingerprints, so running both type-checks the crate twice, and
# `clippy --all-targets` already covers everything check does.
# Everything CI runs.
ci: fmt-check docs-check scripts-test gallery-coverage clippy test doc msrv wasm wasm-time site package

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
    #!/usr/bin/env bash
    set -euo pipefail
    cargo clippy --locked --all-targets -- -D warnings
    cargo clippy --locked --all-targets --all-features -- -D warnings
    cargo clippy --locked -p tokito_ui_site --all-targets -- -D warnings
    # The site's web build is linted too, so its target has to be there before the `wasm` recipe adds it.
    rustup target add wasm32-unknown-unknown
    cargo clippy --locked -p tokito_ui_site --lib --target wasm32-unknown-unknown -- -D warnings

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

# `std::time::Instant::now()` and `SystemTime::now()` panic on wasm32-unknown-unknown, and `just wasm` only compiles.
# The library reads the clock only through web_time, which is std's own types on native.
wasm-time:
    python3 scripts/check-wasm-time.py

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

# The landing site (site/): built with TokitoUI, compiled to WebAssembly, plus its HTML text layer and SEO files.
site: site-dist site-check site-test

# wasm-bindgen-cli at the version in Cargo.lock and binaryen's wasm-opt, installed under the target directory.
site-tools:
    bash scripts/site-tools.sh

# Builds the site's wasm with the `site` profile, then wasm-bindgen and wasm-opt.
site-wasm: site-tools
    #!/usr/bin/env bash
    set -euo pipefail
    rustup target add wasm32-unknown-unknown
    bin="{{target}}/site-tools/bin"
    cargo build --locked -p tokito_ui_site --lib --target wasm32-unknown-unknown --profile site
    rm -rf "{{site_out}}/pkg"
    "$bin/wasm-bindgen" --target web --no-typescript --out-dir "{{site_out}}/pkg" "{{target}}/wasm32-unknown-unknown/site/tokito_ui_site.wasm"
    "$bin/wasm-opt" -Oz --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int --enable-mutable-globals --enable-reference-types --enable-multivalue "{{site_out}}/pkg/tokito_ui_site_bg.wasm" -o "{{site_out}}/pkg/tokito_ui_site_bg.opt.wasm"
    mv "{{site_out}}/pkg/tokito_ui_site_bg.opt.wasm" "{{site_out}}/pkg/tokito_ui_site_bg.wasm"

# Writes the deployable directory: pages, hashed assets, gzip copies, llms.txt, sitemap, release.json.
site-dist: site-wasm
    cargo run --locked -p tokito_ui_site --bin site-gen -- --pkg "{{site_out}}/pkg" --out "{{site_out}}/dist" --tag "${SITE_TAG:-dev}" --lastmod "$(git log -1 --format=%cs)"

# The built site follows the rules: HTML, meta, structured data, links, contrast, size budgets.
site-check:
    python3 scripts/check-site.py "{{site_out}}/dist"

# The site's own tests: content, generator and screenshots, on software Vulkan when lavapipe is installed.
site-test:
    #!/usr/bin/env bash
    set -eo pipefail
    if [[ -f "$HOME/.local/lavapipe/env.sh" ]]; then
        source "$HOME/.local/lavapipe/env.sh"
    fi
    export RUST_TEST_THREADS="${RUST_TEST_THREADS:-2}"
    cargo test --locked -p tokito_ui_site

# Review the changed PNGs in site/tests/snapshots and site/assets before committing them.
site-snapshots:
    UPDATE_SNAPSHOTS=1 just site-test

# Builds the site and serves it at http://127.0.0.1:8080/.
site-serve: site-dist
    python3 scripts/serve-site.py "{{site_out}}/dist"

# The browser audit: axe, keyboard and screenshots. Needs node and Playwright's browsers; Buildkite runs it in the Playwright image.
site-audit:
    #!/usr/bin/env bash
    set -euo pipefail
    dist="$(realpath "{{site_out}}/dist")"
    out="$PWD/ci-out/site-audit"
    cd site/audit && npm ci && node audit.mjs "$dist" "$out"
