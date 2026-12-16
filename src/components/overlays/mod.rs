use crate::components::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Layout, Rect, Response, RichText, Sense, Stroke, TextStyle, Ui, UiBuilder,
    Vec2,
};
use std::hash::Hash;

pub mod menu;
pub use menu::*;

// ---------------------------------------------------------------------------
// menu (kebab / dropdown)
// ---------------------------------------------------------------------------

/// A kebab / dropdown menu: an [`icon_button`] trigger that opens a popup of
/// [`menu_item`]s below it.
///
/// `id_source` must be stable and unique (the popup's open state is keyed off
/// it — pass e.g. `("design_kebab", design_id)`). The popup closes when an
/// item is clicked or the user clicks away. Returns the trigger's [`Response`].
pub fn menu_button(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    glyph: &str,
    side: f32,
    add_items: impl FnOnce(&mut Ui),
) -> Response {
    let trigger = icon_button(ui, t, glyph, side, t.text_2);
    popup_menu(&trigger, t, id_source, add_items);
    trigger
}

/// The least outer width of a menu opened by [`popup_menu`].
pub const MENU_W: f32 = 256.0;

/// The widest outer width a menu grows to for a long label (a 420 pt row plus
/// the menu's padding and border); past it a label is cut with "…".
pub const MENU_MAX_W: f32 = 430.0;

/// Attach a [`menu_button`]-style popup of [`menu_item`]s to any `trigger`
/// (e.g. a bordered square [`icon_text_button`] with an empty label in a
/// toolbar): clicking the trigger toggles the popup below it, and it closes
/// when an item is clicked or the user clicks away. `id_source` keys the
/// open state — stable and unique, as for [`menu_button`].
///
/// The menu is at least [`MENU_W`] wide (wider only when a row's label needs it,
/// up to [`MENU_MAX_W`] (430 pt)), on a `card` fill with a hairline border, a
/// shadow and 4 pt of padding, and its rows sit flush (no item spacing). Build
/// it from [`menu_row`], [`menu_separator`] and [`menu_label`]. It opens
/// below the trigger, right-aligned when the trigger is in the right half of
/// the window. Use [`popup_menu_w`] for a different width.
pub fn popup_menu(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_items: impl FnOnce(&mut Ui),
) {
    popup_menu_w(trigger, t, MENU_W, id_source, add_items);
}

/// [`popup_menu`] with an explicit outer `width`.
///
/// egui sizes a popup's `Area` at `Spacing::default_area_size` (600 x 400)
/// unless told otherwise, so every row that fills `available_width()` would
/// stretch across the window; the width is therefore always set.
pub fn popup_menu_w(
    trigger: &Response,
    t: &Tokens,
    width: f32,
    id_source: impl Hash + std::fmt::Debug,
    add_items: impl FnOnce(&mut Ui),
) {
    crate::a11y::set_has_popup(&trigger.ctx, trigger.id, egui::accesskit::HasPopup::Menu);
    let in_right_half = trigger.rect.center().x > trigger.ctx.content_rect().center().x;
    let look = MenuLook {
        width,
        frame: menu_frame(t),
        align: if in_right_half {
            egui::RectAlign::BOTTOM_END
        } else {
            egui::RectAlign::BOTTOM_START
        },
    };
    let inner_w = menu_inner_width(width, t);
    let popup_id = egui::Id::unique(id_source);
    toggle_popup(
        trigger,
        popup_id,
        egui::PopupCloseBehavior::CloseOnClick,
        Some(look),
        |ui| {
            // `width` is the least width: a row wider than it makes the menu
            // that wide (up to a cap) instead of cutting its label.
            crate::menu::menu_begin(ui, popup_id, inner_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            add_items(ui);
            crate::menu::menu_end(ui, popup_id, inner_w);
        },
    );
}

/// The frame of a popup menu: `card` fill, 1 px `border`, `radius_md`, 4 pt
/// padding and the popup shadow.
fn menu_frame(t: &Tokens) -> egui::Frame {
    egui::Frame::new()
        .fill(t.popover)
        .stroke(Stroke::new(t.stroke, t.border))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::same(t.space_1 as i8))
        .shadow(t.popup_shadow())
}

