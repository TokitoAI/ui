//! The generator: the page as HTML and Markdown, the structured data and the other files that
//! search engines and answer engines read. Native only.
//!
//! [`document`] turns the page copy into one list of sections. [`html`] and [`markdown`] both
//! print that list, so the two never disagree.
pub mod assets;
pub mod css;
pub mod html;
pub mod jsonld;
pub mod llms;
pub mod markdown;
pub mod sitemap;

use crate::catalog::BlockId;
use crate::config::REPO;
use crate::content::{
    self, block_file, block_info, id, tree, Card, Content, Heading, Inline, Rich, Stat, FAMILIES,
};

/// One block of a section.
#[derive(Clone, Debug)]
pub enum Block {
    /// The page's H1.
    H1(String),
    /// A section heading. `id` is the id of the heading element.
    H2 { id: String, text: String },
    /// A third-level heading, with an optional id for deep links.
    H3 { id: Option<String>, text: String },
    /// The small label above a heading.
    Eyebrow(&'static str),
    /// A paragraph.
    P {
        class: Option<&'static str>,
        rich: Rich,
    },
    /// Short labels in a row.
    Badges(Vec<String>),
    /// Buttons: label, target and whether it is the main one.
    Buttons(Vec<(String, String, bool)>),
    /// A bulleted list.
    List(Vec<Rich>),
    /// A numbered list, each item with text and optional code.
    Steps(Vec<(Rich, Option<(&'static str, String)>)>),
    /// Code with its language.
    Code { lang: &'static str, text: String },
    /// A table.
    Table {
        caption: String,
        columns: Vec<String>,
        rows: Vec<Vec<Rich>>,
    },
    /// A picture that has a dark and a light file, such as `hero`.
    Picture {
        name: String,
        alt: String,
        eager: bool,
    },
    /// A picture with one file.
    Image { name: String, alt: String },
    /// The figures.
    Stats(Vec<Stat>),
    /// Titled paragraphs.
    Cards(Vec<Card>),
    /// A notice.
    Notice(Rich),
}

/// A section of the page.
#[derive(Clone, Debug)]
pub struct Section {
    /// The anchor.
    pub id: &'static str,
    /// The name of the section for assistive technology, when it has no heading.
    pub label: Option<&'static str>,
    /// A class for styling.
    pub class: &'static str,
    /// What is in it.
    pub blocks: Vec<Block>,
}

fn heading(section: &'static str, h: &Heading, blocks: &mut Vec<Block>) {
    blocks.push(Block::Eyebrow(h.eyebrow));
    blocks.push(Block::H2 {
        id: format!("{section}-title"),
        text: h.title.to_owned(),
    });
    if let Some(lead) = &h.lead {
        blocks.push(Block::P {
            class: Some("lead"),
            rich: lead.clone(),
        });
    }
}

/// The ids of the FAQ headings, one per question.
pub fn faq_id(index: usize) -> String {
    format!("faq-{}", index + 1)
}

/// The whole page as sections, in order. The header and the footer are separate.
pub fn document(c: &Content) -> Vec<Section> {
    let hero = &c.hero;
    let top = vec![
        Block::Badges(hero.badges.clone()),
        Block::H1(hero.h1.to_owned()),
        Block::P {
            class: Some("lead"),
            rich: hero.lead.clone(),
        },
        Block::P {
            class: None,
            rich: hero.second.clone(),
        },
        Block::Buttons(vec![
            (
                hero.primary.label.to_owned(),
                hero.primary.href.clone(),
                true,
            ),
            (
                hero.secondary.label.to_owned(),
                hero.secondary.href.clone(),
                false,
            ),
        ]),
        Block::Code {
            lang: "toml",
            text: hero.install.clone(),
        },
        Block::Picture {
            name: "hero".to_owned(),
            alt: hero.picture_alt.to_owned(),
            eager: true,
        },
        Block::P {
            class: Some("muted"),
            rich: hero.note.clone(),
        },
    ];

    let mut why = Vec::new();
    heading(id::WHY, &c.why.0, &mut why);
    why.extend(c.why.1.iter().map(|rich| Block::P {
        class: None,
        rich: rich.clone(),
    }));

    let mut components = Vec::new();
    heading(id::COMPONENTS, &c.components.heading, &mut components);
    components.push(Block::Picture {
        name: "components".to_owned(),
        alt: c.components.picture_alt.to_owned(),
        eager: false,
    });
    for family in FAMILIES {
        components.push(Block::H3 {
            id: None,
            text: family.name.to_owned(),
        });
        components.push(Block::P {
            class: None,
            rich: Rich::parse(family.blurb),
        });
        components.push(Block::P {
            class: Some("names"),
            rich: Rich::parse(
                &family
                    .items
                    .iter()
                    .map(|item| format!("`{item}`"))
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
        });
        components.push(Block::P {
            class: Some("muted"),
            rich: Rich::parse(&format!(
                "{} components. [Source on GitHub]({})",
                family.items.len(),
                tree(&format!("src/components/{}/", family.folder)),
            )),
        });
    }
    components.push(Block::P {
        class: Some("muted"),
        rich: Rich::parse(c.components.hint),
    });
    components.push(Block::P {
        class: Some("muted"),
        rich: c.components.studio_note.clone(),
    });

    let mut blocks = Vec::new();
    heading(id::BLOCKS, &c.blocks.heading, &mut blocks);
    for block in BlockId::ALL {
        let info = block_info(block);
        blocks.push(Block::H3 {
            id: None,
            text: block.title().to_owned(),
        });
        blocks.push(Block::Picture {
            name: format!("blocks/{}", block.slug()),
            alt: info.alt.to_owned(),
            eager: false,
        });
        blocks.push(Block::P {
            class: None,
            rich: Rich::parse(info.description),
        });
        blocks.push(Block::P {
            class: Some("muted"),
            rich: Rich::parse(&format!(
                "[Source]({}/blob/{}/examples/blocks/{})",
                REPO,
                crate::config::LIB_REF,
                block_file(block)
            )),
        });
    }

    let mut theming = Vec::new();
    heading(id::THEMING, &c.theming.heading, &mut theming);
    theming.push(Block::P {
        class: None,
        rich: c.theming.paragraph.clone(),
    });
    theming.push(Block::List(c.theming.bullets.clone()));
    theming.push(Block::Code {
        lang: "rust",
        text: content::THEMING.to_owned(),
    });
    theming.push(Block::Image {
        name: "themes".to_owned(),
        alt: c.theming.picture_alt.to_owned(),
    });

    let a = &c.accessibility;
    let mut accessibility = Vec::new();
    heading(id::ACCESSIBILITY, &a.heading, &mut accessibility);
    accessibility.push(Block::Cards(a.cards.clone()));
    accessibility.push(Block::P {
        class: None,
        rich: Rich::parse(a.line),
    });
    let mut notice = a.notice.clone();
    notice.0.push(Inline::Text(" ".to_owned()));
    notice.0.push(Inline::Link {
        text: a.notice_link.to_owned(),
        href: "?view=text".to_owned(),
    });
    accessibility.push(Block::Notice(notice));

    let cmp = &c.compare;
    let mut compare = Vec::new();
    heading(id::COMPARE, &cmp.heading, &mut compare);
    compare.push(Block::Table {
        caption: cmp.caption.to_owned(),
        columns: cmp.columns.iter().map(|s| (*s).to_owned()).collect(),
        rows: cmp
            .rows
            .iter()
            .map(|row| {
                [row.name, row.examples, row.drawn_by, row.written_in]
                    .iter()
                    .map(|cell| Rich::parse(cell))
                    .collect()
            })
            .collect(),
    });
    compare.push(Block::H3 {
        id: None,
        text: cmp.adds_title.to_owned(),
    });
    compare.push(Block::List(cmp.adds.clone()));
    compare.push(Block::P {
        class: None,
        rich: Rich::parse(cmp.closing),
    });

    let i = &c.install;
    let mut install = Vec::new();
    heading(id::INSTALL, &i.heading, &mut install);
    install.push(Block::Steps(
        i.steps
            .iter()
            .map(|s| (s.text.clone(), s.code.clone()))
            .collect(),
    ));
    install.push(Block::Table {
        caption: "Optional features".to_owned(),
        columns: i.feature_columns.iter().map(|s| (*s).to_owned()).collect(),
        rows: i
            .features
            .iter()
            .map(|(name, what)| {
                let names = name
                    .split(", ")
                    .map(|n| format!("`{n}`"))
                    .collect::<Vec<_>>()
                    .join(", ");
                vec![Rich::parse(&names), Rich::parse(what)]
            })
            .collect(),
    });
    install.extend(i.lines.iter().map(|rich| Block::P {
        class: None,
        rich: rich.clone(),
    }));

    let mut testing = Vec::new();
    heading(id::TESTING, &c.testing.heading, &mut testing);
    testing.push(Block::P {
        class: None,
        rich: c.testing.paragraph.clone(),
    });
    testing.push(Block::Code {
        lang: "rust",
        text: content::TESTING.to_owned(),
    });

    let mut faq = Vec::new();
    heading(id::FAQ, &c.faq_heading, &mut faq);
    for (index, item) in c.faq.iter().enumerate() {
        faq.push(Block::H3 {
            id: Some(faq_id(index)),
            text: item.question.to_owned(),
        });
        faq.push(Block::P {
            class: None,
            rich: item.answer.clone(),
        });
    }

    let cta = vec![
        Block::H2 {
            id: format!("{}-title", id::CTA),
            text: c.closing.title.to_owned(),
        },
        Block::P {
            class: Some("lead"),
            rich: Rich::parse(c.closing.text),
        },
        Block::Buttons(vec![
            (
                hero.primary.label.to_owned(),
                hero.primary.href.clone(),
                true,
            ),
            (
                hero.secondary.label.to_owned(),
                hero.secondary.href.clone(),
                false,
            ),
        ]),
    ];

    let section = |id, label, class, blocks| Section {
        id,
        label,
        class,
        blocks,
    };
    vec![
        section(id::TOP, None, "hero", top),
        section(
            id::STATS,
            Some("TokitoUI in numbers"),
            "stats-band",
            vec![Block::Stats(c.stats.clone())],
        ),
        section(id::WHY, None, "why", why),
        section(id::COMPONENTS, None, "components", components),
        section(id::BLOCKS, None, "blocks", blocks),
        section(id::THEMING, None, "theming", theming),
        section(id::ACCESSIBILITY, None, "accessibility", accessibility),
        section(id::COMPARE, None, "compare", compare),
        section(id::INSTALL, None, "install", install),
        section(id::TESTING, None, "testing", testing),
        section(id::FAQ, None, "faq", faq),
        section(id::CTA, None, "cta", cta),
    ]
}
