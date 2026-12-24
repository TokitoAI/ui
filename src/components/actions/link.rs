//! Inline links. Enter activates a focused link. Space does not.
use crate::tokens::Tokens;
use egui::{vec2, Color32, Key, Response, Sense, Ui};

/// An inline text link in the accent colour.
///
/// The label is drawn at `typography.label` and wraps like any egui label. Hover shows the
/// pointing-hand cursor. For a link that can be disabled or kept on one line,
/// use [`Link`].
///
/// # Keyboard
///
/// The link is a tab stop. Enter activates it; Space does not.
///
/// # Accessibility
///
/// It reports a link named by `label`.
///
/// ```
/// # use tokito_ui::{components::link, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if link(ui, &t, "History").clicked() {
///     // open the history page
/// }
/// # });
/// ```
#[must_use]
pub fn link(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    let mut response = ui.add(
        egui::Label::new(
            egui::RichText::new(label)
                .color(t.colors.primary)
                .size(t.typography.label),
        )
        .sense(Sense::click()),
    );
    if ui.input(|i| i.key_pressed(Key::Space) && !i.key_pressed(Key::Enter)) {
        response.flags -= egui::response::Flags::FAKE_PRIMARY_CLICKED;
    }
    crate::a11y::link(&response, label);
    crate::focus::ring(ui, &response);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// An inline text link with a disabled state and a choice of wrapping.
///
/// The link is `typography.label` text in the accent colour. Its hit area is at least
/// `sizes.target_size` (24 pt) square. It wraps onto several lines when the
/// label does not fit the available width; see [`Link::nowrap`].
///
/// # Keyboard
///
/// An enabled link is a tab stop. Enter activates it; Space does not.
/// A disabled link is not focusable. [`Link::focusable`]`(false)` takes an
/// enabled link out of the Tab order too: it still takes clicks.
///
/// # Accessibility
///
/// It reports a link named by the label, plus the disabled state when
/// [`Link::disabled`] is set or the parent [`Ui`] is disabled.
///
/// ```
/// # use tokito_ui::{components::Link, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if Link::new("Docs").show(ui, &t).clicked() {
///     // open the docs
/// }
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Link<'a> {
    label: &'a str,
    disabled: bool,
    wrap: bool,
    focusable: bool,
}

impl<'a> Link<'a> {
    /// An enabled link showing `label`, wrapping when it is too wide.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            disabled: false,
            wrap: true,
            focusable: true,
        }
    }

    /// Whether the link joins the Tab order (default `true`). With `false` it
    /// still takes clicks but never takes keyboard focus, for a link inside a
    /// group that has its own Tab stop.
    pub fn focusable(mut self, focusable: bool) -> Self {
        self.focusable = focusable;
        self
    }

    /// Draw the link in `disabled_foreground`, ignore clicks and take it out of the Tab order.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Keep the label on one line, however narrow the space is. By default a
    /// label wider than the available width wraps.
    pub fn nowrap(mut self) -> Self {
        self.wrap = false;
        self
    }

    /// Lay out and paint the link. Check the [`Response`] with `.clicked()`.
    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let live = ui.is_enabled() && !self.disabled;
        let font = egui::FontId::proportional(t.typography.label);
        let single =
            ui.painter()
                .layout_no_wrap(self.label.to_owned(), font.clone(), Color32::PLACEHOLDER);
        let galley = if self.wrap {
            let wrapped = ui.painter().layout(
                self.label.to_owned(),
                font,
                Color32::PLACEHOLDER,
                ui.available_width().max(t.sizes.target_size),
            );
            if wrapped.rows.len() > 1 {
                wrapped
            } else {
                single
            }
        } else {
            single
        };
        let sense = match (live, self.focusable) {
            (true, true) => Sense::click(),
            (true, false) => Sense::CLICK,
            (false, _) => Sense::hover(),
        };
        let (rect, mut response) = ui.allocate_exact_size(
            crate::focus::target(
                t,
                galley
                    .size()
                    .max(vec2(t.sizes.target_size, t.sizes.target_size)),
            ),
            sense,
        );
        if live && ui.input(|i| i.key_pressed(Key::Space) && !i.key_pressed(Key::Enter)) {
            response.flags -= egui::response::Flags::FAKE_PRIMARY_CLICKED;
        }
        crate::a11y::link(&response, self.label);
        if !live {
            crate::a11y::disabled(&response);
        }
        crate::focus::ring(ui, &response);
        let ink = if live {
            t.colors.primary
        } else {
            t.colors.disabled_foreground
        };
        ui.painter()
            .galley(rect.center() - galley.size() * 0.5, galley, ink);
        if live && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response
    }
}
