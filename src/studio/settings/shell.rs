//! The settings dialog's frame: a sidebar beside a scrolling content area.
use super::start_of;
use crate::components::ScrollAreaExt as _;
use crate::theme::weighted_galley;
use crate::Tokens;
use egui::{pos2, vec2, Rect, Sense, Stroke, Ui, UiBuilder};
use std::hash::Hash;

/// A group label in a settings sidebar: sentence case, 11.5 / 500 in `muted_foreground`,
/// 16 above and 6 below ("Organization · Personal", "App"). Pass `first` for
/// the group at the top, which has nothing above it.
///
/// ```
/// # use tokito_ui::{studio::nav_group_label, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// nav_group_label(ui, &t, "App", true);
/// # });
/// ```
///
/// # Accessibility
///
/// Reported as a level 3 heading named by `text`.
pub fn nav_group_label(ui: &mut Ui, t: &Tokens, text: &str, first: bool) {
    if !first {
        ui.add_space(t.spacing.s4);
    }
    let g = weighted_galley(
        ui,
        text,
        t.typography.detail,
        t.typography.weight_medium,
        t.colors.muted_foreground,
    );
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    crate::a11y::heading(&response, text, 3);
    let x = start_of(ui, rect, t.spacing.s2, g.size().x);
    ui.painter()
        .galley(pos2(x, rect.top()), g, t.colors.muted_foreground);
    ui.add_space(t.spacing.s1_5);
}

/// The body of a settings dialog: a `sidebar_w` wide sidebar (10 pt padding at
/// the sides and 12 above and below, a `border` hairline on its right edge, 2 pt
/// between rows)
/// beside a scrolling content area (24 pt above, 28 at the sides, 28 below),
/// `body_h` tall in all. In a right-to-left layout the sidebar is on the right
/// and its hairline on its left edge. `content_id` keys the scroll position, so a new page
/// starts at the top.
///
/// Sizes are in points. The sidebar is reported as a navigation landmark and
/// the content as the main landmark, both named by the `settings` label.
///
/// ```
/// # use tokito_ui::{studio::{nav_group_label, settings_page, settings_shell}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_shell(
///     ui,
///     &t,
///     200.0,
///     420.0,
///     "settings_content",
///     |ui| nav_group_label(ui, &t, "App", true),
///     |ui| settings_page(ui, &t, "General", |_ui| {}),
/// );
/// # });
/// ```
pub fn settings_shell(
    ui: &mut Ui,
    t: &Tokens,
    sidebar_w: f32,
    body_h: f32,
    content_id: impl Hash + std::fmt::Debug,
    add_sidebar: impl FnOnce(&mut Ui),
    add_content: impl FnOnce(&mut Ui),
) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), body_h), Sense::hover());
    let rtl = crate::theme::is_rtl(ui.ctx());
    let side = Rect::from_min_size(
        pos2(crate::theme::start_x(rtl, rect, 0.0, sidebar_w), rect.top()),
        vec2(sidebar_w, body_h),
    );
    let hairline_x = if rtl {
        side.left() + 0.5
    } else {
        side.right() - 0.5
    };
    ui.painter().vline(
        hairline_x,
        side.top()..=side.bottom(),
        Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
    );
    let mut side_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(side.shrink2(vec2(t.spacing.s2_5, t.spacing.s3)))
            .layout(crate::theme::vertical(ui.ctx())),
    );
    side_ui.spacing_mut().item_spacing.y = t.spacing.half;
    let settings_label = crate::studio::labels::StudioLabels::get(ui.ctx())
        .settings
        .clone();
    let nav_id = side_ui.scope_id().with("settings_nav");
    crate::a11y::group(
        &mut side_ui,
        nav_id,
        egui::Role::Navigation,
        &settings_label,
        add_sidebar,
    );

    let main = if rtl {
        Rect::from_min_max(rect.min, pos2(side.left(), rect.bottom()))
    } else {
        Rect::from_min_max(pos2(side.right(), rect.top()), rect.max)
    };
    let mut main_ui = ui.new_child(UiBuilder::new().max_rect(main));
    egui::ScrollArea::vertical()
        .id_salt(egui::Id::unique(content_id))
        .auto_shrink([false, false])
        .show_themed(&mut main_ui, t, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: t.studio.settings_pad_x as i8,
                    right: t.studio.settings_pad_x as i8,
                    top: t.studio.settings_pad_top as i8,
                    bottom: t.studio.settings_pad_bottom as i8,
                })
                .show(ui, |ui| {
                    let main_id = ui.scope_id().with("settings_main");
                    crate::a11y::group(ui, main_id, egui::Role::Main, &settings_label, add_content);
                });
        });
}
