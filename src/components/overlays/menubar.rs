//! The menubar: a row of menu triggers that share one open menu.
use super::dropdown_menu::DropdownMenu;
use super::engine::{Align, Placement};
use super::menu::{menu_has_focus, request_menu_focus, MenuFocus};
use super::menu_item::MenuItem;
use super::menu_ui::{MenuLabels, MenuUi};
use crate::keyboard::{Axis, RovingFocus};
use crate::theme::weighted_galley;
use crate::Tokens;
use egui::{
    vec2, Align as Cross, Color32, Context, Frame, Id, Key, Modifiers, Response, Role, Sense,
    Stroke, Ui, UiBuilder,
};
use std::hash::Hash;

/// A bar of menus (shadcn `Menubar`, the APG Menubar pattern).
///
/// The bar is one Tab stop. `Left` and `Right` move between its triggers and
/// wrap (mirrored under RTL), `Home` and `End` jump, and a character runs
/// typeahead. `Down`, `Enter` and `Space` open a menu and focus its first
/// item, `Up` focuses the last. While a menu is open, `Left` and `Right` on one
/// of its top-level items move to the neighbouring menu and open it, and the
/// pointer does the same when it moves onto another trigger. `Escape` closes
/// the menu and puts focus back on its trigger.
///
/// The bar has the `MenuBar` role; each trigger is a `MenuItem` that has a
/// popup and reports `expanded`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::{MenuItem, Menubar};
/// let t = tokito_ui::Tokens::dark();
/// let out = Menubar::new("app_menu").show(ui, &t, |bar| {
///     bar.menu("File", |m| {
///         m.item(MenuItem::new("New tab").shortcut("⌘T"));
///         m.separator();
///         m.item(MenuItem::new("Print…").shortcut("⌘P"));
///     });
///     bar.menu("Edit", |m| {
///         m.item(MenuItem::new("Undo").shortcut("⌘Z"));
///     });
/// });
/// let _open: Option<usize> = out.open_menu;
/// # });
/// ```
#[must_use]
pub struct Menubar {
    id: Id,
    labels: MenuLabels,
}

/// What a [`Menubar`] did.
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub struct MenubarResponse<R> {
    /// What the content closure returned.
    pub inner: R,
    /// The index of the menu that is open, in the order they were added.
    pub open_menu: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default)]
struct BarState {
    open: Option<usize>,
    current: usize,
}

impl Menubar {
    /// A bar keyed by `id`, which must be stable and unique.
    pub fn new(id: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(id),
            labels: MenuLabels::default(),
        }
    }

    /// The words the bar's menus announce. Defaults to English.
    pub fn labels(mut self, labels: MenuLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Draw the bar. `add` adds one [`MenubarUi::menu`] per trigger.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add: impl FnOnce(&mut MenubarUi<'_>) -> R,
    ) -> MenubarResponse<R> {
        let ctx = ui.ctx().clone();
        let Self { id, labels } = self;
        let state: BarState = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let frame = Frame::new()
            .fill(t.colors.background)
            .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
            .corner_radius(t.radius.rounding_md())
            .inner_margin(egui::Margin::same(t.spacing.s1 as i8))
            .shadow(t.elevation.sm);
        let row_height = crate::focus::target(t, vec2(0.0, t.sizes.control_compact)).y;
        // Under RTL the row of triggers starts at the right, so it cannot
        // shrink to its content by itself: remember its width and give the
        // bar that much, against the end edge.
        let rtl = crate::theme::is_rtl(&ctx);
        let width_key = id.with("tokito_ui.bar_width");
        let known: Option<f32> = ctx.data(|d| d.get_temp(width_key));
        let pad = frame.total_margin().sum().x;
        let mut used = 0.0;
        let draw = |ui: &mut Ui| {
            frame
                .show(ui, |ui| {
                    ui.scope_builder(
                        UiBuilder::new()
                            .id_salt(id)
                            .accessibility_role(Role::MenuBar),
                        |ui| {
                            let size = vec2(ui.available_width(), row_height);
                            let layout = crate::theme::horizontal(&ctx, Cross::Center);
                            let row = ui.allocate_ui_with_layout(size, layout, |ui| {
                                ui.spacing_mut().item_spacing.x = t.spacing.s1;
                                let mut bar = MenubarUi {
                                    ui,
                                    t,
                                    id,
                                    state,
                                    index: 0,
                                    items: Vec::new(),
                                    labels,
                                };
                                let r = add(&mut bar);
                                (r, bar.state, bar.items)
                            });
                            used = row.response.rect.width();
                            row.inner
                        },
                    )
                    .inner
                })
                .inner
        };
        let (inner, mut state, items) = match known.filter(|_| rtl) {
            Some(width) => {
                ui.with_layout(egui::Layout::top_down(Cross::Max), |ui| {
                    let layout = egui::Layout::top_down(Cross::Min);
                    ui.allocate_ui_with_layout(vec2(width + pad, 0.0), layout, draw)
                        .inner
                })
                .inner
            }
            None => draw(ui),
        };
        if rtl && known.is_none_or(|w| (w - used).abs() > 0.5) {
            ctx.data_mut(|d| d.insert_temp(width_key, used));
            ctx.request_discard("menubar width changed");
        }
        move_between_menus(&ctx, &mut state, &items);
        let enabled: Vec<_> = items
            .iter()
            .map(|b| (b.id, b.label.as_str(), b.enabled))
            .collect();
        if !enabled.is_empty() {
            let moved = RovingFocus::new(id, Axis::Horizontal).update(
                &ctx,
                &enabled,
                state.current.min(enabled.len() - 1),
            );
            let focused = ctx.memory(|m| m.focused());
            if let Some(i) = moved.or_else(|| enabled.iter().position(|b| Some(b.0) == focused)) {
                state.current = i;
            }
        }
        ctx.data_mut(|d| d.insert_temp(id, state));
        MenubarResponse {
            inner,
            open_menu: state.open,
        }
    }
}

