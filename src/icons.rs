//! Phosphor icon helpers.
//!
//! Icons render through the dedicated [`ICON_FAMILY`] font family
//! so their Private-Use-Area codepoints can never be intercepted
//! by a text font that occupies the same PUA range. Rendering an icon through
//! the normal proportional family is the classic egui-icon bug: a stray text
//! glyph paints instead of the icon.
//!
//! Pick a glyph from [`ph`] and turn it into [`RichText`] with [`icon`], into
//! a [`FontId`] for a painter with [`font`], or into an icon-plus-label
//! [`LayoutJob`] with [`icon_text`]. [`accessible_name`] gives the default
//! name for an icon-only control. Register the font once with
//! [`crate::theme::add_phosphor`].
//!
//! ```
//! # use tokito_ui::{a11y, icons, Tokens};
//! # egui::__run_test_ui(|ui| {
//! let t = Tokens::dark();
//! let glyph = icons::ph::GEAR_SIX;
//!
//! // An icon-only button with an accessible name.
//! let button = ui.button(icons::icon(glyph, 16.0, t.colors.foreground));
//! a11y::button(&button, icons::accessible_name(glyph));
//!
//! // An icon followed by a label.
//! ui.label(icons::icon_text(icons::ph::FOLDER, 16.0, "Open", 14.0, t.colors.foreground));
//! # });
//! ```

use crate::theme::ICON_FAMILY;
use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontFamily, FontId, RichText};

/// Re-exported Phosphor Regular glyph constants: `icons::ph::FOLDER`, etc.
pub use egui_phosphor::regular as ph;

fn family() -> FontFamily {
    FontFamily::Name(ICON_FAMILY.into())
}

/// Returns a [`FontId`] of `size` points in the icon family, for painting
/// glyphs with [`egui::Painter::text`].
///
/// ```
/// use tokito_ui::icons;
/// # egui::__run_test_ui(|ui| {
/// ui.painter().text(
///     egui::pos2(20.0, 20.0),
///     egui::Align2::CENTER_CENTER,
///     icons::ph::STAR,
///     icons::font(16.0),
///     egui::Color32::WHITE,
/// );
/// # });
/// ```
pub fn font(size: f32) -> FontId {
    FontId::new(size, family())
}

/// Returns `glyph` as [`RichText`] in the icon family at `size` points and
/// `color`, for icon-only buttons and inline glyphs.
///
/// ```
/// use tokito_ui::icons;
/// # egui::__run_test_ui(|ui| {
/// ui.label(icons::icon(icons::ph::CHECK, 16.0, egui::Color32::GREEN));
/// # });
/// ```
pub fn icon(glyph: &str, size: f32, color: Color32) -> RichText {
    RichText::new(glyph).font(font(size)).color(color)
}

/// Returns an icon followed by a text label as a [`LayoutJob`], both in
/// `color`.
///
/// The icon section renders from the icon family at `icon_size` points,
/// centred on the line; the text section from the default proportional family at
/// `text_size`, 8 points after the icon. Pass the result to [`egui::Button::new`],
/// [`egui::Ui::label`], [`egui::Ui::button`], [`crate::components::list_row`],
/// etc.
///
/// ```
/// use tokito_ui::icons;
/// # egui::__run_test_ui(|ui| {
/// let job = icons::icon_text(icons::ph::FOLDER, 16.0, "Open", 14.0, egui::Color32::WHITE);
/// ui.button(job);
/// # });
/// ```
pub fn icon_text(
    glyph: &str,
    icon_size: f32,
    text: &str,
    text_size: f32,
    color: Color32,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.append(
        glyph,
        0.0,
        TextFormat {
            font_id: font(icon_size),
            color,
            valign: egui::Align::Center,
            ..Default::default()
        },
    );
    job.append(
        text,
        8.0,
        TextFormat {
            font_id: FontId::proportional(text_size),
            color,
            ..Default::default()
        },
    );
    job
}

/// Returns the default accessible name for an icon-only control showing
/// `glyph`, for example "Settings" for [`ph::GEAR_SIX`] and "Close" for
/// [`ph::X`]. A glyph with no entry gets "More options". A caller with more
/// specific context can override the name via [`crate::a11y::describe`].
///
/// ```
/// use tokito_ui::icons::{accessible_name, ph};
/// assert_eq!(accessible_name(ph::TRASH), "Delete");
/// assert_eq!(accessible_name(ph::STAR), "More options");
/// ```
pub fn accessible_name(glyph: &str) -> &'static str {
    match glyph {
        ph::GEAR_SIX => "Settings",
        ph::X => "Close",
        ph::TRASH => "Delete",
        ph::PLUS => "Add",
        ph::CARET_LEFT | ph::ARROW_LEFT => "Back",
        ph::CARET_RIGHT | ph::ARROW_RIGHT => "Next",
        ph::CARET_DOWN => "Expand",
        ph::CARET_UP => "Collapse",
        ph::MAGNIFYING_GLASS => "Search",
        ph::EYE => "Show",
        ph::EYE_SLASH => "Hide",
        ph::PENCIL => "Edit",
        ph::PAPER_PLANE_RIGHT => "Send",
        ph::STOP => "Stop",
        ph::COPY => "Copy",
        ph::CHECK => "Confirm",
        ph::SUN => "Light theme",
        ph::MOON => "Dark theme",
        ph::SIDEBAR => "Toggle sidebar",
        ph::SPARKLE => "Open assistant",
        ph::FOLDER => "Open folder",
        _ => "More options",
    }
}
