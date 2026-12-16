use super::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Response, Sense, Stroke, TextStyle, Ui};
use std::hash::Hash;

/// A dropdown select. The trigger box shows `current` and a caret; clicking it
/// opens a popup below, which `add_options` fills with [`select_option`] rows.
///
/// `id_source` must be stable and unique — the popup's open state is keyed off
/// it. `width` fixes the trigger width. Returns the trigger [`Response`]; the
/// caller learns of a new choice from the [`select_option`] it builds.
pub fn select(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    current: &str,
    width: f32,
    add_options: impl FnOnce(&mut Ui),
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(width, t.sizes.control_md)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    let popup_id = egui::Id::unique(id_source);
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    crate::a11y::describe(&response, egui::Role::ComboBox, current);
    crate::a11y::set_has_popup(ui.ctx(), response.id, egui::accesskit::HasPopup::Listbox);
    crate::a11y::expanded(&response, open);
    let hv = crate::motion::hover(ui, response.id, response.hovered() || open);
    if !open {
        // The next popup scrolls its checked option into view, once.
        ui.data_mut(|d| d.remove::<bool>(popup_id.with("scrolled")));
    }

    ui.painter()
        .rect_filled(rect, t.radius.rounding_sm(), t.colors.popover);
    let border = if open {
        t.colors.primary
    } else {
        lerp_color(t.colors.border, t.colors.border_strong, hv)
    };
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Outside,
    );
    ui.painter().text(
        pos2(rect.left() + t.typography.label, rect.center().y),
        egui::Align2::LEFT_CENTER,
        current,
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground,
    );
    ui.painter().text(
        pos2(rect.right() - t.typography.caption, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        icons::ph::CARET_DOWN,
        icons::font(t.typography.label),
        t.colors.muted_foreground,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    // As wide as the trigger, and wider when an option needs it.
    let look = MenuLook {
        width: width.max(t.sizes.menu_min_width),
        frame: menu_frame(t),
        align: egui::RectAlign::BOTTOM_START,
    };
    let inner_w = menu_inner_width(look.width, t);
    toggle_popup(
        &response,
        popup_id,
        egui::PopupCloseBehavior::CloseOnClick,
        Some(look),
        |ui| {
            crate::menu::menu_begin(ui, t, popup_id, inner_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            // The options know which popup they are in (to scroll to the checked one).
            ui.data_mut(|d| d.insert_temp(open_select_id(), popup_id));
            // A long list scrolls instead of growing past the window.
            crate::menu::menu_scroll_when_needed(
                ui,
                t,
                popup_id.with("select_scroll"),
                add_options,
            );
            crate::menu::menu_end(ui, t, popup_id, inner_w);
        },
    );
    response
}

/// One option row inside a [`select`] popup. Shows a tick when `selected`,
/// and returns `true` on the frame it is clicked (which also closes the menu).
pub fn select_option(ui: &mut Ui, t: &Tokens, label: &str, selected: bool) -> bool {
    let response = menu_row(
        ui,
        t,
        MenuRow {
            label,
            checked: selected,
            ..Default::default()
        },
    );
    crate::a11y::node(&response, |n| {
        n.set_role(egui::Role::ListBoxOption);
        n.clear_toggled();
        n.set_selected(selected);
    });
    // Once per open, and only this popup's own flag: another select closed on
    // the page must not rearm it.
    let scrolled = ui
        .data(|d| d.get_temp::<egui::Id>(open_select_id()))
        .map(|popup| popup.with("scrolled"));
    if let Some(key) = scrolled {
        if selected && !ui.data(|d| d.get_temp::<bool>(key).unwrap_or(false)) {
            response.scroll_to_me(Some(egui::Align::Center));
            ui.data_mut(|d| d.insert_temp(key, true));
        }
    }
    response.clicked()
}

fn open_select_id() -> egui::Id {
    egui::Id::unique("tokito_ui_select_being_filled")
}
