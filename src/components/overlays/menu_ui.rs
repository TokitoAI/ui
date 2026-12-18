//! The content builder of every menu: items, checkbox and radio items,
//! labels, groups, separators and submenus.
use super::engine::floating::Floating;
use super::engine::{Align, DismissReason, Open, Placement, Side};
use super::menu::{
    label_row, menu_row, menu_scroll, menu_separator_named, open_sub, request_menu_focus,
    set_open_sub, MenuFocus, RowToggle, SubSlot,
};
use super::menu_item::MenuItem;
use super::menu_nav::frame_focused;
use super::menu_surface::{self as surface, MenuWidth};
use crate::components::CheckState;
use crate::Tokens;
use egui::{Id, Key, Modifiers, Response, Role, Ui, UiBuilder};
use std::hash::Hash;

/// The words a menu announces.
///
/// ```
/// use tokito_ui::components::overlays::MenuLabels;
/// let mut labels = MenuLabels::default();
/// labels.separator = "Séparateur".to_owned();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct MenuLabels {
    /// The accessible name of a separator.
    pub separator: String,
}

impl Default for MenuLabels {
    fn default() -> Self {
        Self {
            separator: "Separator".to_owned(),
        }
    }
}

/// Builds the rows of a menu. Every menu, [`DropdownMenu`](super::DropdownMenu),
/// [`ContextMenu`](super::ContextMenu), a [`Menubar`](super::Menubar) menu and a
/// submenu, hands one to its content closure.
///
/// Arrow keys, Home and End, and typeahead move between the rows that were
/// added and are enabled. Enter and Space activate. Choosing a row closes
/// the menu unless the item says [`keep_open`](MenuItem::keep_open).
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::{DropdownMenu, MenuItem, MenuItemVariant};
/// let t = tokito_ui::Tokens::dark();
/// let mut show_bar = true;
/// let mut side = 0;
/// let trigger = ui.button("Open");
/// let _ = DropdownMenu::new("demo").show(&trigger, &t, |m| {
///     m.label("My account");
///     m.separator();
///     if m.item(MenuItem::new("Profile").shortcut("⇧⌘P")).clicked() {
///         // go to the profile
///     }
///     m.checkbox_item("Status bar", &mut show_bar);
///     m.radio_group(&mut side, |g| {
///         g.item(0, "Left");
///         g.item(1, "Right");
///     });
///     m.sub_menu(MenuItem::new("Invite users"), |m| {
///         m.item(MenuItem::new("Email"));
///     });
///     m.item(MenuItem::new("Log out").variant(MenuItemVariant::Destructive));
/// });
/// # });
/// ```
pub struct MenuUi<'u> {
    ui: &'u mut Ui,
    t: &'u Tokens,
    menu: Id,
    labels: &'u MenuLabels,
}

impl<'u> MenuUi<'u> {
    pub(super) fn new(ui: &'u mut Ui, t: &'u Tokens, menu: Id, labels: &'u MenuLabels) -> Self {
        Self {
            ui,
            t,
            menu,
            labels,
        }
    }

    /// A row. Test the returned [`Response`] with `.clicked()`.
    pub fn item(&mut self, item: MenuItem<'_>) -> Response {
        menu_row(self.ui, self.t, item.row())
    }

    /// A checkbox item. A click flips `checked` and closes the menu.
    pub fn checkbox_item(&mut self, label: &str, checked: &mut bool) -> Response {
        let mut state = CheckState::from(*checked);
        let response = self.checkbox_item_with(MenuItem::new(label), &mut state);
        *checked = state == CheckState::On;
        response
    }

    /// A checkbox item with the full [`MenuItem`] options and a tri-state
    /// value. `response.changed()` is true on the pass it was clicked.
    pub fn checkbox_item_with(&mut self, item: MenuItem<'_>, state: &mut CheckState) -> Response {
        let row = item.row().toggle(RowToggle::Checkbox(*state));
        let mut response = menu_row(self.ui, self.t, row);
        if response.clicked() {
            *state = state.toggled();
            response.mark_changed();
        }
        response
    }

