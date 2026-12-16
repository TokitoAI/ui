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
    wrap: bool,
}

impl<'a> Link<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            disabled: false,
            wrap: true,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Keep the label on one line. [`link`] wraps, which is what long desktop
    /// links in `bom.rs` and `bom_inspector.rs` should keep using.
    pub fn nowrap(mut self) -> Self {
        self.wrap = false;
        self
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let live = ui.is_enabled() && !self.disabled;
        let font = egui::FontId::proportional(t.typography.label);
        let galley = if self.wrap {
            ui.painter().layout(
                self.label.to_owned(),
                font,
                Color32::PLACEHOLDER,
                ui.available_width().max(t.sizes.target_size),
            )
        } else {
            ui.painter()
                .layout_no_wrap(self.label.to_owned(), font, Color32::PLACEHOLDER)
        };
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
