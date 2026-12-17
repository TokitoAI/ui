//! Inline text: words, code spans and links. The page, the HTML and the Markdown all read it.
use crate::config::{LIB_REF, REPO};

/// One piece of a line of text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Inline {
    /// Plain words.
    Text(String),
    /// Code.
    Code(String),
    /// A link with its visible text. An `href` that starts with `#` stays on the page.
    Link {
        /// What the reader sees.
        text: String,
        /// Where it goes.
        href: String,
    },
}

/// A line or paragraph of inline pieces.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rich(pub Vec<Inline>);

impl Rich {
    /// Reads `` `code` `` and `[text](href)` out of `source`. Anything else is plain text.
    pub fn parse(source: &str) -> Self {
        let mut out = Vec::new();
        let mut text = String::new();
        let mut rest = source;
        let flush = |text: &mut String, out: &mut Vec<Inline>| {
            if !text.is_empty() {
                out.push(Inline::Text(std::mem::take(text)));
            }
        };
        while let Some(ch) = rest.chars().next() {
            if ch == '`' {
                if let Some(end) = rest[1..].find('`') {
                    flush(&mut text, &mut out);
                    out.push(Inline::Code(rest[1..1 + end].to_owned()));
                    rest = &rest[end + 2..];
                    continue;
                }
            } else if ch == '[' {
                if let Some((label, href, used)) = link_at(rest) {
                    flush(&mut text, &mut out);
                    out.push(Inline::Link {
                        text: label.to_owned(),
                        href: href.to_owned(),
                    });
                    rest = &rest[used..];
                    continue;
                }
            }
            text.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
        flush(&mut text, &mut out);
        Rich(out)
    }

    /// The text with the markup removed, as a screen reader or a search index reads it.
    pub fn plain(&self) -> String {
        self.0
            .iter()
            .map(|piece| match piece {
                Inline::Text(s) | Inline::Code(s) => s.as_str(),
                Inline::Link { text, .. } => text.as_str(),
            })
            .collect()
    }
}

/// `[label](href)` at the start of `s`: the label, the href and the bytes used.
fn link_at(s: &str) -> Option<(&str, &str, usize)> {
    let close = s.find("](")?;
    let label = &s[1..close];
    if label.contains(['[', '\n', '`']) {
        return None;
    }
    let after = &s[close + 2..];
    let end = after.find(')')?;
    Some((label, &after[..end], close + 2 + end + 1))
}

/// A link to a file in the repository at the library revision.
pub fn blob(path: &str) -> String {
    format!("{REPO}/blob/{LIB_REF}/{path}")
}

/// A link to a folder in the repository at the library revision.
pub fn tree(path: &str) -> String {
    format!("{REPO}/tree/{LIB_REF}/{path}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_code_links_and_text() {
        let r = Rich::parse("Use `Tokens` and [the page](#top), then stop.");
        assert_eq!(
            r.0,
            vec![
                Inline::Text("Use ".into()),
                Inline::Code("Tokens".into()),
                Inline::Text(" and ".into()),
                Inline::Link {
                    text: "the page".into(),
                    href: "#top".into()
                },
                Inline::Text(", then stop.".into()),
            ]
        );
        assert_eq!(r.plain(), "Use Tokens and the page, then stop.");
    }

    #[test]
    fn an_open_mark_is_plain_text() {
        assert_eq!(Rich::parse("a ` b [c").plain(), "a ` b [c");
    }
}
