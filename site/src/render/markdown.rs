//! `index.md`: the page as Markdown, for people and tools that read Markdown.
use super::{document, Block};
use crate::config::BASE_URL;
use crate::content::{Content, Inline, Rich};

/// A link target made absolute, because the file is read away from the site.
fn absolute(href: &str) -> String {
    if href.starts_with('#') || href.starts_with('?') {
        format!("{BASE_URL}/{href}")
    } else {
        href.to_owned()
    }
}

/// Inline text as Markdown.
pub fn rich(r: &Rich) -> String {
    r.0.iter()
        .map(|piece| match piece {
            Inline::Text(t) => t.clone(),
            Inline::Code(c) => format!("`{c}`"),
            Inline::Link { text, href } => format!("[{text}]({})", absolute(href)),
        })
        .collect()
}

fn fence(lang: &str, text: &str) -> String {
    format!("```{lang}\n{text}\n```\n\n")
}

/// The page as Markdown.
pub fn index(c: &Content) -> String {
    let mut out = String::new();
    for section in document(c) {
        for block in &section.blocks {
            match block {
                Block::H1(text) => out.push_str(&format!("# {text}\n\n")),
                Block::H2 { text, .. } => out.push_str(&format!("## {text}\n\n")),
                Block::H3 { text, .. } => out.push_str(&format!("### {text}\n\n")),
                Block::Eyebrow(_) => {}
                Block::P { rich: r, .. } => out.push_str(&format!("{}\n\n", rich(r))),
                Block::Badges(items) => out.push_str(&format!("{}\n\n", items.join(" · "))),
                Block::Buttons(items) => {
                    let links: Vec<_> = items
                        .iter()
                        .map(|(label, target, _)| format!("[{label}]({})", absolute(target)))
                        .collect();
                    out.push_str(&format!("{}\n\n", links.join(" · ")));
                }
                Block::List(items) => {
                    for item in items {
                        out.push_str(&format!("- {}\n", rich(item)));
                    }
                    out.push('\n');
                }
                Block::Steps(steps) => {
                    for (i, (text, snippet)) in steps.iter().enumerate() {
                        out.push_str(&format!("{}. {}\n\n", i + 1, rich(text)));
                        if let Some((lang, text)) = snippet {
                            for line in fence(lang, text).lines() {
                                out.push_str(&format!("   {line}\n"));
                            }
                            out.push('\n');
                        }
                    }
                }
                Block::Code { lang, text } => out.push_str(&fence(lang, text)),
                Block::Table { columns, rows, .. } => {
                    out.push_str(&format!("| {} |\n", columns.join(" | ")));
                    out.push_str(&format!("|{}\n", "---|".repeat(columns.len())));
                    for row in rows {
                        let cells: Vec<_> = row.iter().map(rich).collect();
                        out.push_str(&format!("| {} |\n", cells.join(" | ")));
                    }
                    out.push('\n');
                }
                Block::Picture { name, alt, .. } => {
                    out.push_str(&format!("![{alt}]({BASE_URL}/images/{name}-light.png)\n\n"));
                }
                Block::Image { name, alt } => {
                    out.push_str(&format!("![{alt}]({BASE_URL}/images/{name}.png)\n\n"));
                }
                Block::Stats(stats) => {
                    let line: Vec<_> = stats
                        .iter()
                        .map(|s| format!("{} {}", s.value, s.label.to_lowercase()))
                        .collect();
                    out.push_str(&format!("{}\n\n", line.join(", ")));
                }
                Block::Cards(cards) => {
                    for card in cards {
                        out.push_str(&format!("### {}\n\n{}\n\n", card.title, rich(&card.body)));
                    }
                }
                Block::Notice(r) => out.push_str(&format!("> {}\n\n", rich(r))),
            }
        }
    }
    out.truncate(out.trim_end().len());
    out.push('\n');
    out
}