/// Content width of a menu `width` wide overall: its padding and stroke come off.
fn menu_inner_width(width: f32, t: &Tokens) -> f32 {
    width - (t.space_1 + t.stroke) * 2.0
}

/// How a popup is sized and placed, for [`toggle_popup`].
struct MenuLook {
    width: f32,
    frame: egui::Frame,
    align: egui::RectAlign,
}

/// A click-to-toggle popup under `trigger`, closing per `close` (and on
/// Escape, or when an item asks to close). With a `look` it gets that width,
/// frame and alignment.
///
/// egui opens popups in `Order::Foreground`, which loses to a [`modal`]
/// (`Order::Tooltip`): the dialog would paint over the menu and swallow
/// clicks on its rows. When the trigger lives in a `Tooltip` layer, open the
/// popup in that order too and pin it as a sublayer of the trigger's layer, so
/// it always sits directly above the dialog that owns it.
fn toggle_popup(
    trigger: &Response,
    popup_id: egui::Id,
    close: egui::PopupCloseBehavior,
    look: Option<MenuLook>,
    add_contents: impl FnOnce(&mut Ui),
) {
    // Multiple anchors can share a popup. Render one Area per pass, or
    // egui sees duplicate widget ids and the accessibility tree loses rows.
    let pass = trigger.ctx.cumulative_pass_nr();
    let shown_at = popup_id.with("shown_at");
    if trigger.ctx.data(|d| d.get_temp::<u64>(shown_at)) == Some(pass) {
        return;
    }
    let parent = trigger.layer_id;
    let above_modal = parent.order == crate::tokens::Layers::MODAL;
    let mut popup = egui::Popup::from_toggle_button_response(trigger)
        .id(popup_id)
        .close_behavior(close);
    if let Some(look) = look {
        popup = popup
            .width(look.width)
            .frame(look.frame)
            .align(look.align)
            .gap(crate::theme::tokens(&trigger.ctx).space_1_5);
    }
    if above_modal {
        popup = popup.kind(egui::PopupKind::Tooltip).info(
            egui::UiStackInfo::new(egui::UiKind::Popup).with_tag_value(
                egui::containers::menu::MenuConfig::MENU_CONFIG_TAG,
                egui::containers::menu::MenuConfig::new().close_behavior(close),
            ),
        );
    }
    let shown = popup.show(|ui| {
        ui.data_mut(|d| d.insert_temp(shown_at, pass));
        if ui.is_sizing_pass() {
            ui.ctx().request_discard("size popup before displaying it");
        }
        add_contents(ui);
    });
    crate::a11y::expanded(trigger, shown.is_some());
    if above_modal && shown.is_some() {
        trigger.ctx.set_sublayer(
            parent,
            egui::LayerId::new(crate::tokens::Layers::MODAL, popup_id),
        );
    }
}

/// A click-to-toggle popover under `trigger` that **stays open** while its
/// contents are clicked — for a small panel of buttons and text (the save
/// status popover), unlike [`popup_menu`], which closes on any click.
///
/// It closes on a click outside it, on Escape, or when the trigger is
/// clicked again. A popup opened from inside it (a [`select`] or
/// [`menu_button`]) lives in another layer, so using it counts as a click
/// outside and closes the popover; keep nested menus out of it. `width` fixes the panel width; `id_source` keys the open
/// state — stable and unique, as for [`popup_menu`]. It shares
/// [`popup_menu`]'s modal-aware layering, so it works inside a [`modal`].
pub fn popover(
    trigger: &Response,
    id_source: impl Hash + std::fmt::Debug,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    toggle_popup(
        trigger,
        egui::Id::unique(id_source),
        egui::PopupCloseBehavior::CloseOnClickOutside,
        None,
        |ui| {
            ui.set_width(width);
            add_contents(ui);
        },
    );
}

