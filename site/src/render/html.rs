//! `index.html`, `404.html` and the markup shared by both.
use super::{assets::Built, document, Block, Section};
use crate::config::{BASE_URL, REPO};
use crate::content::{Content, Inline, Rich, NAV, OG_ALT, THEME_CHOICES, TITLE};
use std::collections::BTreeMap;

/// Escapes text for an HTML body or an attribute.
pub fn esc(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// A link target, with the site-relative ones kept as they are.
fn href(h: &str) -> String {
    esc(h)
}

/// Inline text as HTML.
pub fn rich(r: &Rich) -> String {
    r.0.iter()
        .map(|piece| match piece {
            Inline::Text(t) => esc(t),
            Inline::Code(c) => format!("<code>{}</code>", esc(c)),
            Inline::Link { text, href: h } => {
                let rel = if h.starts_with("http") {
                    " rel=\"noopener\""
                } else {
                    ""
                };
                format!("<a href=\"{}\"{rel}>{}</a>", href(h), esc(text))
            }
        })
        .collect()
}

/// The size of each picture, read from the PNG files.
pub type ImageSizes = BTreeMap<String, (u32, u32)>;

fn picture(name: &str, alt: &str, eager: bool, sizes: &ImageSizes) -> String {
    let (w, h) = sizes[&format!("{name}-light")];
    let loading = if eager {
        "fetchpriority=\"high\""
    } else {
        "loading=\"lazy\" decoding=\"async\""
    };
    format!(
        "<picture class=\"shot\"><source media=\"(prefers-color-scheme: dark)\" srcset=\"/images/{name}-dark.png\"><img src=\"/images/{name}-light.png\" alt=\"{}\" width=\"{w}\" height=\"{h}\" {loading}></picture>",
        esc(alt)
    )
}

fn image(name: &str, alt: &str, sizes: &ImageSizes) -> String {
    let (w, h) = sizes[name];
    format!(
        "<img class=\"shot\" src=\"/images/{name}.png\" alt=\"{}\" width=\"{w}\" height=\"{h}\" loading=\"lazy\" decoding=\"async\">",
        esc(alt)
    )
}

fn code(lang: &str, text: &str) -> String {
    format!(
        "<pre tabindex=\"0\"><code class=\"language-{lang}\">{}</code></pre>",
        esc(text)
    )
}

fn block(b: &Block, sizes: &ImageSizes, out: &mut String) {
    match b {
        Block::H1(text) => out.push_str(&format!("<h1 id=\"top-title\">{}</h1>\n", esc(text))),
        Block::H2 { id, text } => out.push_str(&format!("<h2 id=\"{id}\">{}</h2>\n", esc(text))),
        Block::H3 { id, text } => match id {
            Some(id) => out.push_str(&format!("<h3 id=\"{id}\">{}</h3>\n", esc(text))),
            None => out.push_str(&format!("<h3>{}</h3>\n", esc(text))),
        },
        Block::Eyebrow(text) => out.push_str(&format!("<p class=\"eyebrow\">{}</p>\n", esc(text))),
        Block::P { class, rich: r } => {
            let class = class.map(|c| format!(" class=\"{c}\"")).unwrap_or_default();
            out.push_str(&format!("<p{class}>{}</p>\n", rich(r)));
        }
        Block::Badges(items) => {
            out.push_str("<ul class=\"badges\">");
            for item in items {
                out.push_str(&format!("<li>{}</li>", esc(item)));
            }
            out.push_str("</ul>\n");
        }
        Block::Buttons(items) => {
            out.push_str("<p class=\"buttons\">");
            for (label, target, primary) in items {
                let class = if *primary {
                    "btn primary"
                } else {
                    "btn outline"
                };
                let rel = if target.starts_with("http") {
                    " rel=\"noopener\""
                } else {
                    ""
                };
                out.push_str(&format!(
                    "<a class=\"{class}\" href=\"{}\"{rel}>{}</a>",
                    href(target),
                    esc(label)
                ));
            }
            out.push_str("</p>\n");
        }
        Block::List(items) => {
            out.push_str("<ul>\n");
            for item in items {
                out.push_str(&format!("<li>{}</li>\n", rich(item)));
            }
            out.push_str("</ul>\n");
        }
        Block::Steps(steps) => {
            out.push_str("<ol class=\"steps\">\n");
            for (text, snippet) in steps {
                out.push_str(&format!("<li><p>{}</p>", rich(text)));
                if let Some((lang, text)) = snippet {
                    out.push_str(&code(lang, text));
                }
                out.push_str("</li>\n");
            }
            out.push_str("</ol>\n");
        }
        Block::Code { lang, text } => {
            out.push_str(&code(lang, text));
            out.push('\n');
        }
        Block::Table {
            caption,
            columns,
            rows,
        } => {
            out.push_str(&format!(
                "<div class=\"scroll\" tabindex=\"0\" role=\"region\" aria-label=\"{}\"><table><caption>{}</caption><thead><tr>",
                esc(caption),
                esc(caption)
            ));
            for column in columns {
                out.push_str(&format!("<th scope=\"col\">{}</th>", esc(column)));
            }
            out.push_str("</tr></thead><tbody>\n");
            for row in rows {
                out.push_str("<tr>");
                for (i, cell) in row.iter().enumerate() {
                    if i == 0 {
                        out.push_str(&format!("<th scope=\"row\">{}</th>", rich(cell)));
                    } else {
                        out.push_str(&format!("<td>{}</td>", rich(cell)));
                    }
                }
                out.push_str("</tr>\n");
            }
            out.push_str("</tbody></table></div>\n");
        }
        Block::Picture { name, alt, eager } => {
            out.push_str(&picture(name, alt, *eager, sizes));
            out.push('\n');
        }
        Block::Image { name, alt } => {
            out.push_str(&image(name, alt, sizes));
            out.push('\n');
        }
        Block::Stats(stats) => {
            out.push_str("<dl class=\"stats\">");
            for stat in stats {
                out.push_str(&format!(
                    "<div><dt>{}</dt><dd>{}</dd></div>",
                    esc(stat.label),
                    esc(&stat.value)
                ));
            }
            out.push_str("</dl>\n");
        }
        Block::Cards(cards) => {
            out.push_str("<div class=\"cards\">\n");
            for card in cards {
                out.push_str(&format!(
                    "<article><h3>{}</h3><p>{}</p></article>\n",
                    esc(card.title),
                    rich(&card.body)
                ));
            }
            out.push_str("</div>\n");
        }
        Block::Notice(r) => out.push_str(&format!(
            "<p class=\"notice\" role=\"note\">{}</p>\n",
            rich(r)
        )),
    }
}

fn section(s: &Section, sizes: &ImageSizes, out: &mut String) {
    let labelled = match s.label {
        Some(label) => format!("aria-label=\"{}\"", esc(label)),
        None => format!("aria-labelledby=\"{}-title\"", s.id),
    };
    out.push_str(&format!(
        "<section id=\"{}\" class=\"{}\" {labelled}><div class=\"wrap\">\n",
        s.id, s.class
    ));
    for b in &s.blocks {
        block(b, sizes, out);
    }
    out.push_str("</div></section>\n");
}

/// The header. `base` is `""` on the home page and `"/"` elsewhere, so the links reach the home page's sections.
fn header(base: &str) -> String {
    let nav: String = NAV
        .iter()
        .map(|item| {
            format!(
                "<li><a href=\"{base}#{}\">{}</a></li>",
                item.id,
                esc(item.label)
            )
        })
        .collect();
    let options: String = THEME_CHOICES
        .iter()
        .map(|choice| {
            let value = choice.to_lowercase().replace(' ', "-");
            format!("<option value=\"{value}\">{}</option>", esc(choice))
        })
        .collect();
    format!(
        "<header class=\"site-header\"><div class=\"wrap bar\">\
<a class=\"brand\" href=\"{base}#top\"><img src=\"/favicon.svg\" alt=\"\" width=\"24\" height=\"24\"><span>TokitoUI</span></a>\
<nav aria-label=\"Main\"><ul>{nav}</ul></nav>\
<div class=\"tools\">\
<label class=\"theme\" hidden><span>Theme</span> <select id=\"theme-select\">{options}</select></label>\
<button type=\"button\" class=\"btn ghost\" data-open-live hidden>Open the live demo</button>\
<a class=\"btn ghost\" href=\"{REPO}\" rel=\"noopener\">GitHub</a>\
</div></div></header>\n"
    )
}

fn footer(c: &Content) -> String {
    let mut out =
        String::from("<footer class=\"site-footer\"><div class=\"wrap\"><div class=\"cols\">\n");
    for column in &c.footer.columns {
        out.push_str(&format!("<div><h2>{}</h2>", esc(column.title)));
        if let Some(text) = column.text {
            out.push_str(&format!("<p>{}</p>", esc(text)));
        }
        if !column.links.is_empty() {
            out.push_str("<ul>");
            for (label, target) in &column.links {
                let rel = if target.starts_with("http") && !target.starts_with(BASE_URL) {
                    " rel=\"noopener\""
                } else {
                    ""
                };
                out.push_str(&format!(
                    "<li><a href=\"{}\"{rel}>{}</a></li>",
                    href(target),
                    esc(label)
                ));
            }
            if column.title == "Learn" {
                out.push_str("<li><a href=\"/\" data-open-live hidden>Live demo</a></li>");
            }
            out.push_str("</ul>");
        }
        out.push_str("</div>\n");
    }
    out.push_str(&format!(
        "</div><p class=\"legal\">{}</p></div></footer>\n",
        esc(c.footer.legal)
    ));
    out
}

/// The shared `<head>` start: encoding, viewport, title and description.
fn head_start(title: &str, description: &str) -> String {
    format!(
        "<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n<title>{}</title>\n<meta name=\"description\" content=\"{}\">\n",
        esc(title),
        esc(description)
    )
}

/// Everything in the head after the description. 404 pages share the icons and the stylesheet.
fn head_common(css: &str, tag: &str) -> String {
    format!(
        "<meta name=\"color-scheme\" content=\"light dark\">\n\
<meta name=\"theme-color\" media=\"(prefers-color-scheme: light)\" content=\"{light}\">\n\
<meta name=\"theme-color\" media=\"(prefers-color-scheme: dark)\" content=\"{dark}\">\n\
<meta name=\"tokito-ui-site-version\" content=\"{tag}\">\n\
<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">\n\
<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">\n",
        light = super::css::theme_color(false),
        dark = super::css::theme_color(true),
        tag = esc(tag),
    ) + &format!("<link rel=\"stylesheet\" href=\"/assets/{css}\">\n")
}

/// `index.html`.
pub fn index(c: &Content, built: &Built, tag: &str, sizes: &ImageSizes, jsonld: &str) -> String {
    let mut out =
        String::from("<!doctype html>\n<html lang=\"en-GB\" data-view=\"text\">\n<head>\n");
    out.push_str(&head_start(TITLE, &c.description));
    out.push_str(&format!(
        "<link rel=\"canonical\" href=\"{BASE_URL}/\">\n<meta name=\"robots\" content=\"index,follow,max-image-preview:large\">\n"
    ));
    out.push_str(&head_common(&built.css, tag));
    out.push_str(
        "<link rel=\"alternate\" type=\"text/markdown\" href=\"/index.md\">\n<link rel=\"describedby\" type=\"text/markdown\" href=\"/llms.txt\">\n",
    );
    let description = esc(&c.description);
    let title = esc(TITLE);
    out.push_str(&format!(
        "<meta property=\"og:type\" content=\"website\">\n\
<meta property=\"og:site_name\" content=\"TokitoUI\">\n\
<meta property=\"og:title\" content=\"{title}\">\n\
<meta property=\"og:description\" content=\"{description}\">\n\
<meta property=\"og:url\" content=\"{BASE_URL}/\">\n\
<meta property=\"og:image\" content=\"{BASE_URL}/og.png\">\n\
<meta property=\"og:image:width\" content=\"1200\">\n\
<meta property=\"og:image:height\" content=\"630\">\n\
<meta property=\"og:image:alt\" content=\"{alt}\">\n\
<meta property=\"og:locale\" content=\"en_GB\">\n\
<meta name=\"twitter:card\" content=\"summary_large_image\">\n\
<meta name=\"twitter:title\" content=\"{title}\">\n\
<meta name=\"twitter:description\" content=\"{description}\">\n\
<meta name=\"twitter:image\" content=\"{BASE_URL}/og.png\">\n\
<meta name=\"twitter:image:alt\" content=\"{alt}\">\n",
        alt = esc(OG_ALT)
    ));
    out.push_str(&format!(
        "<script type=\"application/ld+json\">{jsonld}</script>\n<script type=\"module\" src=\"/assets/{}\"></script>\n</head>\n<body>\n",
        built.boot
    ));
    out.push_str("<a class=\"skip\" href=\"#main\">Skip to content</a>\n<div id=\"text\">\n");
    out.push_str(&header(""));
    out.push_str("<main id=\"main\" tabindex=\"-1\">\n");
    for s in &document(c) {
        section(s, sizes, &mut out);
    }
    out.push_str("</main>\n");
    out.push_str(&footer(c));
    out.push_str("</div>\n");
    out.push_str(
        "<section id=\"app-root\" aria-label=\"Live demo\" hidden>\n\
<a class=\"skip\" id=\"to-text-start\" href=\"?view=text\">Text version of this page</a>\n\
<canvas id=\"app\" role=\"application\" aria-label=\"TokitoUI live demo\" aria-describedby=\"app-note\"></canvas>\n\
<p id=\"app-note\" class=\"visually-hidden\">This demo is drawn on a canvas that screen readers can't read. Tab moves through it, and after the last control focus leaves the canvas. The Text version link has the same content.</p>\n\
<a class=\"skip\" id=\"to-text-end\" href=\"?view=text\">Text version of this page</a>\n\
</section>\n\
<div id=\"status\" role=\"status\" aria-live=\"polite\" class=\"loader\"></div>\n\
<noscript><p class=\"note\">The live demo needs JavaScript and WebAssembly. This page has all the same content.</p></noscript>\n\
</body>\n</html>\n",
    );
    out
}

/// `404.html`.
pub fn not_found(c: &Content, built: &Built, tag: &str) -> String {
    let mut out = String::from("<!doctype html>\n<html lang=\"en-GB\">\n<head>\n");
    out.push_str(&head_start("Page not found: TokitoUI", &c.description));
    out.push_str("<meta name=\"robots\" content=\"noindex\">\n");
    out.push_str(&head_common(&built.css, tag));
    out.push_str("</head>\n<body class=\"not-found\">\n<a class=\"skip\" href=\"#main\">Skip to content</a>\n");
    out.push_str(&header("/"));
    out.push_str(
        "<main id=\"main\" tabindex=\"-1\"><section class=\"hero\"><div class=\"wrap\">\n\
<h1>Page not found</h1>\n<p class=\"lead\">This page doesn't exist.</p>\n\
<p class=\"buttons\"><a class=\"btn primary\" href=\"/\">Go to the TokitoUI home page</a></p>\n\
</div></section></main>\n",
    );
    out.push_str(&footer(c));
    out.push_str("</body>\n</html>\n");
    out
}
