//! The pre-1.0 modal functions: [`modal`], [`modal_closable`] and
//! [`modal_with`].
//!
//! These stay for existing callers. Each is a thin call into the
//! [`Dialog`](super::Dialog) builder, which is the recommended API: it adds
//! a description, sizes, a footer, uncontrolled open state and a response
//! that says why it closed. Reach for this module only to keep older code
//! working.
use super::dialog::{Dialog, DialogChrome};
use crate::tokens::Tokens;
use egui::Ui;

/// A centred modal dialog over a dimmed backdrop.
///
/// Renders only while `*open` is `true`. Sets `*open = false` when the user
/// presses Escape, clicks the backdrop, or clicks the close button. Escape is
/// consumed so later workspace handlers cannot act on the same dismissal
/// (except while an `inline_text_field` has focus: it owns Escape, to revert
/// its text). `add_contents` runs inside the dialog body (16 px inset,
/// `width` wide).
///
/// Call this at the top level of a frame (like a context-menu / overlay), not
/// nested inside a panel.
///
/// This is the legacy API. [`Dialog`](super::Dialog) is the recommended
/// one.
///
/// # Keyboard
///
/// Escape closes the dialog. The background is inert and Tab stays inside
/// the dialog. Opening it moves no focus: the first Tab goes into the
/// dialog. When it closes, focus returns to the widget that had it before
/// it opened.
///
/// # Accessibility
///
/// It reports role `Dialog`, `modal`, with `title` as its name.
///
/// ```
/// # use tokito_ui::{components::overlays::modal, Tokens};
/// # egui::__run_test_ctx(|ctx| {
/// let t = Tokens::dark();
/// tokito_ui::theme::apply(ctx, &t);
/// let mut open = true;
/// modal(ctx, &t, &mut open, "Rename project", 420.0, |ui| {
///     ui.label("Pick a name.");
/// });
/// # });
/// ```
pub fn modal(
    ctx: &egui::Context,
    t: &Tokens,
    open: &mut bool,
    title: &str,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    modal_closable(ctx, t, open, title, width, true, add_contents);
}

/// [`modal`] that can be told not to close: with `closable` false, Escape
/// (still consumed), a click on the backdrop and the close button do nothing
/// (the button is not drawn), and `*open` is never cleared. For a dialog that
/// is in the middle of something that must not be abandoned.
///
/// This is the legacy API. [`Dialog::closable`](super::Dialog::closable) is
/// the recommended one. The keyboard and accessibility behaviour is that of
/// [`modal`].
///
/// ```
/// # use tokito_ui::{components::overlays::modal_closable, Tokens};
/// # egui::__run_test_ctx(|ctx| {
/// let t = Tokens::dark();
/// tokito_ui::theme::apply(ctx, &t);
/// let mut open = true;
/// let importing = true;
/// modal_closable(ctx, &t, &mut open, "Importing", 420.0, !importing, |ui| {
///     ui.label("Please wait.");
/// });
/// # });
/// ```
pub fn modal_closable(
    ctx: &egui::Context,
    t: &Tokens,
    open: &mut bool,
    title: &str,
    width: f32,
    closable: bool,
    add_contents: impl FnOnce(&mut Ui),
) {
    modal_with(
        ctx,
        t,
        open,
        title,
        width,
        closable,
        ModalChrome::Padded,
        add_contents,
    );
}

/// How a [`modal_with`] dialog frames its content.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum ModalChrome {
    /// The classic dialog: the title and a close button on the first line,
    /// then the content inside a 16 pt inset.
    Padded,
    /// A 48 pt title bar (title 14 / 600 inset 20, a 28 pt ghost close button
    /// inset 12) over a `border_soft` hairline, then a body with **no**
    /// padding, so a sidebar can run the full height. The content places
    /// its own margins.
    Bar,
}

/// [`modal_closable`] with a choice of [`ModalChrome`]. A thin call into
/// [`Dialog`](super::Dialog) with the compact pre-1.0 frame.
///
/// Like before 1.0, opening it moves no focus: the first Tab goes into the
/// modal. A [`Dialog`](super::Dialog) focuses its first control on open.
///
/// This is the legacy API. [`Dialog`](super::Dialog) with
/// [`Dialog::chrome`](super::Dialog::chrome) is the recommended one. The
/// keyboard and accessibility behaviour is that of [`modal`].
///
/// ```
/// # use tokito_ui::components::overlays::{modal_with, ModalChrome};
/// # use tokito_ui::Tokens;
/// # egui::__run_test_ctx(|ctx| {
/// let t = Tokens::dark();
/// tokito_ui::theme::apply(ctx, &t);
/// let mut open = true;
/// modal_with(ctx, &t, &mut open, "Settings", 640.0, true, ModalChrome::Bar, |ui| {
///     ui.label("Sidebar and pages go here.");
/// });
/// # });
/// ```
#[allow(clippy::too_many_arguments)]
pub fn modal_with(
    ctx: &egui::Context,
    t: &Tokens,
    open: &mut bool,
    title: &str,
    width: f32,
    closable: bool,
    chrome: ModalChrome,
    add_contents: impl FnOnce(&mut Ui),
) {
    let chrome = match chrome {
        ModalChrome::Padded => DialogChrome::Padded,
        ModalChrome::Bar => DialogChrome::Bar,
    };
    let _ = Dialog::new(("tokito_ui_modal", title), title)
        .legacy(width)
        .chrome(chrome)
        .closable(closable)
        .initial_focus(super::InitialFocus::None)
        .open(open)
        .show(ctx, t, add_contents);
}
