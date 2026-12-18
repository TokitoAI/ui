//! Reads the library's version from the root manifest, so the structured data states the version
//! the checkout holds and nobody types it twice.
use std::fs;

fn main() {
    println!("cargo:rerun-if-changed=../Cargo.toml");
    let manifest = fs::read_to_string("../Cargo.toml").expect("the root Cargo.toml is readable");
    let version = manifest
        .lines()
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
        .expect("the root Cargo.toml has a package version");
    println!("cargo:rustc-env=TOKITO_UI_VERSION={version}");
}