/// A [`popover`] dressed as a menu: `card` fill, 1 px `border`, radius 12,
/// 4 pt padding and the popup shadow, `width` wide in all (content gets
/// `width` less the padding and border), right edges aligned with the
/// trigger when it sits in the right half of the window. For a panel that
/// hangs from a header button (the credits ring's summary).
pub fn popover_card(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    crate::a11y::set_has_popup(&trigger.ctx, trigger.id, egui::accesskit::HasPopup::Menu);
    let in_right_half = trigger.rect.center().x > trigger.ctx.content_rect().center().x;
    let look = MenuLook {
        width,
        frame: menu_frame(t),
        align: if in_right_half {
            egui::RectAlign::BOTTOM_END
        } else {
            egui::RectAlign::BOTTOM_START
        },
    };
    let inner_w = menu_inner_width(width, t);
    toggle_popup(
        trigger,
        egui::Id::unique(id_source),
        egui::PopupCloseBehavior::CloseOnClickOutside,
        Some(look),
        |ui| {
            ui.set_width(inner_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui);
        },
    );
}

/// One row of a [`menu_button`] popup: a leading icon + a label, as a
/// [`menu_row`].
///
/// Returns `true` on the frame it is clicked (which also closes the menu).
pub fn menu_item(ui: &mut Ui, t: &Tokens, glyph: &str, label: &str) -> bool {
    menu_row(
        ui,
        t,
        MenuRow {
            icon: Some(glyph),
            label,
            ..Default::default()
        },
    )
    .clicked()
}

// ---------------------------------------------------------------------------
// modal
// ---------------------------------------------------------------------------

fn modal_seen_id() -> egui::Id {
    egui::Id::unique("tokito_ui_modal_seen_pass")
}

/// Whether any [`modal`] was on screen in the previous frame. A global
/// shortcut asks this before acting, so it never fires underneath a dialog
/// it does not know about. Call it before this frame's modals are drawn.
pub fn any_modal_open(ctx: &egui::Context) -> bool {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(modal_seen_id()))
        .is_some_and(|seen| now.saturating_sub(seen) <= 2)
}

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

/// [`modal_closable`] with a choice of [`ModalChrome`].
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
    if !*open {
        return;
    }
    let id = egui::Id::unique(("tokito_ui_modal", title));
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(modal_seen_id(), pass));
    let return_id = id.with("return_focus");
    let trigger = crate::focus::FocusReturn::capture(ctx);
    ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(return_id, || trigger);
    });
    let margin = if chrome == ModalChrome::Padded {
        egui::Margin::same(t.space_4 as i8)
    } else {
        egui::Margin::ZERO
    };
    let frame = egui::Frame::new()
        .fill(t.popover)
        .stroke(Stroke::new(t.stroke, t.border_strong))
        .corner_radius(t.rounding_md())
        .inner_margin(margin)
        .shadow(t.elevation.lg);
    let modal = egui::Modal::new(id)
        .area(egui::Modal::default_area(id).order(crate::tokens::Layers::MODAL))
        .frame(frame)
        .backdrop_color(t.backdrop)
        .show(ctx, |ui| {
            crate::a11y::group(ui, id, egui::Role::Dialog, title, |ui| {
                crate::a11y::set_modal(ui.ctx(), ui.unique_id(), true);
                ui.set_width(width);
                match chrome {
                    ModalChrome::Padded => {
                        ui.horizontal(|ui| {
                            ui.label(crate::theme::weight(
                                RichText::new(title)
                                    .text_style(TextStyle::Name("h2".into()))
                                    .color(t.text),
                                crate::theme::W_SEMIBOLD,
                            ));
                            if closable {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let x = icon_button(
                                        ui,
                                        t,
                                        icons::ph::X,
                                        t.space_5 + t.space_half,
                                        t.text_2,
                                    );
                                    x.widget_info(|| {
                                        crate::a11y::labeled(egui::Role::Button, true, "Close")
                                    });
                                    if x.clicked() {
                                        *open = false;
                                    }
                                });
                            }
                        });
                        ui.add_space(t.space_3);
                        add_contents(ui);
                    }
                    ModalChrome::Bar => {
                        let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
                        modal_title_bar(ui, t, title, closable, open);
                        ui.spacing_mut().item_spacing.y = gap;
                        add_contents(ui);
                    }
                }
            });
        });
    let dismiss = if crate::keyboard::escape_owner(ctx).is_some() {
        modal.backdrop_response.clicked()
    } else {
        modal.should_close()
    };
    if closable && dismiss {
        *open = false;
    }
    if !*open {
        let previous = ctx.data_mut(|d| d.remove_temp::<crate::focus::FocusReturn>(return_id));
        if let Some(previous) = previous {
            previous.restore(ctx);
        }
    }
}