/// One trigger of the bar, for keyboard navigation.
struct BarItem {
    id: Id,
    menu: Id,
    label: String,
    enabled: bool,
}

/// Adds the menus of a [`Menubar`].
pub struct MenubarUi<'u> {
    ui: &'u mut Ui,
    t: &'u Tokens,
    id: Id,
    state: BarState,
    index: usize,
    items: Vec<BarItem>,
    labels: MenuLabels,
}

impl MenubarUi<'_> {
    /// A menu opened by a trigger labelled `label`. Returns what `add`
    /// returned while the menu is open.
    pub fn menu<R>(&mut self, label: &str, add: impl FnOnce(&mut MenuUi<'_>) -> R) -> Option<R> {
        self.menu_with(MenuItem::new(label), add)
    }

    /// A menu whose trigger is described by `trigger`: its label, and whether
    /// it is disabled.
    pub fn menu_with<R>(
        &mut self,
        trigger: MenuItem<'_>,
        add: impl FnOnce(&mut MenuUi<'_>) -> R,
    ) -> Option<R> {
        let t = self.t;
        let ctx = self.ui.ctx().clone();
        let index = self.index;
        self.index += 1;
        let row = trigger.row();
        let enabled = self.ui.is_enabled() && !row.disabled;
        let menu = Id::unique(("tokito_ui.menubar", self.id, index));
        let response = bar_trigger(
            self.ui,
            t,
            row.label,
            enabled,
            self.state.open == Some(index),
        );
        self.items.push(BarItem {
            id: response.id,
            menu,
            label: row.typeahead.unwrap_or(row.label).to_owned(),
            enabled,
        });
        let moved = ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
        if enabled
            && moved
            && response.hovered()
            && self.state.open.is_some_and(|open| open != index)
        {
            self.state.open = Some(index);
        }
        let mut open = self.state.open == Some(index) && enabled;
        let gap = t.spacing.s1;
        let placement = Placement::below(t).align(Align::Start).align_offset(-gap);
        let out = DropdownMenu::from_id(menu)
            .modal(false)
            .placement(placement)
            .labels(self.labels.clone())
            .open(&mut open)
            .show(&response, t, add);
        if open {
            self.state.open = Some(index);
        } else if self.state.open == Some(index) {
            self.state.open = None;
        }
        out.inner
    }
}

/// A bar trigger: label text on a rounded fill that shows for hover, focus
/// and the open menu.
fn bar_trigger(ui: &mut Ui, t: &Tokens, label: &str, enabled: bool, open: bool) -> Response {
    let g = weighted_galley(
        ui,
        label,
        t.typography.label,
        t.typography.weight_medium,
        Color32::PLACEHOLDER,
    );
    let size = crate::focus::target(
        t,
        vec2(g.size().x + t.spacing.s2 * 2.0, t.sizes.control_compact),
    );
    let (rect, response) = ui.allocate_exact_size(
        size,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    crate::a11y::describe(&response, Role::MenuItem, label);
    crate::a11y::set_has_popup(&response.ctx, response.id, egui::accesskit::HasPopup::Menu);
    if !enabled {
        crate::a11y::disabled(&response);
    }
    let hv = crate::motion::hover(
        ui,
        response.id,
        enabled && (response.hovered() || response.has_focus() || open),
    );
    ui.painter().rect_filled(
        rect,
        t.radius.rounding_sm(),
        t.colors.row_hover.gamma_multiply(hv),
    );
    crate::focus::ring_inset(ui, &response, rect);
    let ink = if enabled {
        t.colors.foreground
    } else {
        t.colors.disabled_foreground
    };
    ui.painter().galley(rect.center() - g.size() / 2.0, g, ink);
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// While a menu is open, `Left` and `Right` that its items did not take move
/// to the neighbouring enabled menu and open it with its first item focused.
fn move_between_menus(ctx: &Context, state: &mut BarState, items: &[BarItem]) {
    let Some(open) = state.open else {
        return;
    };
    let focused = ctx.memory(|m| m.focused());
    let on_bar = items.iter().any(|b| Some(b.id) == focused);
    if !(menu_has_focus(ctx) || on_bar) {
        return;
    }
    let rtl = crate::theme::is_rtl(ctx);
    let (back, forward) = if rtl {
        (Key::ArrowRight, Key::ArrowLeft)
    } else {
        (Key::ArrowLeft, Key::ArrowRight)
    };
    let step = ctx.input_mut(|i| {
        if i.consume_key(Modifiers::NONE, forward) {
            Some(1)
        } else if i.consume_key(Modifiers::NONE, back) {
            Some(items.len() - 1)
        } else {
            None
        }
    });
    let Some(step) = step else {
        return;
    };
    let n = items.len();
    let next = (1..n)
        .map(|k| (open + k * step) % n)
        .find(|&i| items[i].enabled);
    if let Some(next) = next {
        state.open = Some(next);
        state.current = next;
        request_menu_focus(ctx, items[next].menu, MenuFocus::First);
        ctx.request_repaint();
    }
}
