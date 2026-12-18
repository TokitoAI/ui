//! The site's copy must not drift from the library's own docs.
use std::fs;
use std::path::PathBuf;

use tokito_ui_site::catalog::BlockId;
use tokito_ui_site::config::{LIB_REF, LIB_VERSION};
use tokito_ui_site::content::{self, Content, FAMILIES};
use tokito_ui_site::render;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The first fenced block under the heading `## {heading}` whose opening fence starts with `fence`.
fn fence(doc: &str, heading: &str, fence: &str) -> String {
    let start = doc
        .find(&format!("\n## {heading}\n"))
        .unwrap_or_else(|| panic!("no heading {heading}"));
    let rest = &doc[start + 1..];
    let end = rest[3..].find("\n## ").map_or(rest.len(), |n| n + 3);
    let section = &rest[..end];
    let open = section
        .find(&format!("```{fence}"))
        .unwrap_or_else(|| panic!("no {fence} fence under {heading}"));
    let after = &section[open..];
    let body_start = after.find('\n').unwrap() + 1;
    let body_end = after[body_start..].find("\n```").unwrap() + body_start;
    after[body_start..body_end].to_owned()
}

#[test]
fn the_family_lists_equal_the_readme_table() {
    let readme = read("README.md");
    for family in FAMILIES {
        let row = readme
            .lines()
            .find(|l| l.starts_with(&format!("| [{}](", family.name)))
            .unwrap_or_else(|| panic!("no README row for {}", family.name));
        let cell = row.split('|').nth(2).unwrap();
        let spans: Vec<&str> = cell.split('`').skip(1).step_by(2).collect();
        assert_eq!(spans, family.items, "{}", family.name);
        assert!(row.contains(&format!("(src/components/{}/)", family.folder)));
    }
    assert_eq!(
        content::components_total(),
        FAMILIES.iter().map(|f| f.items.len()).sum::<usize>()
    );
    assert_eq!(content::components_total(), 97);
}

#[test]
fn the_block_text_equals_the_blocks_guide() {
    let guide = read("docs/blocks.md");
    assert_eq!(BlockId::ALL.len(), 12);
    for id in BlockId::ALL {
        let info = content::block_info(id);
        let start = guide
            .find(&format!("\n## {}\n", id.title()))
            .unwrap_or_else(|| panic!("no section for {}", id.title()));
        let section = &guide[start + 1..];
        let end = section[3..].find("\n## ").map_or(section.len(), |n| n + 3);
        let section = &section[..end];
        assert!(
            section.contains(&format!("alt=\"{}\"", info.alt)),
            "alt text of {}",
            id.title()
        );
        assert!(
            section.lines().any(|l| l == info.description),
            "sentence of {}",
            id.title()
        );
        assert!(
            section.contains(&format!("(../examples/blocks/{})", content::block_file(id))),
            "source of {}",
            id.title()
        );
    }
}

#[test]
fn the_code_equals_the_readme() {
    let readme = read("README.md");
    assert_eq!(content::QUICK_START, fence(&readme, "Quick start", "rust"));
    assert_eq!(content::install_toml(), fence(&readme, "Install", "toml"));
    assert_eq!(content::THEMING, fence(&readme, "Theming", "rust"));
    assert_eq!(
        content::TESTING,
        fence(&readme, "Testing your own screens", "rust")
    );
    for line in content::RUN_EXAMPLES.lines() {
        assert!(
            readme.lines().any(|l| l == line),
            "{line} is not a README command"
        );
    }
    assert_eq!(content::DOC_COMMAND, fence(&readme, "Documentation", "sh"));
    assert!(content::install_toml().ends_with(&content::install_line()));
}

#[test]
fn the_install_line_uses_the_library_version_on_every_surface() {
    let line = format!(r#"tokito_ui = "{LIB_VERSION}""#);
    let c = Content::build();
    assert_eq!(c.hero.install, line);
    assert!(content::install_toml().ends_with(&line));
    assert!(c.faq.iter().any(|item| item.answer.plain().contains(&line)));
}

#[test]
fn nothing_names_a_library_tag_while_the_ref_is_master() {
    if LIB_REF != "master" {
        return;
    }
    let c = Content::build();
    assert!(!content::install_toml().contains("tag"));
    assert!(!c.hero.install.contains("tag"));
    for item in &c.faq {
        assert!(!item.answer.plain().contains("tag ="), "{}", item.question);
    }
    assert!(!c
        .hero
        .badges
        .iter()
        .any(|b| b.starts_with("v1") || b.contains("release")));
}

#[test]
fn the_library_version_is_the_root_version() {
    let manifest = read("Cargo.toml");
    let version = manifest
        .lines()
        .find_map(|l| l.strip_prefix("version = \""))
        .and_then(|v| v.strip_suffix('"'))
        .unwrap();
    assert_eq!(LIB_VERSION, version);
}

#[test]
fn every_internal_anchor_exists() {
    let c = Content::build();
    let mut ids: Vec<String> = [
        "top",
        "stats",
        "why",
        "components",
        "blocks",
        "theming",
        "accessibility",
        "compare",
        "install",
        "testing",
        "faq",
        "cta",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    ids.extend((0..c.faq.len()).map(render::faq_id));
    let markdown = render::markdown::index(&c);
    let mut found = 0;
    let marker = format!("]({}/#", tokito_ui_site::config::BASE_URL);
    for part in markdown.split(marker.as_str()).skip(1) {
        let target = part.split(')').next().unwrap();
        assert!(
            ids.iter().any(|i| i == target),
            "#{target} points at nothing"
        );
        found += 1;
    }
    assert!(found > 0);
    for item in content::NAV {
        assert!(ids.iter().any(|i| i == item.id), "nav {}", item.id);
    }
    assert!(c.hero.primary.href.starts_with('#'));
}

#[test]
fn the_counts_in_the_prose_match_the_library() {
    let c = Content::build();
    assert_eq!(content::PRESET_COUNT, 4);
    assert!(
        (120..=160).contains(&c.description.chars().count()),
        "description is {}",
        c.description.chars().count()
    );
    assert!(content::TITLE.chars().count() <= 60);
    assert_eq!(c.stats[0].value, "97");
    assert_eq!(c.stats[1].value, "12");
    assert_eq!(c.faq.len(), 12);
}

#[test]
fn the_theme_colour_equals_the_page_colour() {
    assert_eq!(render::css::theme_color(false), "#f3f5f8");
    assert_eq!(render::css::theme_color(true), "#0c0d10");
}

#[test]
fn each_demo_file_has_one_snippet() {
    for name in [
        "quick_start",
        "actions",
        "forms",
        "overlays",
        "layout",
        "data",
        "feedback",
    ] {
        let path = format!("site/src/demos/{name}.rs");
        let source = read(&path);
        assert_eq!(source.matches("// snippet:start").count(), 1, "{path}");
        assert_eq!(source.matches("// snippet:end").count(), 1, "{path}");
        assert!(
            source.find("// snippet:start") < source.find("// snippet:end"),
            "{path}"
        );
    }
}
