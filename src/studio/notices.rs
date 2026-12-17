//! Licence notices for the third-party work TokitoUI bundles.
//!
//! Each licence text is an upstream file, vendored unmodified under
//! `licenses/` and pulled in with `include_str!`, so no text is copied by hand.
//! [`THIRD_PARTY_NOTICES`] lists them; a settings page shows them with
//! [`notices_view`](crate::studio::settings::notices_view).

/// One component's licence notice. Build it with [`Notice::new`]: the struct is
/// `#[non_exhaustive]`, so a field can be added without breaking a caller.
///
/// ```compile_fail,E0639
/// # use tokito_ui::studio::notices::Notice;
/// let _ = Notice { name: "x", summary: "y", text: "z" };
/// ```
///
/// ```
/// # use tokito_ui::studio::notices::Notice;
/// let notice = Notice::new("Inter", "OFL", "licence text");
/// assert_eq!(notice.name, "Inter");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Notice<'a> {
    /// The component ("Phosphor Icons").
    pub name: &'a str,
    /// Licence and copyright on one line ("MIT · Copyright (c) 2020 Phosphor Icons").
    pub summary: &'a str,
    /// The licence text, verbatim.
    pub text: &'a str,
}

impl<'a> Notice<'a> {
    /// A notice for the component `name`, with its one-line `summary` and the
    /// full licence `text`. It is `const`, so a host can build its own list of
    /// notices as a `static`.
    pub const fn new(name: &'a str, summary: &'a str, text: &'a str) -> Self {
        Self {
            name,
            summary,
            text,
        }
    }
}

/// The notices for what TokitoUI bundles: the Phosphor icon font and its
/// crate, the GitHub mark, and a note on the two brand marks.
pub const THIRD_PARTY_NOTICES: &[Notice<'static>] = &[
    Notice {
        name: "Phosphor Icons",
        summary: "MIT · Copyright (c) 2020 Phosphor Icons",
        text: include_str!("../../licenses/phosphor-icons.LICENSE"),
    },
    Notice {
        name: "egui-phosphor",
        summary: "MIT OR Apache-2.0 (MIT notice) · Copyright (c) 2023 Romet Tagobert",
        text: include_str!("../../licenses/egui-phosphor.LICENSE-MIT"),
    },
    Notice {
        name: "GitHub mark (Octicons)",
        summary: "MIT · Copyright (c) 2026 GitHub Inc.",
        text: include_str!("../../licenses/octicons.LICENSE"),
    },
    #[cfg(feature = "testing")]
    Notice {
        name: "Inter Variable",
        summary: "SIL Open Font License 1.1 · The Inter Project Authors",
        text: include_str!("../../licenses/inter.OFL.txt"),
    },
    Notice {
        name: "Google \"G\" and GitHub mark",
        summary: "Brand marks · used only to sign in with Google or GitHub",
        text: BRAND_MARKS,
    },
];

/// Not a licence: where the two brand marks appear and what is done to them.
const BRAND_MARKS: &str = "The Google \"G\" (src/assets/google-g.png) and the GitHub mark \
(Octicons mark-github, above) appear only on \"Continue with Google\" and \"Continue with \
GitHub\" and on the sign-in methods an account already uses, which each company's branding \
guidelines allow. They are not Tokito's own branding. The Google \"G\" is never recoloured or \
cropped; the GitHub mark is drawn in white or near-black.";