    /// A group of radio items that share one value.
    pub fn radio_group<V: PartialEq + Clone>(
        &mut self,
        value: &mut V,
        add: impl FnOnce(&mut RadioGroupUi<'_, '_, V>),
    ) {
        let (t, menu, labels) = (self.t, self.menu, self.labels);
        self.ui.scope_builder(
            UiBuilder::new()
                .id_salt("tokito_ui.radio_group")
                .accessibility_role(Role::RadioGroup),
            |ui| {
                let mut group = RadioGroupUi {
                    menu: MenuUi::new(ui, t, menu, labels),
                    value,
                };
                add(&mut group);
            },
        );
    }

    /// A section label.
    pub fn label(&mut self, text: &str) {
        label_row(self.ui, self.t, text, "", false);
    }

    /// A section label inset to line up with rows that have an icon or a
    /// check slot (shadcn `DropdownMenuLabel inset`).
    pub fn label_inset(&mut self, text: &str) {
        label_row(self.ui, self.t, text, "", true);
    }

    /// A hairline between sections. Assistive technology sees a separator.
    pub fn separator(&mut self) {
        menu_separator_named(self.ui, self.t, &self.labels.separator);
    }

    /// Rows that belong together. Assistive technology announces `label`
    /// when focus enters the group.
    pub fn group<R>(&mut self, label: Option<&str>, add: impl FnOnce(&mut MenuUi<'_>) -> R) -> R {
        let (t, menu, labels) = (self.t, self.menu, self.labels);
        let name = label.map(crate::a11y::name);
        self.ui
            .scope_builder(
                UiBuilder::new()
                    .id_salt(("tokito_ui.menu_group", label))
                    .accessibility_role(Role::Group),
                |ui| {
                    if let Some(name) = name {
                        ui.ctx()
                            .accesskit_node_builder(ui.unique_id(), |n| n.set_label(name));
                    }
                    if let Some(text) = label {
                        label_row(ui, t, text, "", false);
                    }
                    add(&mut MenuUi::new(ui, t, menu, labels))
                },
            )
            .inner
    }

    /// A short explanation, for example why a row is missing.
    pub fn note(&mut self, text: &str) {
        super::menu::menu_note(self.ui, self.t, text);
    }

    /// Rows in a list that scrolls past `sizes.menu_scroll_height`.
    pub fn scroll<R>(
        &mut self,
        id: impl Hash + std::fmt::Debug,
        add: impl FnOnce(&mut MenuUi<'_>) -> R,
    ) -> R {
        let (t, menu, labels) = (self.t, self.menu, self.labels);
        menu_scroll(self.ui, t, id, |ui| {
            add(&mut MenuUi::new(ui, t, menu, labels))
        })
    }

    /// The raw [`Ui`], for a custom row. Rows it adds with [`menu_row`] still
    /// take part in keyboard navigation.
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }

    /// An item that opens a submenu. It opens on a click, on the arrow toward
    /// the end edge (Right, or Left under RTL), and when the pointer rests on
    /// it; the pointer may cross other rows on its way to the submenu.
    /// Returns what `add` returned while the submenu is showing.
    pub fn sub_menu<R>(
        &mut self,
        item: MenuItem<'_>,
        add: impl FnOnce(&mut MenuUi<'_>) -> R,
    ) -> Option<R> {
        let ctx = self.ui.ctx().clone();
        let (t, labels) = (self.t, self.labels);
        let row_id = self.ui.next_auto_id();
        let sub = row_id.with("tokito_ui.submenu");
        let mut open = Open::Uncontrolled { default: false };
        let was_open = open.get(&ctx, sub);
        let mut row = item.row().submenu(true);
        row.active = was_open;
        let enabled = self.ui.is_enabled() && !row.disabled;
        let response = menu_row(self.ui, t, row);
        crate::a11y::expanded(&response, was_open);
        if was_open {
            crate::a11y::set_controls(&ctx, response.id, &[sub]);
        }
        let rtl = crate::theme::is_rtl(&ctx);
        let toward = if rtl { Key::ArrowLeft } else { Key::ArrowRight };
        let away = if rtl { Key::ArrowRight } else { Key::ArrowLeft };
        let mut want_open = false;
        let mut by_keyboard = false;
        if enabled {
            if response.has_focus() && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, toward)) {
                want_open = true;
                by_keyboard = true;
            }
            if response.clicked() {
                want_open = true;
                by_keyboard |= !ctx.input(|i| i.pointer.any_click());
            }
            want_open |= hover_intent(&ctx, response.id, response.hovered());
        }
        if want_open && !was_open {
            if let Some(prev) = open_sub(&ctx, self.menu).filter(|s| s.sub != sub) {
                super::engine::set_open(&ctx, prev.sub, false);
            }
            super::engine::set_open(&ctx, sub, true);
            set_open_sub(
                &ctx,
                self.menu,
                Some(SubSlot {
                    sub,
                    trigger: response.id,
                    rect: response.rect,
                }),
            );
            if by_keyboard {
                request_menu_focus(&ctx, sub, MenuFocus::First);
            }
        }
        let gap = t.spacing.s1 + t.sizes.stroke;
        let placement = Placement::new(t, Side::End)
            .align(Align::Start)
            .side_offset(gap)
            .align_offset(-gap);
        let style = surface::Style {
            width: MenuWidth::Auto,
            min_width: t.sizes.menu_width,
            close_on_click: true,
            modal: false,
            name: None,
            hover_focus: true,
            trigger: Some(response.id),
        };
        let floating = Floating::at(
            sub,
            &ctx,
            response.rect,
            response.layer_id,
            placement,
            surface::frame(t),
        )
        .trigger(Some(response.id))
        .toggle(false)
        .avoid_ancestors(true);
        let trigger = response.id;
        let out = surface::show(floating, &ctx, t, sub, &style, &mut open, |ui, _| {
            let r = add(&mut MenuUi::new(ui, t, sub, labels));
            if frame_focused(&ctx) && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, away)) {
                super::engine::set_open(&ctx, sub, false);
                ctx.memory_mut(|m| m.request_focus(trigger));
            }
            r
        });
        if out.open {
            crate::a11y::set_labelled_by(&ctx, sub, response.id);
            if let Some(placed) = out.placed {
                set_open_sub(
                    &ctx,
                    self.menu,
                    Some(SubSlot {
                        sub,
                        trigger: response.id,
                        rect: placed.rect,
                    }),
                );
            }
        } else if open_sub(&ctx, self.menu).is_some_and(|s| s.sub == sub) {
            set_open_sub(&ctx, self.menu, None);
        }
        if out.closed == Some(DismissReason::ItemSelected) {
            self.ui.close();
        }
        out.inner
    }
}

