//! Inline links. Enter activates a focused link. Space does not.
use crate::tokens::Tokens;
use egui::{vec2, Color32, Key, Response, Sense, Ui};

/// An inline text link in the accent colour.
///
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// if tokito_ui::components::link(ui, t, "History").clicked() {}
/// # }
/// ```
#[must_use]
pub fn link(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    Link::new(label).show(ui, t)
}

/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// let _ = tokito_ui::components::Link::new("Docs").show(ui, t);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Link<'a> {
    label: &'a str,
    disabled: bool,
}

impl<'a> Link<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            disabled: false,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let live = ui.is_enabled() && !self.disabled;
        let galley = ui.painter().layout_no_wrap(
            self.label.to_owned(),
            egui::FontId::proportional(t.typography.label),
            Color32::PLACEHOLDER,
        );
        let sense = if live { Sense::click() } else { Sense::hover() };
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
