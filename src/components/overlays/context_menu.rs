//! The context menu: a menu that opens at the pointer, or at the target when
//! the keyboard asks for it.
use super::dropdown_menu::tab_leaves;
use super::engine::floating::Floating;
use super::engine::trigger::wire_trigger;
use super::engine::{Align, DismissReason, MatchWidth, Open, Placement};
use super::menu::{clear_menu_focus, request_menu_focus, MenuFocus};
use super::menu_surface::{self as surface, MenuResponse, MenuWidth};
use super::menu_ui::{MenuLabels, MenuUi};
use super::overlay_tokens;
use crate::Tokens;
use egui::{pos2, Context, Id, Key, Modifiers, Pos2, Rect, Response};
use std::hash::Hash;

/// A menu that opens on a secondary click of its target (shadcn
/// `ContextMenu`).
///
/// It opens on a secondary click at the pointer, on `Key::Menu` or
/// `Shift+F10` while the target has focus (at the target's bottom-left
/// corner, bottom-right under RTL), and on a touch long-press
/// ([`OverlayTokens::long_press`](super::OverlayTokens::long_press)). The
/// target must sense clicks, and be focusable for the keyboard to reach it.
/// Everything else behaves as in a [`DropdownMenu`](super::DropdownMenu): the
/// same rows, keyboard, typeahead, submenus and dismissal, and a modal
/// surface by default.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::{ContextMenu, MenuItem};
/// let t = tokito_ui::Tokens::dark();
/// let area = ui.allocate_response(egui::vec2(240.0, 120.0), egui::Sense::click());
/// let _ = ContextMenu::new("canvas").show(&area, &t, |m| {
///     m.item(MenuItem::new("Properties").shortcut("E"));
///     m.item(MenuItem::new("Delete").shortcut("⌫"));
/// });
/// # });
/// ```
#[must_use]
pub struct ContextMenu<'a> {
    id: Id,
    placement: Option<Placement>,
    width: MenuWidth,
    modal: bool,
    open: Option<&'a mut bool>,
    label: Option<&'a str>,
    labels: MenuLabels,
}

