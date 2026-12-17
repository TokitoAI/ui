#!/usr/bin/env bash
# Installs the two tools that turn the site's wasm into a shippable file, into
# <target>/site-tools/bin:
#   - wasm-bindgen-cli at exactly the wasm-bindgen version in Cargo.lock, because the
#     CLI and the library must match;
#   - wasm-opt from a pinned binaryen release, checked against a pinned sha256.
# It does nothing when both are already there.
set -euo pipefail

cd "$(dirname "$0")/.."
target="${CARGO_TARGET_DIR:-target}"
tools="$target/site-tools"
bin="$tools/bin"

BINARYEN_VERSION="version_134.a"
BINARYEN_SHA256="1d36402f83ccef82f7d53ed5cc4a1f55b73b4e9e141e469397cdcdc33d46f6dd"

mkdir -p "$bin"

bindgen_version="$(awk '/^name = "wasm-bindgen"$/ {getline; gsub(/[^0-9.]/, "", $0); print; exit}' Cargo.lock)"
test -n "$bindgen_version"
if [[ "$("$bin/wasm-bindgen" --version 2>/dev/null || true)" != "wasm-bindgen $bindgen_version" ]]; then
    echo "installing wasm-bindgen-cli $bindgen_version"
    if command -v cargo-binstall >/dev/null 2>&1; then
        cargo binstall --no-confirm --force --root "$tools" "wasm-bindgen-cli@$bindgen_version"
    else
        cargo install --locked --root "$tools" --version "=$bindgen_version" wasm-bindgen-cli
    fi
fi

if [[ ! -x "$bin/wasm-opt" || "$(cat "$tools/binaryen.version" 2>/dev/null || true)" != "$BINARYEN_VERSION" ]]; then
    echo "installing binaryen $BINARYEN_VERSION"
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    archive="binaryen-$BINARYEN_VERSION-x86_64-linux.tar.gz"
    curl --fail --silent --show-error --location --retry 3 \
        --output "$work/$archive" \
        "https://github.com/WebAssembly/binaryen/releases/download/$BINARYEN_VERSION/$archive"
    echo "$BINARYEN_SHA256  $work/$archive" | sha256sum --check --status \
        || { echo "error: $archive does not match the pinned sha256" >&2; exit 1; }
    tar -xzf "$work/$archive" -C "$work"
    install -m 0755 "$work/binaryen-$BINARYEN_VERSION/bin/wasm-opt" "$bin/wasm-opt"
    cp -r "$work/binaryen-$BINARYEN_VERSION/lib" "$tools/" 2>/dev/null || true
    echo "$BINARYEN_VERSION" > "$tools/binaryen.version"
fi

"$bin/wasm-bindgen" --version
"$bin/wasm-opt" --version
