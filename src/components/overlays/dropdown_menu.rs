//! The dropdown menu: a menu that opens from a trigger button.
use super::engine::floating::Floating;
use super::engine::trigger::wire_trigger;
use super::engine::{DismissReason, MatchWidth, Open, Placement};
use super::menu::{clear_menu_focus, menu_has_focus, request_menu_focus, MenuFocus};
use super::menu_surface::{self as surface, default_placement, MenuResponse, MenuWidth};
use super::menu_ui::{MenuLabels, MenuUi};
use crate::Tokens;
use egui::{Context, FocusDirection, Id, Key, Modifiers, Response};
use std::hash::Hash;

/// A menu that opens below a trigger (shadcn `DropdownMenu`, Radix
/// `DropdownMenu`, the APG Menu Button with Menu).
///
/// `Enter`, `Space` and `Down` on the focused trigger open it and focus the
/// first item; `Up` focuses the last. `Down` and `Up` move between items and
/// wrap, `Home` and `End` jump, a printable character runs typeahead, and
/// `Enter` or `Space` activates. `Escape` closes the menu and returns focus to
/// the trigger; `Tab` closes it and moves on. A pointer press outside closes
/// it. By default the menu is modal, as in Radix: nothing outside it reacts
/// while it is open (turn that off with [`modal`](Self::modal)).
///
/// The trigger gets the `Menu` popup role, `expanded` and `controls`; the menu
/// has the `Menu` role, labelled by the trigger.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::{DropdownMenu, MenuItem};
/// let t = tokito_ui::Tokens::dark();
/// let trigger = ui.button("Open");
/// let out = DropdownMenu::new("account").show(&trigger, &t, |m| {
///     m.label("My account");
///     m.separator();
///     m.item(MenuItem::new("Profile").shortcut("⇧⌘P")).clicked()
/// });
/// if out.inner == Some(true) {
///     // the Profile item was chosen
/// }
/// # });
/// ```
#[must_use]
pub struct DropdownMenu<'a> {
    id: Id,
    placement: Option<Placement>,
    width: MenuWidth,
    modal: bool,
    open: Option<&'a mut bool>,
    default_open: bool,
    label: Option<&'a str>,
    labels: MenuLabels,
}

impl<'a> DropdownMenu<'a> {
    /// A menu keyed by `id`, which must be stable and unique.
    pub fn new(id: impl Hash + std::fmt::Debug) -> Self {
        Self::from_id(Id::unique(id))
    }

    pub(super) fn from_id(id: Id) -> Self {
        Self {
            id,
            placement: None,
            width: MenuWidth::Auto,
            modal: true,
            open: None,
            default_open: false,
            label: None,
            labels: MenuLabels::default(),
        }
    }

    /// The words the menu announces. Defaults to English.
    pub fn labels(mut self, labels: MenuLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Where the menu goes. The default is below the trigger, aligned to its
    /// start edge (its right edge under RTL), flipping and shifting to stay
    /// on screen.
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
    /// itself.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether an uncontrolled menu starts open.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// The menu's accessible name. Without one the trigger names it.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Draw the menu for `trigger`, a click on which toggles it. `add` builds
    /// the rows while the menu is open.
    pub fn show<R>(
        self,
        trigger: &Response,
        t: &Tokens,
        add: impl FnOnce(&mut MenuUi<'_>) -> R,
    ) -> MenuResponse<R> {
        let ctx = trigger.ctx.clone();
        let id = self.id;
        let mut open = match self.open {
            Some(flag) => Open::Controlled(flag),
            None => Open::Uncontrolled {
                default: self.default_open,
            },
        };
        let was_open = open.get(&ctx, id);
        let mut placement = self
            .placement
            .unwrap_or_else(|| default_placement(t, self.width));
        if self.width == MenuWidth::MatchAnchor {
            placement = placement.match_anchor_width(MatchWidth::Exactly);
        }
        let mut opening_focus = None;
        if !was_open && trigger.has_focus() {
            opening_focus = ctx.input_mut(|i| {
                if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                    Some(MenuFocus::First)
                } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    Some(MenuFocus::Last)
                } else {
                    None
                }
            });
            if opening_focus.is_some() {
                open.set(&ctx, id, true);
            }
        }
        if !was_open && trigger.clicked() && !ctx.input(|i| i.pointer.any_click()) {
            opening_focus = Some(MenuFocus::First);
        }
        let swallow_key = id.with("tokito_ui.swallow_release");
        let mut closed = None;
        if was_open && self.modal && pressed_on(&ctx, trigger) {
            // A modal menu blocks its trigger, so a press on it closes the menu.
            open.set(&ctx, id, false);
            closed = Some(DismissReason::Trigger);
            ctx.data_mut(|d| d.insert_temp(swallow_key, true));
        }
        // The release that ends a press which closed the menu is not a click
        // that opens it again.
        let swallow = ctx.input(|i| i.pointer.any_released())
            && ctx
                .data_mut(|d| d.remove_temp::<bool>(swallow_key))
                .is_some();
        if let Some(focus) = opening_focus {
            request_menu_focus(&ctx, id, focus);
        }
        let mut floating = Floating::from_trigger(id, trigger, placement, surface::frame(t));
        if swallow {
            floating = floating.toggle(false);
        }
        let style = surface::Style {
            width: self.width,
            min_width: t.sizes.menu_width,
            close_on_click: true,
            modal: self.modal,
            name: self.label.map(crate::a11y::name),
            hover_focus: true,
            trigger: Some(trigger.id),
        };
        let labels = &self.labels;
        let out = surface::show(floating, &ctx, t, id, &style, &mut open, |ui, _| {
            add(&mut MenuUi::new(ui, t, id, labels))
        });
        wire_trigger(trigger, id, egui::accesskit::HasPopup::Menu, out.open);
        if out.open {
            if self.label.is_none() {
                crate::a11y::set_labelled_by(&ctx, id, trigger.id);
            }
        } else {
            clear_menu_focus(&ctx, id);
        }
        let mut open_now = out.open;
        let mut closed = out.closed.or(closed);
        if open_now && tab_leaves(&ctx, trigger.id) {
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

/// A primary press landed on `trigger` this pass.
fn pressed_on(ctx: &Context, trigger: &Response) -> bool {
    ctx.input(|i| {
        i.pointer.any_pressed()
            && i.pointer
                .press_origin()
                .is_some_and(|p| trigger.interact_rect.contains(p))
    })
}

/// `Tab` pressed while a menu row has focus: take the key, put focus on the
/// trigger and move one stop on, so the menu closes and the page carries on
/// from where the menu opened.
pub(super) fn tab_leaves(ctx: &Context, trigger: Id) -> bool {
    if !menu_has_focus(ctx) {
        return false;
    }
    let direction = ctx.input_mut(|i| {
        if i.consume_key(Modifiers::NONE, Key::Tab) {
            Some(FocusDirection::Next)
        } else if i.consume_key(Modifiers::SHIFT, Key::Tab) {
            Some(FocusDirection::Previous)
        } else {
            None
        }
    });
    let Some(direction) = direction else {
        return false;
    };
    ctx.memory_mut(|m| {
        m.request_focus(trigger);
        m.move_focus(direction);
    });
    true
}