impl<'a> ContextMenu<'a> {
    /// A menu keyed by `id`, which must be stable and unique.
    pub fn new(id: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(id),
            placement: None,
            width: MenuWidth::Auto,
            modal: true,
            open: None,
            label: None,
            labels: MenuLabels::default(),
        }
    }

    /// The words the menu announces. Defaults to English.
    pub fn labels(mut self, labels: MenuLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Where the menu goes against the point it opened at. The default puts
    /// its top corner on the point, flipping and shifting to stay on screen.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// How wide the menu is.
    pub fn width(mut self, width: MenuWidth) -> Self {
        self.width = width;
        self
    }

    /// Whether everything outside the menu is inert while it is open.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Control whether the menu is open. It writes `false` when it dismisses
    /// itself. A caller that opens it this way also sets the point with
    /// [`ContextMenu::open_at`].
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// The menu's accessible name.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Open the menu with its corner at `pos` on the next pass, for an
    /// app that decides where itself.
    pub fn open_at(self, ctx: &Context, pos: Pos2) -> Self {
        remember_point(ctx, self.id, pos);
        super::engine::set_open(ctx, self.id, true);
        self
    }

    /// Draw the menu for `target`. `add` builds the rows while it is open.
    pub fn show<R>(
        self,
        target: &Response,
        t: &Tokens,
        add: impl FnOnce(&mut MenuUi<'_>) -> R,
    ) -> MenuResponse<R> {
        let ctx = target.ctx.clone();
        let id = self.id;
        let mut open = match self.open {
            Some(flag) => Open::Controlled(flag),
            None => Open::Uncontrolled { default: false },
        };
        let rtl = crate::theme::is_rtl(&ctx);
        let mut focus = None;
        if target.secondary_clicked() {
            let at = target
                .interact_pointer_pos()
                .unwrap_or_else(|| target.rect.center());
            remember_point(&ctx, id, at);
            open.set(&ctx, id, true);
        } else if target.has_focus() && key_requests_menu(&ctx) {
            remember_point(&ctx, id, keyboard_corner(target.rect, rtl));
            open.set(&ctx, id, true);
            focus = Some(MenuFocus::First);
        } else if long_pressed(&ctx, target) {
            let at = ctx
                .input(|i| i.pointer.press_origin())
                .unwrap_or_else(|| target.rect.center());
            remember_point(&ctx, id, at);
            open.set(&ctx, id, true);
        }
        if let Some(focus) = focus {
            request_menu_focus(&ctx, id, focus);
        }
        let point = ctx
            .data(|d| d.get_temp::<Pos2>(point_key(id)))
            .unwrap_or_else(|| keyboard_corner(target.rect, rtl));
        let mut placement = self
            .placement
            .unwrap_or_else(|| default_placement(t).side_offset(0.0));
        if self.width == MenuWidth::MatchAnchor {
            placement = placement.match_anchor_width(MatchWidth::Exactly);
        }
        let floating = Floating::at(
            id,
            &ctx,
            Rect::from_min_size(point, egui::Vec2::ZERO),
            target.layer_id,
            placement,
            surface::frame(t),
        )
        .trigger(Some(target.id))
        .toggle(false);
        let style = surface::Style {
            width: self.width,
            min_width: t.sizes.menu_width,
            close_on_click: true,
            modal: self.modal,
            name: self.label.map(crate::a11y::name),
            hover_focus: true,
            trigger: Some(target.id),
        };
        let labels = &self.labels;
        let out = surface::show(floating, &ctx, t, id, &style, &mut open, |ui, _| {
            add(&mut MenuUi::new(ui, t, id, labels))
        });
        wire_trigger(target, id, egui::accesskit::HasPopup::Menu, out.open);
        if out.open {
            if self.label.is_none() {
                crate::a11y::set_labelled_by(&ctx, id, target.id);
            }
        } else {
            clear_menu_focus(&ctx, id);
        }
        let mut open_now = out.open;
        let mut closed = out.closed;
        if open_now && tab_leaves(&ctx, target.id) {
            open.set(&ctx, id, false);
            open_now = false;
            closed = Some(DismissReason::FocusOutside);
        }
        MenuResponse {
            inner: out.inner,
            open: open_now,
            opened: out.opened,
            closed,
        }
    }
}

fn default_placement(t: &Tokens) -> Placement {
    Placement::below(t).align(Align::Start)
}

fn point_key(id: Id) -> Id {
    id.with("tokito_ui.context_point")
}

fn remember_point(ctx: &Context, id: Id, at: Pos2) {
    ctx.data_mut(|d| d.insert_temp(point_key(id), at));
}

/// The corner a keyboard-opened menu hangs from.
fn keyboard_corner(target: Rect, rtl: bool) -> Pos2 {
    if rtl {
        pos2(target.right(), target.bottom())
    } else {
        pos2(target.left(), target.bottom())
    }
}

/// `Key::Menu` or `Shift+F10`.
fn key_requests_menu(ctx: &Context) -> bool {
    ctx.input_mut(|i| {
        i.consume_key(Modifiers::NONE, Key::Menu) || i.consume_key(Modifiers::SHIFT, Key::F10)
    })
}

/// A finger has rested on `target` for the long-press time. It fires once per
/// press, and not when the touch became a drag.
fn long_pressed(ctx: &Context, target: &Response) -> bool {
    let fired_key = target.id.with("tokito_ui.long_press_fired");
    let (touching, started, now, dragging) = ctx.input(|i| {
        (
            i.any_touches() || i.has_touch_screen(),
            i.pointer.press_start_time(),
            i.time,
            i.pointer.is_decidedly_dragging(),
        )
    });
    let holding = touching && target.is_pointer_button_down_on() && !dragging;
    let Some(started) = started.filter(|_| holding) else {
        ctx.data_mut(|d| d.remove::<bool>(fired_key));
        return false;
    };
    let delay = f64::from(overlay_tokens(ctx).long_press);
    let held = now - started;
    if held < delay {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(delay - held));
        return false;
    }
    let fired = ctx.data(|d| d.get_temp::<bool>(fired_key).unwrap_or(false));
    ctx.data_mut(|d| d.insert_temp(fired_key, true));
    !fired
}
