//! The twelve questions. Each answer starts with the answer.
use super::code::install_line;
use crate::config::{DEFAULT_BRANCH, LIB_REF};
use super::families::components_total;
use super::rich::Rich;
use crate::catalog::BlockId;

/// A question and its answer.
#[derive(Clone, Debug)]
pub struct Faq {
    /// The question, as the heading says it.
    pub question: &'static str,
    /// The answer.
    pub answer: Rich,
}

fn qa(question: &'static str, answer: String) -> Faq {
    Faq {
        question,
        answer: Rich::parse(&answer),
    }
}

/// The questions in page order.
pub fn faq() -> Vec<Faq> {
    let components = components_total();
    let blocks = BlockId::ALL.len();
    vec![
        qa(
            "What is TokitoUI?",
            format!("TokitoUI is a component library for egui 0.38, the immediate-mode GUI library for Rust. It has {components} components, {blocks} example screens and one theme type, and every interactive component supports the keyboard and screen readers. The crate is `tokito_ui`."),
        ),
        qa(
            "Does TokitoUI use a webview, Electron or JavaScript?",
            "No. TokitoUI draws with egui, so a desktop app built with it is a native Rust binary with no webview, no Electron and no JavaScript runtime. It also builds for WebAssembly, where egui draws to a canvas.".to_owned(),
        ),
        qa(
            "Which versions of egui and Rust does it need?",
            "egui 0.38, egui-phosphor 0.15 and, if you use it, eframe 0.38. It needs Rust 1.95 or newer. Upgrade egui, eframe and TokitoUI together.".to_owned(),
        ),
        qa(
            "How do I install TokitoUI?",
            install_answer(),
        ),
        qa(
            "Is TokitoUI accessible?",
            "Yes, on the desktop. Each interactive component reports an AccessKit role, name and state. Menus, tabs, lists, grids and dialogs follow the WAI-ARIA Authoring Practices keyboard patterns, and our tests press those keys. Each interactive component also draws a shared focus ring and keeps a 24 by 24 point hit target. In browsers, eframe 0.38 does not pass the accessibility tree to the page yet.".to_owned(),
        ),
        qa(
            "Can I change how it looks?",
            "Yes. Every colour, size, radius and duration comes from one `Tokens` value. Start from one of the four presets, change any field and install it with `theme::apply`.".to_owned(),
        ),
        qa(
            "Does it support right-to-left languages?",
            "Yes. `theme::set_direction(&ctx, theme::Direction::Rtl)` mirrors the layout of every component. `theme::horizontal` and `theme::vertical` give your own screens layouts that follow the same direction.".to_owned(),
        ),
        qa(
            "Which platforms does it run on?",
            "egui runs on Windows, macOS, Linux and the web. TokitoUI has no platform-specific code apart from the macOS shortcut labels in `studio`. CI tests on Linux, so reports from other platforms are welcome.".to_owned(),
        ),
        qa(
            "How do I test my own screens?",
            "Turn on the `testing` feature. Its harness renders a screen in the dark and light themes and compares each picture with a PNG in your repository. It can also press keys and click between pictures.".to_owned(),
        ),
        qa(
            "What licence is it under?",
            "The MIT licence. The bundled fonts and icons keep their own licences. Tokito and the Tokito logo are trademarks of TokitoAI, so don't use them to brand your own app.".to_owned(),
        ),
        qa(
            "How is TokitoUI related to Tokito?",
            "Tokito is a desktop app for designing circuit boards. It draws its panels, dialogs, menus and settings with TokitoUI. New controls are added here before the app uses them.".to_owned(),
        ),
        qa(
            "Why is there a text version of this page?",
            "This page is a TokitoUI app compiled to WebAssembly and drawn on a canvas. Browsers can't read a canvas aloud or search inside it. The text version has the same content as HTML and aims to meet WCAG 2.2 AA.".to_owned(),
        ),
    ]
}

/// The install answer. It says how to depend on the library today, which is through Git.
fn install_answer() -> String {
    let line = install_line();
    if LIB_REF == DEFAULT_BRANCH {
        format!("It is not on crates.io yet. Add it as a Git dependency: `{line}`. That follows the `{LIB_REF}` branch. Add a `rev` with a commit hash to pin it.")
    } else {
        format!("It is not on crates.io yet. Add it as a Git dependency: `{line}`.")
    }
}
