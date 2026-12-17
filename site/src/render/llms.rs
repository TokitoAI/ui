//! `llms.txt` and `llms-full.txt`, after https://llmstxt.org/.
use super::markdown;
use crate::catalog::BlockId;
use crate::config::{BASE_URL, LIB_REF, REPO};
use crate::content::{components_total, Content};

fn blob(path: &str) -> String {
    format!("{REPO}/blob/{LIB_REF}/{path}")
}

/// `llms.txt`.
pub fn llms(_c: &Content) -> String {
    let components = components_total();
    let blocks = BlockId::ALL.len();
    let components_dir = format!("{REPO}/tree/{LIB_REF}/src/components");
    let examples = format!("{REPO}/tree/{LIB_REF}/examples");
    format!(
        "# TokitoUI\n\n\
> TokitoUI is a component library for egui 0.38, the immediate-mode GUI library for Rust. It has {components} components in six families, {blocks} example screens, one theme value with four presets, and keyboard and screen reader support through AccessKit. MIT licence. The crate is `tokito_ui`.\n\n\
TokitoUI is part of Tokito, a desktop app for designing circuit boards. It is not on crates.io yet; install it as a Git dependency, as the README shows. It needs Rust 1.95 or newer.\n\n\
## Docs\n\n\
- [This page as Markdown]({BASE_URL}/index.md): what TokitoUI is, the components, theming, accessibility and the FAQ\n\
- [README]({readme}): install, quick start, theming, components, blocks, accessibility and testing\n\
- [Blocks]({blocks_md}): the {blocks} example screens and their actions\n\
- [Changelog]({changelog}): changes by version\n\
- [Contributing]({contributing}): setup, tests and pull requests\n\n\
## Source\n\n\
- [Components]({components_dir}): one folder per family\n\
- [Tokens]({tokens}): the theme type and its four presets\n\
- [Examples]({examples}): the gallery and the blocks\n\n\
## Optional\n\n\
- [Full text]({BASE_URL}/llms-full.txt): this page, the README and the blocks guide in one file\n\
- [Tokito](https://tokito.dev): the desktop app TokitoUI was built for\n",
        readme = blob("README.md"),
        blocks_md = blob("docs/blocks.md"),
        changelog = blob("CHANGELOG.md"),
        contributing = blob("CONTRIBUTING.md"),
        components_dir = components_dir,
        tokens = blob("src/tokens.rs"),
        examples = examples,
    )
}

/// A Markdown file from the repository with images dropped and relative links made absolute.
///
/// `dir` is the file's folder relative to the repository root, `""` for the root.
fn repo_markdown(text: &str, dir: &str) -> String {
    let mut out = Vec::new();
    let mut in_fence = false;
    let mut in_html = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            out.push(line.to_owned());
            continue;
        }
        if in_fence {
            out.push(line.to_owned());
            continue;
        }
        let trimmed = line.trim_start();
        // Raw HTML blocks hold the pictures and tables of images. Drop them whole.
        if trimmed.starts_with("<picture") || trimmed.starts_with("<table") {
            in_html = true;
        }
        if in_html {
            if trimmed.starts_with("</picture>") || trimmed.starts_with("</table>") {
                in_html = false;
            }
            continue;
        }
        if trimmed.starts_with("![") {
            continue;
        }
        out.push(rewrite_links(line, dir));
    }
    out.join("\n")
}

fn rewrite_links(line: &str, dir: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find("](") {
        out.push_str(&rest[..start + 2]);
        let after = &rest[start + 2..];
        let Some(end) = after.find(')') else {
            rest = after;
            break;
        };
        let target = &after[..end];
        out.push_str(&absolute_target(target, dir));
        out.push(')');
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    out
}

fn absolute_target(target: &str, dir: &str) -> String {
    if target.starts_with("http") || target.starts_with('#') || target.starts_with("mailto:") {
        return target.to_owned();
    }
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    let (path, fragment) = match target.split_once('#') {
        Some((p, f)) => (p, format!("#{f}")),
        None => (target, String::new()),
    };
    for piece in path.split('/') {
        match piece {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    let kind = if path.ends_with('/') { "tree" } else { "blob" };
    format!("{REPO}/{kind}/{LIB_REF}/{joined}{fragment}")
}

/// `llms-full.txt`: the page, then the README, then the blocks guide. The two Markdown files are read as the repository holds them.
pub fn llms_full(c: &Content, readme: &str, blocks: &str) -> String {
    format!(
        "{}\n\n## README\n\n{}\n\n## Blocks\n\n{}\n",
        markdown::index(c).trim_end(),
        demote(&repo_markdown(readme, "")),
        demote(&repo_markdown(blocks, "docs")),
    )
}

/// Moves every heading down two levels, so the README's H1 sits under the `## README` heading.
fn demote(text: &str) -> String {
    let mut in_fence = false;
    text.lines()
        .map(|line| {
            if line.trim_start().starts_with("```") {
                in_fence = !in_fence;
            }
            if !in_fence && line.starts_with('#') {
                format!("##{line}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
