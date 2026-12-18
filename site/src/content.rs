//! Every word on the page. The egui app, the HTML text version, the Markdown and the structured data all read this.
//!
//! Numbers are computed here and never typed: the family lists give the component count and the
//! block catalog gives the block count.
mod blocks;
mod code;
mod families;
mod faq;
mod rich;

pub use blocks::{file as block_file, info as block_info, BlockInfo};
pub use code::{
    install_line, install_toml, DOC_COMMAND, QUICK_START, RUN_EXAMPLES, TESTING, THEMING,
};
pub use families::{components_total, Family, FAMILIES};
pub use faq::Faq;
pub use rich::{blob, tree, Inline, Rich};

use crate::catalog::BlockId;
use crate::config::{BASE_URL, REPO};

/// How many theme presets `Tokens` has.
pub const PRESET_COUNT: usize = 4;

/// The page title and the share title.
pub const TITLE: &str = "TokitoUI: accessible egui components for Rust desktop apps";

/// The alt text of the share image.
pub const OG_ALT: &str =
    "TokitoUI: accessible components for egui, with a form drawn by the real widgets";

/// The section ids both modes share, in page order.
pub mod id {
    /// The hero.
    pub const TOP: &str = "top";
    /// The four figures.
    pub const STATS: &str = "stats";
    /// Why we built it.
    pub const WHY: &str = "why";
    /// The six families.
    pub const COMPONENTS: &str = "components";
    /// The twelve blocks.
    pub const BLOCKS: &str = "blocks";
    /// Tokens and presets.
    pub const THEMING: &str = "theming";
    /// Keyboard and screen reader support.
    pub const ACCESSIBILITY: &str = "accessibility";
    /// How TokitoUI fits.
    pub const COMPARE: &str = "compare";
    /// Getting started.
    pub const INSTALL: &str = "install";
    /// The test harness.
    pub const TESTING: &str = "testing";
    /// The questions.
    pub const FAQ: &str = "faq";
    /// The closing band.
    pub const CTA: &str = "cta";
}

/// A link in the header, with the section it goes to.
#[derive(Clone, Copy, Debug)]
pub struct NavItem {
    /// The section id.
    pub id: &'static str,
    /// The link text.
    pub label: &'static str,
}

/// The header links.
pub const NAV: [NavItem; 5] = [
    NavItem {
        id: id::COMPONENTS,
        label: "Components",
    },
    NavItem {
        id: id::BLOCKS,
        label: "Blocks",
    },
    NavItem {
        id: id::THEMING,
        label: "Theming",
    },
    NavItem {
        id: id::ACCESSIBILITY,
        label: "Accessibility",
    },
    NavItem {
        id: id::FAQ,
        label: "FAQ",
    },
];

/// The theme choices of the header select, in order.
pub const THEME_CHOICES: [&str; 5] = [
    "System",
    "Dark",
    "Light",
    "High-contrast dark",
    "High-contrast light",
];

/// An eyebrow, a title and an optional lead.
#[derive(Clone, Debug)]
pub struct Heading {
    /// The small label above the title.
    pub eyebrow: &'static str,
    /// The H2.
    pub title: &'static str,
    /// The sentence under the title.
    pub lead: Option<Rich>,
}

/// A figure and what it counts.
#[derive(Clone, Debug)]
pub struct Stat {
    /// The figure, with its unit.
    pub value: String,
    /// What it counts.
    pub label: &'static str,
}

/// A titled paragraph.
#[derive(Clone, Debug)]
pub struct Card {
    /// The H3.
    pub title: &'static str,
    /// The body.
    pub body: Rich,
}

/// A button or link with a label and a target.
#[derive(Clone, Debug)]
pub struct Cta {
    /// The label.
    pub label: &'static str,
    /// The target: a section id with `#`, or a URL.
    pub href: String,
}