/// The pointer arrived on a row or moved on it. A row that merely sits under
/// a still pointer does not count, so a submenu closed from the keyboard
/// stays closed.
fn hover_intent(ctx: &egui::Context, row: Id, hovered: bool) -> bool {
    let key = row.with("tokito_ui.hover_seen");
    let seen = ctx.data(|d| d.get_temp::<bool>(key).unwrap_or(false));
    ctx.data_mut(|d| d.insert_temp(key, hovered));
    hovered && (!seen || ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO))
}

/// The items of a [`MenuUi::radio_group`].
pub struct RadioGroupUi<'a, 'u, V> {
    menu: MenuUi<'u>,
    value: &'a mut V,
}

impl<V: PartialEq + Clone> RadioGroupUi<'_, '_, V> {
    /// A radio item. A click selects it and closes the menu.
    pub fn item(&mut self, value: V, label: &str) -> Response {
        self.item_with(value, MenuItem::new(label))
    }

    /// A radio item with the full [`MenuItem`] options.
    pub fn item_with(&mut self, value: V, item: MenuItem<'_>) -> Response {
        let row = item.row().toggle(RowToggle::Radio(*self.value == value));
        let mut response = menu_row(self.menu.ui, self.menu.t, row);
        if response.clicked() && *self.value != value {
            *self.value = value;
            response.mark_changed();
        }
        response
    }
}
