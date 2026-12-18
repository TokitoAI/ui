//! `site-gen --pkg <dir> --out <dir> --tag <site-tag|dev> --lastmod <YYYY-MM-DD>`
//!
//! Writes the site, ready for a static file server, from the page copy and the wasm-bindgen output.
use std::path::PathBuf;
use tokito_ui_site::render::assets::{generate, Args};

fn parse() -> Result<Args, String> {
    let mut pkg = None;
    let mut out = None;
    let mut tag = None;
    let mut lastmod = None;
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(format!("{flag} needs a value"))?;
        match flag.as_str() {
            "--pkg" => pkg = Some(PathBuf::from(value)),
            "--out" => out = Some(PathBuf::from(value)),
            "--tag" => tag = Some(value),
            "--lastmod" => lastmod = Some(value),
            other => return Err(format!("unknown option {other}")),
        }
    }
    Ok(Args {
        pkg: pkg.ok_or("--pkg is required")?,
        out: out.ok_or("--out is required")?,
        tag: tag.ok_or("--tag is required")?,
        lastmod: lastmod.ok_or("--lastmod is required")?,
    })
}

fn main() {
    let args = match parse() {
        Ok(args) => args,
        Err(message) => {
            eprintln!("site-gen: {message}");
            eprintln!("usage: site-gen --pkg <dir> --out <dir> --tag <site-tag|dev> --lastmod <YYYY-MM-DD>");
            std::process::exit(2);
        }
    };
    if let Err(error) = generate(&args) {
        eprintln!("site-gen: {error}");
        std::process::exit(1);
    }
}