/// The top of the page.
#[derive(Clone, Debug)]
pub struct Hero {
    /// Version and licence badges.
    pub badges: Vec<String>,
    /// The H1.
    pub h1: &'static str,
    /// The lead paragraph.
    pub lead: Rich,
    /// The line under the lead.
    pub second: Rich,
    /// The main button.
    pub primary: Cta,
    /// The second button.
    pub secondary: Cta,
    /// The Cargo line to copy.
    pub install: String,
    /// The caption under the live Dashboard block.
    pub caption_wide: &'static str,
    /// The caption under the live quick start card.
    pub caption_compact: &'static str,
    /// The muted note about this page.
    pub note: Rich,
    /// Alt text of the hero picture in text mode.
    pub picture_alt: &'static str,
}

/// The components section.
#[derive(Clone, Debug)]
pub struct Components {
    /// The heading.
    pub heading: Heading,
    /// How to use the keyboard on the demos.
    pub hint: &'static str,
    /// The note about the `studio` feature.
    pub studio_note: Rich,
    /// Alt text of the overview picture in text mode.
    pub picture_alt: &'static str,
}

/// The blocks section.
#[derive(Clone, Debug)]
pub struct Blocks {
    /// The heading, with the paragraph under it as its lead.
    pub heading: Heading,
}

/// The note under a block that is wider than the space.
pub fn narrow_note(width: f32) -> String {
    format!("This block is {width:.0} points wide. Drag to see the rest, or open the page on a wider screen.")
}

/// The theming section.
#[derive(Clone, Debug)]
pub struct Theming {
    /// The heading.
    pub heading: Heading,
    /// The paragraph under the heading.
    pub paragraph: Rich,
    /// The bullets.
    pub bullets: Vec<Rich>,
    /// Alt text of the presets picture in text mode.
    pub picture_alt: &'static str,
}

/// The accessibility section.
#[derive(Clone, Debug)]
pub struct Accessibility {
    /// The heading.
    pub heading: Heading,
    /// The six cards.
    pub cards: Vec<Card>,
    /// The sentence about the tests.
    pub line: &'static str,
    /// The notice about this page.
    pub notice: Rich,
    /// The text of the link in the notice.
    pub notice_link: &'static str,
}

/// One row of the comparison.
#[derive(Clone, Debug)]
pub struct Approach {
    /// The kind of toolkit.
    pub name: &'static str,
    /// Examples.
    pub examples: &'static str,
    /// What draws the interface.
    pub drawn_by: &'static str,
    /// What you write.
    pub written_in: &'static str,
}