/// The [`ModalChrome::Bar`] title bar.
fn modal_title_bar(ui: &mut Ui, t: &Tokens, title: &str, closable: bool, open: &mut bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), t.space_8), Sense::hover());
    let g = crate::theme::weighted_galley(
        ui,
        title,
        t.typography.body,
        crate::theme::W_SEMIBOLD,
        t.text,
    );
    ui.painter().galley(
        pos2(
            rect.left() + t.space_4_5,
            rect.center().y - g.size().y / 2.0,
        ),
        g,
        t.text,
    );
    let y = rect.bottom() - 0.5;
    ui.painter().hline(
        rect.left()..=rect.right(),
        y,
        Stroke::new(t.stroke, t.border_soft),
    );
    if closable {
        let x_rect = Rect::from_center_size(
            pos2(rect.right() - t.space_3 - t.space_3_5, rect.center().y),
            Vec2::splat(t.control_compact),
        );
        let mut x_ui = ui.new_child(UiBuilder::new().max_rect(x_rect));
        let x = ghost_icon_button(&mut x_ui, t, icons::ph::X, t.control_compact, t.text_2);
        x.widget_info(|| crate::a11y::labeled(egui::Role::Button, true, "Close"));
        if x.clicked() {
            *open = false;
        }
    }
}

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
        crate::focus::target(t, vec2(width, t.control_md)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    let popup_id = egui::Id::unique(id_source);
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    crate::a11y::describe(&response, egui::Role::ComboBox, current);
    crate::a11y::set_has_popup(ui.ctx(), response.id, egui::accesskit::HasPopup::Listbox);
    crate::a11y::expanded(&response, open);
    let hv = hover_t(ui, response.id, response.hovered() || open);
    if !open {
        // The next popup scrolls its checked option into view, once.
        ui.data_mut(|d| d.remove::<bool>(popup_id.with("scrolled")));
    }

    ui.painter().rect_filled(rect, t.rounding_sm(), t.bg_chrome);
    let border = if open {
        t.accent
    } else {
        lerp_color(t.border, t.border_strong, hv)
    };
    ui.painter().rect_stroke(
        rect.shrink(t.stroke * 0.5),
        t.rounding_sm(),
        Stroke::new(t.stroke, border),
        egui::StrokeKind::Outside,
    );
    ui.painter().text(
        pos2(rect.left() + t.typography.label, rect.center().y),
        egui::Align2::LEFT_CENTER,
        current,
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    ui.painter().text(
        pos2(rect.right() - t.typography.caption, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        icons::ph::CARET_DOWN,
        icons::font(t.typography.label),
        t.text_3,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    // As wide as the trigger, and wider when an option needs it.
    let look = MenuLook {
        width: width.max(t.menu_min_width),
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
            crate::menu::menu_begin(ui, popup_id, inner_w);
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
            crate::menu::menu_end(ui, popup_id, inner_w);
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

#[cfg(all(test, feature = "testing"))]
mod modal_tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[derive(Default)]
    struct ModalApp {
        open: bool,
        clicks: usize,
        background_escapes: usize,
        button_center: Option<egui::Pos2>,
        dialog_is_top_layer: bool,
    }

    impl eframe::App for ModalApp {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let ctx = ui.ctx();
            let tokens = crate::testing::test_tokens();
            crate::theme::apply(ctx, &tokens);
            modal(ctx, &tokens, &mut self.open, "Settings", 360.0, |ui| {
                let response = ui.button("Interactive setting");
                self.button_center = Some(response.rect.center());
                if response.clicked() {
                    self.clicks += 1;
                }
            });
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.background_escapes += 1;
            }
            if let Some(pos) = self.button_center {
                self.dialog_is_top_layer = ctx.layer_id_at(pos)
                    == Some(egui::LayerId::new(
                        crate::tokens::Layers::MODAL,
                        egui::Id::unique(("tokito_ui_modal", "Settings")),
                    ));
            }
        }
    }

    /// TokitoAI/tokito#785: Escape must not leave retained Area ordering in
    /// a state where the next modal instance is visible but its controls are
    /// covered by the full-screen backdrop.
    #[test]
    fn modal_controls_remain_clickable_after_escape_and_reopen() {
        crate::testing::both(|| {
            let mut harness = crate::testing::case_builder().build_eframe(|cc| {
                cc.egui_ctx.set_fonts(crate::testing::fonts());
                ModalApp {
                    open: true,
                    clicks: 0,
                    background_escapes: 0,
                    button_center: None,
                    dialog_is_top_layer: false,
                }
            });
            harness.run();

            harness.key_press(egui::Key::Escape);
            harness.run();
            assert!(!harness.state().open);
            assert_eq!(
                harness.state().background_escapes,
                0,
                "modal dismissal leaked to workspace"
            );

            harness.state_mut().open = true;
            harness.run();
            crate::testing::capture(&mut harness, "overlays/reopened-dialog");
            harness.get_by_label("Interactive setting").click();
            harness.run();

            assert_eq!(harness.state().clicks, 1);
            assert!(harness.state().open);
            assert!(harness.state().dialog_is_top_layer);
            crate::testing::capture(&mut harness, "overlays/dialog-after-click");
            harness.key_press(egui::Key::Escape);
            harness.run();
            assert!(!harness.state().open);
            assert_eq!(harness.state().background_escapes, 0);
            harness.key_press(egui::Key::Escape);
            harness.run();
            assert_eq!(
                harness.state().background_escapes,
                1,
                "closed modal swallowed workspace input"
            );
            crate::testing::capture(
                &mut harness,
                "overlays/modal_controls_remain_clickable_after_escape_and_reopen",
            );
        });
    }

    struct SelectInModalApp {
        open: bool,
        picked: Option<usize>,
        trigger: Option<Rect>,
        rows: Vec<Rect>,
    }

    const NETS: [&str; 4] = ["GND", "+3V3", "+5V", "VBUS"];

    impl eframe::App for SelectInModalApp {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let ctx = ui.ctx().clone();
            let tokens = crate::testing::test_tokens();
            crate::theme::apply(&ctx, &tokens);
            let current = self.picked.map_or("Choose a net", |i| NETS[i]);
            let mut rows = Vec::new();
            let mut picked = None;
            let mut trigger = None;
            modal(&ctx, &tokens, &mut self.open, "Create zone", 320.0, |ui| {
                let response = select(ui, &tokens, "zone_net", current, 288.0, |ui| {
                    for (i, net) in NETS.iter().enumerate() {
                        let before = ui.cursor().min;
                        if select_option(ui, &tokens, net, self.picked == Some(i)) {
                            picked = Some(i);
                        }
                        rows.push(Rect::from_min_max(
                            before,
                            pos2(ui.min_rect().right(), ui.cursor().min.y),
                        ));
                    }
                });
                trigger = Some(response.rect);
                // Priority / connection fields sit under the net picker in
                // the real Create Zone dialog; the open list overlaps them.
                ui.add_space(160.0);
            });
            self.rows = rows;
            self.trigger = trigger;
            if picked.is_some() {
                self.picked = picked;
            }
        }
    }

    fn click_at(harness: &mut Harness<'_, SelectInModalApp>, pos: egui::Pos2) {
        harness.event(egui::Event::PointerMoved(pos));
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        harness.run();
    }

    /// TokitoAI/tokito#1026: a select inside a modal must open above the
    /// dialog, so its option labels are visible and clickable across the
    /// whole row instead of being painted over by the modal body.
    #[test]
    fn select_options_open_above_modal() {
        crate::testing::both(|| {
            let mut harness = crate::testing::case_builder()
                .with_size(vec2(640.0, 480.0))
                .build_eframe(|cc| {
                    cc.egui_ctx.set_fonts(crate::testing::fonts());
                    SelectInModalApp {
                        open: true,
                        picked: None,
                        trigger: None,
                        rows: Vec::new(),
                    }
                });
            harness.run();
            let trigger = harness.state().trigger.expect("select drawn").center();
            click_at(&mut harness, trigger);

            crate::testing::capture(&mut harness, "overlays/above-dialog");
            let rows = harness.state().rows.clone();
            assert_eq!(rows.len(), NETS.len(), "select did not open");
            let popup = egui::Id::unique("zone_net");
            // Probe the label text and the middle of each row, not only an edge
            // that happens to stick out past the dialog.
            let probes = |row: &Rect| [row.left_center() + vec2(28.0, 0.0), row.center()];
            for (row, net) in rows.iter().zip(NETS) {
                for point in probes(row) {
                    assert_eq!(
                        harness.ctx.layer_id_at(point).map(|layer| layer.id),
                        Some(popup),
                        "modal covers the {net} option at {point:?}"
                    );
                }
            }

            click_at(&mut harness, rows[2].center());
            assert_eq!(harness.state().picked, Some(2));
            assert!(harness.state().open, "picking a net closed the modal");
            assert!(harness.state().rows.is_empty(), "select stayed open");

            crate::testing::capture(&mut harness, "overlays/net-selected");
            // Escape still dismisses the modal after the popup closed.
            harness.key_press(egui::Key::Escape);
            harness.run();
            assert!(!harness.state().open);
            crate::testing::capture(&mut harness, "overlays/select_options_open_above_modal");
        });
    }
}

#[cfg(all(test, feature = "testing"))]
mod any_modal_tests {
    use super::*;
    use egui_kittest::kittest::Queryable;

    struct App {
        show: bool,
        seen: bool,
    }

    impl eframe::App for App {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = crate::testing::test_tokens();
            crate::theme::apply(ui.ctx(), &t);
            self.seen = any_modal_open(ui.ctx());
            let mut open = self.show;
            modal(ui.ctx(), &t, &mut open, "Anything", 200.0, |_| {});
        }
    }

    #[test]
    fn a_modal_shown_last_frame_is_reported_and_forgotten_after_it_closes() {
        crate::testing::both(|| {
            let mut h = crate::testing::case_builder().build_eframe(|cc| {
                cc.egui_ctx.set_fonts(crate::testing::fonts());
                App {
                    show: true,
                    seen: false,
                }
            });
            h.step();
            h.step();
            assert!(h.state().seen, "shown last frame");
            crate::testing::capture(&mut h, "overlays/present");
            h.state_mut().show = false;
            for _ in 0..6 {
                h.step();
            }
            assert!(!h.state().seen, "forgotten once it has been closed a while");
            crate::testing::capture(
                &mut h,
                "overlays/a_modal_shown_last_frame_is_reported_and_forgotten_after_it_closes",
            );
        });
    }

    struct Locked {
        open: bool,
    }

    impl eframe::App for Locked {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = crate::testing::test_tokens();
            crate::theme::apply(ui.ctx(), &t);
            modal_closable(ui.ctx(), &t, &mut self.open, "Busy", 240.0, false, |ui| {
                ui.label("Saving");
            });
        }
    }

    /// An ordinary modal does draw its close button (so the locked test above
    /// proves the button's absence, not a missing label).
    #[test]
    fn an_ordinary_modal_has_a_close_button() {
        crate::testing::both(|| {
            struct Plain;
            impl eframe::App for Plain {
                fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
                    let t = crate::testing::test_tokens();
                    crate::theme::apply(ui.ctx(), &t);
                    let mut open = true;
                    modal(ui.ctx(), &t, &mut open, "Plain", 240.0, |_| {});
                }
            }
            let mut h = crate::testing::case_builder().build_eframe(|cc| {
                cc.egui_ctx.set_fonts(crate::testing::fonts());
                Plain
            });
            h.run();
            assert!(h.query_by_label("Close").is_some());
            crate::testing::capture(&mut h, "overlays/an_ordinary_modal_has_a_close_button");
        });
    }

    /// A modal that is not closable ignores Escape and a scrim click and
    /// stays open, without a flicker frame.
    #[test]
    fn a_locked_modal_ignores_escape_and_the_scrim() {
        crate::testing::both(|| {
            let mut h = crate::testing::case_builder().build_eframe(|cc| {
                cc.egui_ctx.set_fonts(crate::testing::fonts());
                Locked { open: true }
            });
            h.run();
            crate::testing::capture(
                &mut h,
                "overlays/a_locked_modal_ignores_escape_and_the_scrim-1-rest",
            );
            h.key_press(egui::Key::Escape);
            h.run();
            crate::testing::capture(
                &mut h,
                "overlays/a_locked_modal_ignores_escape_and_the_scrim-2-escape",
            );
            assert!(h.state().open, "Escape did nothing");
            assert!(
                h.query_by_label("Close").is_none(),
                "no close button when locked"
            );
            assert!(h.query_by_label("Saving").is_some(), "still on screen");
            h.get_by_label("Saving").click(); // inside the dialog
            h.run();
            crate::testing::capture(
                &mut h,
                "overlays/a_locked_modal_ignores_escape_and_the_scrim-3-click",
            );
            // A click on the scrim, far from the dialog.
            let pos = egui::pos2(5.0, 5.0);
            h.event(egui::Event::PointerMoved(pos));
            for pressed in [true, false] {
                h.event(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
                h.run();
            }
            h.run();
            assert!(h.state().open);
            crate::testing::capture(
                &mut h,
                "overlays/a_locked_modal_ignores_escape_and_the_scrim",
            );
        });
    }
}

/// A right-hand detail sheet that slides in beside the content that follows
/// it (which narrows to make room) — an inspector for the selected row of a
/// table. Call it **before** laying out the neighbouring content in the same
/// `ui`. `open` animates the slide; the sheet never closes itself (wire Esc
/// / a close button in `add_contents`). Returns `add_contents`' value while
/// the sheet is at least partly visible.
pub fn side_sheet<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    open: bool,
    width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let mut expanded = open;
    let id = egui::Id::unique(id_source);
    let panel = if crate::theme::is_rtl(ui.ctx()) {
        egui::Panel::left(id)
    } else {
        egui::Panel::right(id)
    };
    panel
        .exact_size(width)
        .resizable(false)
        .show_separator_line(true)
        .frame(egui::Frame::new().fill(t.bg).inner_margin(egui::Margin {
            left: (t.space_5 + t.space_1) as i8,
            right: (t.space_4 + t.space_1) as i8,
            top: t.space_1 as i8,
            bottom: t.space_2 as i8,
        }))
        .show_collapsible(ui, &mut expanded, add_contents)
        .map(|r| r.inner)
}
