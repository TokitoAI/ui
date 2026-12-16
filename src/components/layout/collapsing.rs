use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Sense, TextStyle, Ui};
use std::hash::Hash;

/// A collapsible section: a clickable header (caret + `label`) that shows or
/// hides `add_body`.
///
/// Open state persists in egui memory under `id_source`, which must be stable
/// and unique. Use it for "Advanced options" disclosure.
pub fn collapsing(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    add_body: impl FnOnce(&mut Ui),
) {
    let id = egui::Id::unique(id_source).with("tokito_ui_collapsing");
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));

    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), t.sizes.control_compact)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    if response.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    crate::a11y::describe(&response, egui::Role::DisclosureTriangle, label);
    crate::a11y::expanded(&response, open);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let ink = lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv);
    let caret = if open {
        icons::ph::CARET_DOWN
    } else {
        icons::ph::CARET_RIGHT
    };
    ui.painter().text(
        pos2(rect.left() + t.spacing.half, rect.center().y),
        egui::Align2::LEFT_CENTER,
        caret,
        icons::font(t.typography.label),
        ink,
    );
    ui.painter().text(
        pos2(rect.left() + t.spacing.s4_5, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        TextStyle::Button.resolve(ui.style()),
        ink,
    );
    if open {
        ui.add_space(t.spacing.s2);
        add_body(ui);
    }
}