/// The comparison section.
#[derive(Clone, Debug)]
pub struct Compare {
    /// The heading.
    pub heading: Heading,
    /// The table caption.
    pub caption: &'static str,
    /// The column titles.
    pub columns: [&'static str; 4],
    /// The rows.
    pub rows: Vec<Approach>,
    /// The H3 over the list of additions.
    pub adds_title: &'static str,
    /// What TokitoUI adds to egui.
    pub adds: Vec<Rich>,
    /// The closing paragraph.
    pub closing: &'static str,
}

/// One step of the install list.
#[derive(Clone, Debug)]
pub struct Step {
    /// What to do.
    pub text: Rich,
    /// The code under it, with its language.
    pub code: Option<(&'static str, String)>,
}

/// The install section.
#[derive(Clone, Debug)]
pub struct Install {
    /// The heading.
    pub heading: Heading,
    /// The four steps.
    pub steps: Vec<Step>,
    /// The column titles of the feature table.
    pub feature_columns: [&'static str; 2],
    /// The feature table.
    pub features: Vec<(&'static str, &'static str)>,
    /// The lines under the table.
    pub lines: Vec<Rich>,
}

/// The testing section.
#[derive(Clone, Debug)]
pub struct Testing {
    /// The heading.
    pub heading: Heading,
    /// The paragraph.
    pub paragraph: Rich,
}

/// A column of footer links.
#[derive(Clone, Debug)]
pub struct FooterColumn {
    /// The column title.
    pub title: &'static str,
    /// Text for the first column, which has no links.
    pub text: Option<&'static str>,
    /// Links as label and target.
    pub links: Vec<(&'static str, String)>,
}

/// The footer.
#[derive(Clone, Debug)]
pub struct Footer {
    /// The columns.
    pub columns: Vec<FooterColumn>,
    /// The bottom line.
    pub legal: &'static str,
}

/// The closing band.
#[derive(Clone, Debug)]
pub struct Closing {
    /// The H2.
    pub title: &'static str,
    /// The sentence under it.
    pub text: &'static str,
}

/// All the copy of the page.
#[derive(Clone, Debug)]
pub struct Content {
    /// The meta description.
    pub description: String,
    /// The hero.
    pub hero: Hero,
    /// The four figures.
    pub stats: Vec<Stat>,
    /// The heading and paragraphs of "Why we built it".
    pub why: (Heading, Vec<Rich>),
    /// The components section.
    pub components: Components,
    /// The blocks section.
    pub blocks: Blocks,
    /// The theming section.
    pub theming: Theming,
    /// The accessibility section.
    pub accessibility: Accessibility,
    /// The comparison.
    pub compare: Compare,
    /// Getting started.
    pub install: Install,
    /// Testing your screens.
    pub testing: Testing,
    /// The heading of the FAQ.
    pub faq_heading: Heading,
    /// The questions.
    pub faq: Vec<Faq>,
    /// The closing band.
    pub closing: Closing,
    /// The footer.
    pub footer: Footer,
}

fn r(s: &str) -> Rich {
    Rich::parse(s)
}

fn heading(eyebrow: &'static str, title: &'static str, lead: Option<&str>) -> Heading {
    Heading {
        eyebrow,
        title,
        lead: lead.map(Rich::parse),
    }
}

impl Content {
    /// Builds the copy.
    pub fn build() -> Self {
        let components = components_total();
        let blocks = BlockId::ALL.len();
        Content {
            description: format!("TokitoUI is an MIT-licensed component library for egui 0.38: {components} themeable components and {blocks} screens with keyboard and screen reader support."),
            hero: Hero {
                badges: vec!["egui 0.38".to_owned(), "MIT licence".to_owned()],
                h1: "Accessible components for egui",
                lead: r("TokitoUI is a component library for Rust apps built with egui. It gives you buttons, forms, menus, dialogs, tables, charts and date pickers. They share one theme, work with the keyboard and tell screen readers what they are."),
                second: r("Your app stays one native binary: no webview, no Electron and no JavaScript runtime."),
                primary: Cta { label: "Get started", href: format!("#{}", id::INSTALL) },
                secondary: Cta { label: "View on GitHub", href: REPO.to_owned() },
                install: install_line(),
                caption_wide: "This is the Dashboard block from examples/blocks, running live. Tab through it or sort the table.",
                caption_compact: "This card is the quick start example, running live.",
                note: r("This page is built with TokitoUI and compiled to WebAssembly. [Open the text version](?view=text) for plain HTML."),
                picture_alt: "The dashboard block: four stat tiles, an alert about end-of-life parts and a table of recent builds with status badges",
            },
            stats: vec![
                Stat { value: components.to_string(), label: "Components" },
                Stat { value: blocks.to_string(), label: "Blocks" },
                Stat { value: PRESET_COUNT.to_string(), label: "Theme presets" },
                Stat { value: format!("{} pt", tokito_ui::Tokens::MIN_TARGET), label: "Smallest hit target" },
            ],
            why: (
                heading("Why", "Why we built it", None),
                vec![
                    r("We build Tokito, a desktop app for designing circuit boards, in Rust. We wanted it to be a native program that draws its own interface, with no browser engine inside."),
                    r("egui made that practical. Its code is plain Rust, and it runs on Windows, macOS, Linux and the web. It ships the basic widgets and leaves the design system to you."),
                    r("A full desktop app needs more than the basics. It needs dialogs that give focus back when they close, menus that work with arrow keys, data tables, date pickers, charts and toasts. All of it should share one look and be readable by a screen reader. We did not find one set of egui components that covered all of that, so we wrote one."),
                    r("Many Rust teams build their interface with web technology instead, in a webview or in Electron. That is a sound choice when you want web skills and web libraries. TokitoUI is for teams who want their whole interface in Rust."),
                    r("Tokito draws its panels, dialogs, menus and settings with TokitoUI, and we add new controls here before the app uses them. The code is open under the MIT licence so that other egui apps can use it too."),
                ],
            ),
            components: Components {
                heading: Heading {
                    eyebrow: "Components",
                    title: "Six families of components",
                    lead: Some(r(&format!("There are {components} components, from buttons to date range pickers. Each one is a plain egui call: some are functions and some are builders. Try them here. They are the real widgets."))),
                },
                hint: "Use Tab to move between controls. Arrow keys move inside menus, lists and grids. Escape closes the topmost overlay.",
                studio_note: r("The optional `studio` feature adds Tokito's own controls: the chat panel, account and billing controls and settings screens. They change when Tokito does."),
                picture_alt: "Six cards, one per family: buttons, badges and a progress bar; form fields; a calendar and a select; tabs, a breadcrumb and pagination; stat tiles and a bar chart; an alert, a banner and a status card",
            },
            blocks: Blocks {
                heading: Heading {
                    eyebrow: "Blocks",
                    title: "Twelve blocks, ready to copy",
                    lead: Some(r("Blocks are whole screens built only from TokitoUI components. Each one is a single file in `examples/blocks`. It returns a typed action when you press something, so your app decides what happens. Copy one and change what you need.")),
                },
            },
            theming: Theming {
                heading: heading("Theming", "One theme value", None),
                paragraph: r("A theme is a `Tokens` value. It holds every colour, size, radius, font size and duration the components use. Install it on the egui context once, and every component reads it from there."),
                bullets: vec![
                    r("Four presets: `Tokens::dark()`, `light()`, `high_contrast_dark()` and `high_contrast_light()`."),
                    r("`theme::follow_system` switches between your dark and light themes when the operating system does."),
                    r("With the `serde` feature, a saved theme names a base preset and lists only what differs from it."),
                ],
                picture_alt: "The same panel in the dark, light, high-contrast dark and high-contrast light presets",
            },
            accessibility: Accessibility {
                heading: heading("Accessibility", "Built for keyboards and screen readers", Some("Accessibility is part of each component. On the desktop, egui passes it to the operating system through AccessKit.")),
                cards: vec![
                    Card { title: "Roles, names and states", body: r("Components report an AccessKit role, a name and their state: checked, expanded, selected, disabled, invalid or busy.") },
                    Card { title: "Keyboard patterns", body: r("Menus, tabs, lists, grids and dialogs follow the WAI-ARIA Authoring Practices keyboard patterns, and our tests press those keys. Arrow keys move through menus, lists and grids. Escape closes the topmost overlay, and focus goes back to the control that opened it.") },
                    Card { title: "One focus ring", body: r("Components share one focus ring, drawn by one function, so keyboard users can see where they are.") },
                    Card { title: "24 point targets", body: r("Buttons and form controls keep a hit target of at least 24 by 24 points, the minimum WCAG 2.2 sets, and our tests check it.") },
                    Card { title: "Reduced motion", body: r("Set `tokens.motion.reduced` and every transition jumps to its end.") },
                    Card { title: "Direction and contrast", body: r("`theme::set_direction` switches the components to right-to-left layouts. The two high-contrast presets raise the contrast of text, borders and focus rings.") },
                ],
                line: "Our tests check roles, names and keyboard behaviour in the accessibility tree, not only in pixels.",
                notice: r("About this page: in a browser, egui draws to a canvas, and eframe 0.38 does not pass the accessibility tree to the browser yet. Screen readers can't read the live version, so the same content is also on a text version that aims to meet WCAG 2.2 AA."),
                notice_link: "Open the text version",
            },
            compare: Compare {
                heading: heading("Compare", "How TokitoUI fits", Some("There are good ways to build a desktop interface in Rust, and they make different trade-offs. Here is where TokitoUI sits.")),
                caption: "Ways to give a Rust program a desktop interface",
                columns: ["Approach", "Examples", "The interface is drawn by", "You write it in"],
                rows: vec![
                    Approach { name: "Webview", examples: "Tauri", drawn_by: "the system's webview (WebView2, WKWebView or WebKitGTK)", written_in: "HTML, CSS and JavaScript, or a Rust web framework" },
                    Approach { name: "Bundled browser", examples: "Electron", drawn_by: "a bundled Chromium, with Node.js", written_in: "HTML, CSS and JavaScript" },
                    Approach { name: "Native Rust toolkit", examples: "Slint, iced, GPUI, Xilem, Freya, Makepad", drawn_by: "the toolkit's own renderer", written_in: "Rust, and for Slint and Makepad also their own markup" },
                    Approach { name: "Immediate-mode Rust", examples: "egui", drawn_by: "egui, on the GPU", written_in: "Rust" },
                    Approach { name: "TokitoUI", examples: "built on egui", drawn_by: "egui, on the GPU", written_in: "Rust, with ready-made components and one theme" },
                ],
                adds_title: "What TokitoUI adds to egui",
                adds: vec![
                    r(&format!("{components} components in six families, and {blocks} whole screens to copy.")),
                    r("One `Tokens` value for every colour and size, with four presets and JSON save and load."),
                    r("AccessKit roles, names and states, keyboard patterns and a shared focus ring."),
                    r("Right-to-left mirroring and reduced motion."),
                    r("A screenshot test harness for your own screens."),
                ],
                closing: "egui on its own is a good fit for tools, debug panels and prototypes, and its widgets are what TokitoUI builds on. Choose TokitoUI when you want a full product interface in egui without designing every control yourself. If your team already writes web front ends, Tauri or Electron may suit you better. If you want a retained-mode toolkit, look at Slint, iced or Xilem.",
            },
            install: Install {
                heading: heading("Install", "Get started", None),
                steps: vec![
                    Step { text: r("Run `cargo add tokito_ui` to install [TokitoUI from crates.io](https://crates.io/crates/tokito_ui), or add this to `Cargo.toml`."), code: Some(("toml", install_toml())) },
                    Step { text: r("Use egui 0.38 and egui-phosphor 0.15, and eframe 0.38 if your app runs on eframe. Upgrade egui, eframe and TokitoUI together."), code: None },
                    Step { text: r("Install the theme and the icon font, then call components:"), code: Some(("rust", QUICK_START.to_owned())) },
                    Step { text: r("See every component:"), code: Some(("sh", RUN_EXAMPLES.to_owned())) },
                ],
                feature_columns: ["Feature", "What it adds"],
                features: vec![
                    ("serde", "Saving and loading a theme as JSON"),
                    ("testing", "The screenshot test harness, with the Inter font bundled"),
                    ("studio", "Tokito's own controls, in the `studio` module"),
                    ("chrono, jiff", "Conversions between the date pickers' `CivilDate` and those crates' dates"),
                ],
                lines: vec![
                    r("TokitoUI needs Rust 1.95 or newer. CI runs on Linux and also builds for `wasm32-unknown-unknown`."),
                    r(&format!("Read the [API docs on docs.rs](https://docs.rs/tokito_ui) or build them locally with `{DOC_COMMAND}`.")),
                ],
            },
            testing: Testing {
                heading: heading("Testing", "Test your own screens", None),
                paragraph: r("The `testing` feature gives you the harness we use. It renders a screen in the dark and the light theme and compares each picture with a PNG in your repository. You can press keys and click between pictures."),
            },
            faq_heading: heading("FAQ", "Questions", None),
            faq: faq::faq(),
            closing: Closing {
                title: "Build your next egui app with TokitoUI",
                text: "Add one dependency, pick a theme and start from a block.",
            },
            footer: Footer {
                columns: vec![
                    FooterColumn { title: "TokitoUI", text: Some("Components for egui. Part of Tokito."), links: Vec::new() },
                    FooterColumn {
                        title: "Project",
                        text: None,
                        links: vec![
                            ("GitHub", REPO.to_owned()),
                            ("Changelog", blob("CHANGELOG.md")),
                            ("Contributing", blob("CONTRIBUTING.md")),
                            ("Security policy", blob("SECURITY.md")),
                            ("Code of conduct", blob("CODE_OF_CONDUCT.md")),
                        ],
                    },
                    FooterColumn {
                        title: "Learn",
                        text: None,
                        links: vec![
                            ("README", blob("README.md")),
                            ("Blocks", blob("docs/blocks.md")),
                            ("llms.txt", format!("{BASE_URL}/llms.txt")),
                        ],
                    },
                    FooterColumn { title: "Tokito", text: None, links: vec![("tokito.dev", "https://tokito.dev".to_owned())] },
                ],
                legal: "MIT licence. Tokito and the Tokito logo are trademarks of TokitoAI.",
            },
        }
    }
}
