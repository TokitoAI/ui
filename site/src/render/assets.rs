//! Writes `dist/`: hashes and renames the assets, writes every generated file and the gzip copies.
use super::{css, html, jsonld, llms, markdown, sitemap};
use crate::config::{BASE_URL, LIB_REF};
use crate::content::Content;
use flate2::{write::GzEncoder, Compression};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// The names of the hashed files in `assets/`.
#[derive(Clone, Debug)]
pub struct Built {
    /// The stylesheet.
    pub css: String,
    /// The boot script.
    pub boot: String,
    /// The wasm-bindgen glue.
    pub glue: String,
    /// The WebAssembly file.
    pub wasm: String,
}

/// What the generator needs to know.
pub struct Args {
    /// The folder with wasm-bindgen's output.
    pub pkg: PathBuf,
    /// Where `dist/` goes.
    pub out: PathBuf,
    /// The site tag, or `dev`.
    pub tag: String,
    /// The date for the sitemap, as `YYYY-MM-DD`.
    pub lastmod: String,
}

/// The first ten hex characters of the content's sha256.
pub fn short_hash(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().take(5).map(|b| format!("{b:02x}")).collect()
}

/// The width and height in a PNG's header.
pub fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((w, h))
}

fn gzip(bytes: &[u8]) -> io::Result<Vec<u8>> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(bytes)?;
    encoder.finish()
}

fn write(root: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    let path = root.join(name);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes)
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Every PNG under `dir`, by its path without the extension, with the file's bytes.
fn pngs(dir: &Path, prefix: &str, out: &mut BTreeMap<String, Vec<u8>>) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        if path.is_dir() {
            pngs(&path, &format!("{prefix}{name}/"), out)?;
        } else if let Some(stem) = name.strip_suffix(".png") {
            out.insert(format!("{prefix}{stem}"), fs::read(&path)?);
        }
    }
    Ok(())
}

/// Writes the whole site.
pub fn generate(args: &Args) -> io::Result<()> {
    let root = repo_root();
    let site = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = &args.out;
    if out.exists() {
        fs::remove_dir_all(out)?;
    }
    fs::create_dir_all(out)?;

    let wasm_bytes = fs::read(args.pkg.join("tokito_ui_site_bg.wasm"))?;
    let wasm_name = format!("tokito_ui_site-{}_bg.wasm", short_hash(&wasm_bytes));
    let glue_source = fs::read_to_string(args.pkg.join("tokito_ui_site.js"))?;
    let glue_text = glue_source.replace("tokito_ui_site_bg.wasm", &wasm_name);
    let glue_name = format!("tokito_ui_site-{}.js", short_hash(glue_text.as_bytes()));
    let boot_source = fs::read_to_string(site.join("static/boot.js"))?;
    let boot_text = boot_source.replace("__GLUE__", &format!("/assets/{glue_name}"));
    let boot_name = format!("boot-{}.js", short_hash(boot_text.as_bytes()));
    // The library's own Inter, so the text version sets in the face the canvas draws with.
    let font_bytes = fs::read(root.join("src/assets/InterVar.ttf"))?;
    let font_name = format!("inter-{}.ttf", short_hash(&font_bytes));
    let css_text = css::stylesheet(&font_name);
    let css_name = format!("site-{}.css", short_hash(css_text.as_bytes()));
    let built = Built {
        css: css_name.clone(),
        boot: boot_name.clone(),
        glue: glue_name.clone(),
        wasm: wasm_name.clone(),
    };

    write(out, &format!("assets/{wasm_name}"), &wasm_bytes)?;
    write(out, &format!("assets/{glue_name}"), glue_text.as_bytes())?;
    write(out, &format!("assets/{boot_name}"), boot_text.as_bytes())?;
    write(out, &format!("assets/{css_name}"), css_text.as_bytes())?;
    write(out, &format!("assets/{font_name}"), &font_bytes)?;

    let mut images = BTreeMap::new();
    pngs(&root.join("docs/images"), "", &mut images)?;
    let mut sizes = html::ImageSizes::new();
    for (name, bytes) in &images {
        let size = png_size(bytes).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{name}.png is not a PNG"),
            )
        })?;
        sizes.insert(name.clone(), size);
        write(out, &format!("images/{name}.png"), bytes)?;
    }

    let content = Content::build();
    let graph = jsonld::script(&content);
    write(
        out,
        "index.html",
        html::index(&content, &built, &args.tag, &sizes, &graph).as_bytes(),
    )?;
    write(
        out,
        "404.html",
        html::not_found(&content, &built, &args.tag).as_bytes(),
    )?;
    write(out, "index.md", markdown::index(&content).as_bytes())?;
    write(out, "llms.txt", llms::llms(&content).as_bytes())?;
    let readme = fs::read_to_string(root.join("README.md"))?;
    let blocks = fs::read_to_string(root.join("docs/blocks.md"))?;
    write(
        out,
        "llms-full.txt",
        llms::llms_full(&content, &readme, &blocks).as_bytes(),
    )?;
    write(
        out,
        "sitemap.xml",
        sitemap::sitemap(&args.lastmod).as_bytes(),
    )?;
    write(out, "robots.txt", sitemap::robots().as_bytes())?;
    let release = serde_json::json!({ "tag": args.tag, "wasm": format!("assets/{wasm_name}") });
    write(
        out,
        "release.json",
        format!("{}\n", serde_json::to_string_pretty(&release)?).as_bytes(),
    )?;
    write(
        out,
        "favicon.svg",
        &fs::read(root.join("src/assets/tokito-mark.svg"))?,
    )?;
    write(
        out,
        "apple-touch-icon.png",
        &fs::read(site.join("assets/apple-touch-icon.png"))?,
    )?;
    write(out, "og.png", &fs::read(site.join("assets/og.png"))?)?;

    gzip_copies(out)?;
    println!(
        "wrote {} for {BASE_URL} at {} (library {LIB_REF})",
        out.display(),
        args.tag
    );
    Ok(())
}

/// A gzip copy of every text and wasm file, for the server to send as it is.
fn gzip_copies(out: &Path) -> io::Result<()> {
    let mut files = Vec::new();
    collect(out, &mut files)?;
    files.sort();
    for path in files {
        let name = path.to_string_lossy();
        let compress = [
            "wasm", "js", "css", "html", "md", "txt", "xml", "json", "ttf",
        ]
        .iter()
        .any(|ext| name.ends_with(&format!(".{ext}")));
        if compress {
            let bytes = fs::read(&path)?;
            fs::write(format!("{name}.gz"), gzip(&bytes)?)?;
        }
    }
    Ok(())
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}
