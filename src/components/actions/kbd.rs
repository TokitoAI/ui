//! Keycaps. They are not pointer targets and they are not in the tab order.
use crate::tokens::Tokens;
use egui::{vec2, Color32, Response, Sense, Stroke, Ui};

/// One key name, such as "Ctrl" or "K".
///
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// let _ = tokito_ui::components::Kbd::new("Esc").show(ui, t);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Kbd<'a> {
    label: &'a str,
}

impl<'a> Kbd<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label }
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let response = keycap(ui, t, self.label, false);
        crate::a11y::describe(&response, egui::Role::Label, self.label);
        response
    }
}

/// Several keycaps read as one shortcut. The accessible name joins the keys with "+".
#[must_use]
pub fn kbd_row(ui: &mut Ui, t: &Tokens, keys: &[&str]) -> Response {
    let name = keys.join("+");
    let response = ui
        .allocate_ui(vec2(ui.available_width(), t.sizes.control_xs), |ui| {
            ui.with_layout(
                crate::theme::horizontal(ui.ctx(), egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s1;
                    for key in keys {
                        let _ = keycap(ui, t, key, true);
                    }
                },
            );
        })
        .response;
    crate::a11y::describe(&response, egui::Role::Label, &name);
    response
}

fn keycap(ui: &mut Ui, t: &Tokens, label: &str, hidden: bool) -> Response {
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::monospace(t.typography.mono),
        Color32::PLACEHOLDER,
    );
    let size = vec2(
        galley.size().x + t.spacing.s2 * 2.0,
        galley.size().y + t.spacing.s1 * 2.0,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    if hidden {
        crate::a11y::node(&response, |node| node.set_hidden());
    }
    ui.painter()
        .rect_filled(rect, t.radius.rounding_xs(), t.colors.popover);
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_xs(),
        Stroke::new(t.sizes.stroke, t.colors.border),
        egui::StrokeKind::Outside,
    );
    ui.painter().galley(
        rect.center() - galley.size() * 0.5,
        galley,
        t.colors.foreground,
    );
    response
}
