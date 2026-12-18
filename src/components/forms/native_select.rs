//! A select-only drop-down: [`native_select`] picks one value from a list.
//!
//! The list is drawn by egui as a floating menu, but the keyboard behaves as in
//! a native select: arrows and typeahead change the value without opening it.
//! Reach for it when a [`radio_group`](super::radio_group) would be too long.
//! It takes [`Choice`] values, so choices can be disabled or put under group
//! headings.
use super::{Choice, Control};
use crate::components::overlays::engine::floating::Floating;
use crate::components::overlays::engine::trigger::wire_trigger;
use crate::components::overlays::engine::{surface_frame, Align, Open, Placement, Surface};
use crate::components::ScrollAreaExt as _;
use crate::{a11y, focus, keyboard, Tokens};
use egui::{AtomExt, Id, Key, Modifiers, Rect, Response, Role, Ui};
use std::hash::Hash;

/// The options for [`native_select`]: the control and its placeholder.
#[must_use]
#[non_exhaustive]
pub struct NativeSelectOptions<'a> {
    /// Identity, name and state of the select.
    pub control: Control<'a>,
    /// Muted text shown on the closed select while nothing is picked.
    pub placeholder: &'a str,
}
impl<'a> NativeSelectOptions<'a> {
    /// Creates options for `control` with an empty placeholder.
    pub fn new(control: Control<'a>) -> Self {
        Self {
            control,
            placeholder: "",
        }
    }
    /// Sets the text shown while nothing is picked.
    pub fn placeholder(mut self, value: &'a str) -> Self {
        self.placeholder = value;
        self
    }
}
/// Draws a closed select showing the picked label (or the placeholder) and a
/// caret, and stores the picked key in `selected`. `None` means nothing is
/// picked. Returns the trigger's response; `.changed()` is true on the frame
/// the pick changes.
///
/// The list opens below the trigger at the trigger's width and scrolls when it
/// is taller than `sizes.menu_scroll_height`. The picked row is marked with a
/// check. Disabled choices are shown dimmed and skipped. With `read_only` the
/// select shows its value but cannot be opened or changed; with no enabled
/// choice it is disabled. A choice's `group` becomes a heading over the
/// choices next to it that share it.
///
/// # Keyboard
///
/// Closed, on the focused select:
///
/// - Up, Down, Left, Right, Home, End, PageUp and PageDown pick the matching
///   enabled choice at once, without wrapping. Down with nothing picked takes
///   the first enabled choice.
/// - Typing the start of a label picks the next enabled choice that matches.
/// - Alt+Down, Space or Enter opens the list.
///
/// Open:
///
/// - The same keys move the highlight instead of picking.
/// - Enter or Space picks the highlighted choice and closes the list.
/// - Tab picks the highlighted choice and closes the list, then focus moves on.
/// - Escape closes the list and keeps the old pick.
///
/// Clicking a choice picks it and returns focus to the select. Keys are
/// ignored while an IME composition is active.
///
/// # Accessibility
///
/// The trigger has the role `ComboBox`, named by the control's name, with the
/// picked label as its value. It reports a listbox popup, expanded or collapsed,
/// and while open it points at the list and at the highlighted option. The list
/// is a `ListBox` named like the trigger; each choice is a `ListBoxOption` that
/// reports whether it is picked, and each group heading is a `Group`.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut v = None;
/// native_select(
///     ui,
///     &t,
///     NativeSelectOptions::new(Control::new(ui.scope_id().with("view"), "View"))
///         .placeholder("Choose a view"),
///     &[Choice::new(0, "Layout"), Choice::new(1, "Schematic")],
///     &mut v,
/// );
/// # });
/// ```
pub fn native_select<K: Copy + Eq + Hash + std::fmt::Debug>(
    ui: &mut Ui,
    t: &Tokens,
    opts: NativeSelectOptions<'_>,
    choices: &[Choice<'_, K>],
    selected: &mut Option<K>,
) -> Response {
    let c = opts.control;
    let before = *selected;
    let chosen = choices.iter().find(|v| Some(v.key) == *selected);
    let shown = chosen.map_or(opts.placeholder, |v| v.label);
    let size = c.dimensions(ui, t);
    let available = choices.iter().any(|choice| choice.enabled);
    let invalid = c.validation.message().is_some();
    let mut r = ui
        .scope_builder(egui::UiBuilder::new().scope_id(c.id), |ui| {
            // The label is painted below, so the button has no text to pad around: its height is
            // the control's height, as for a number field.
            ui.spacing_mut().button_padding.y = 0.0;
            let mut button = egui::Button::new("").min_size(size);
            if invalid {
                button = button.stroke(egui::Stroke::NONE);
            }
            ui.add_enabled(c.enabled && available, button)
        })
        .inner;
    let popup_id = c.id.with("list");
    let active_id = c.id.with("highlight");
    let enabled: Vec<_> = choices.iter().filter(|v| v.enabled).collect();
    let labels: Vec<_> = enabled.iter().map(|v| v.label).collect();
    let selected_pos = enabled.iter().position(|v| Some(v.key) == *selected);
    let writable = r.enabled() && !c.read_only && !enabled.is_empty();
    let mut state = Open::Uncontrolled { default: false };
    let mut open = writable && state.get(ui.ctx(), popup_id);
    let previous_active = ui.data(|d| d.get_temp::<Id>(active_id));
    let mut active = previous_active
        .and_then(|key| enabled.iter().position(|v| c.id.with(v.key) == key))
        .or(selected_pos)
        .unwrap_or(0);
    if r.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                r.id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    escape: open,
                    ..Default::default()
                },
            )
        });
    }
    let focused = r.has_focus() && !keyboard::composing(ui.ctx()) && writable;
    let mut accept = false;
    if open && ui.input(|i| i.key_pressed(Key::Tab)) {
        accept = true;
        open = false;
    } else if focused && ui.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowDown)) {
        open = true;
        active = selected_pos.unwrap_or(0);
    } else if r.clicked() && writable {
        r.request_focus();
        if open && !r.clicked_by(egui::PointerButton::Primary) {
            accept = true;
        }
        open = !open;
        if open {
            active = selected_pos.unwrap_or(0);
        }
    } else if focused {
        if open
            && ui.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Enter)
                    || i.consume_key(Modifiers::NONE, Key::Space)
            })
        {
            accept = true;
            open = false;
        } else if let Some(next) = keyboard::Roving::new(keyboard::Axis::Both)
            .wrap(false)
            .navigate_labels(
                ui.ctx(),
                c.id,
                &labels,
                if open {
                    active
                } else {
                    selected_pos.unwrap_or(0)
                },
            )
        {
            active = if !open
                && selected_pos.is_none()
                && ui.input(|i| {
                    i.raw.events.iter().any(|e| {
                        matches!(
                            e,
                            egui::Event::Key {
                                key: Key::ArrowDown,
                                pressed: true,
                                ..
                            }
                        )
                    })
                }) {
                0
            } else {
                next
            };
            accept = !open;
        }
    }
    let pressed = writable && r.is_pointer_button_down_on();
    if open || invalid || pressed {
        let fill = if pressed {
            crate::theme::pressed(t.colors.card_hover, t)
        } else if open {
            t.colors.card_hover
        } else {
            egui::Color32::TRANSPARENT
        };
        ui.painter().rect(
            r.rect,
            t.radius.rounding_sm(),
            fill,
            egui::Stroke::new(
                t.sizes.stroke,
                c.validation.border(t, t.colors.border_strong),
            ),
            if invalid {
                egui::StrokeKind::Outside
            } else {
                egui::StrokeKind::Inside
            },
        );
    }
    let rtl = crate::theme::is_rtl(ui.ctx());
    let ink = if !r.enabled() {
        t.colors.disabled_foreground
    } else if chosen.is_some() {
        t.colors.foreground
    } else {
        t.colors.muted_foreground
    };
    let caret_size = t.sizes.icon_sm;
    let inset = t.spacing.s2;
    let text_area = if rtl {
        egui::Rect::from_min_max(
            r.rect.min + egui::vec2(inset * 2.0 + caret_size, 0.0),
            r.rect.max - egui::vec2(inset, 0.0),
        )
    } else {
        egui::Rect::from_min_max(
            r.rect.min + egui::vec2(inset, 0.0),
            r.rect.max - egui::vec2(inset * 2.0 + caret_size, 0.0),
        )
    };
    let alignment = if rtl {
        egui::Align2::RIGHT_CENTER
    } else {
        egui::Align2::LEFT_CENTER
    };
    let anchor = alignment.pos_in_rect(&text_area);
    ui.painter_at(text_area).text(
        anchor,
        alignment,
        shown,
        egui::TextStyle::Body.resolve(ui.style()),
        ink,
    );
    let caret_x = if rtl {
        r.rect.left() + inset + caret_size / 2.0
    } else {
        r.rect.right() - inset - caret_size / 2.0
    };
    ui.painter().text(
        egui::pos2(caret_x, r.rect.center().y),
        egui::Align2::CENTER_CENTER,
        crate::icons::ph::CARET_DOWN,
        crate::icons::font(caret_size),
        ink,
    );
    state.set(ui.ctx(), popup_id, open);
    let ctx = ui.ctx().clone();
    let list = Floating::from_trigger(
        popup_id,
        &r,
        Placement::below(t).align(Align::Start),
        surface_frame(t, Surface::Menu),
    )
    .toggle(false)
    .role(Role::ListBox)
    .name(Some(a11y::name(c.name)))
    .width(Some(r.rect.width()))
    .close_reason(crate::components::overlays::engine::DismissReason::ItemSelected)
    .show(&ctx, t, &mut state, |ui, _| {
        egui::ScrollArea::vertical()
            .max_height(t.sizes.menu_scroll_height)
            .show_themed(ui, t, |ui| {
                // Every row reserves the same gutter for the check, so a checked label does not
                // shift against its unchecked neighbours, and group headings start at the label.
                let gutter = t.sizes.icon_sm;
                let label_inset =
                    ui.spacing().button_padding.x + gutter + ui.spacing().icon_spacing;
                let mut rows = |ui: &mut Ui, rows: &[Choice<'_, K>], heading: Option<Rect>| {
                    for (position, choice) in rows.iter().enumerate() {
                        let highlighted = enabled.get(active).is_some_and(|v| v.key == choice.key);
                        let mark = if Some(choice.key) == *selected {
                            crate::icons::ph::CHECK
                        } else {
                            ""
                        };
                        let option = ui
                            .push_id(choice.key, |ui| {
                                ui.add_enabled(
                                    choice.enabled,
                                    egui::Button::selectable(
                                        highlighted,
                                        (
                                            egui::RichText::new(mark)
                                                .font(crate::icons::font(gutter))
                                                .atom_size(egui::vec2(gutter, gutter)),
                                            choice.label,
                                        ),
                                    )
                                    .min_size(focus::target(
                                        t,
                                        egui::vec2(ui.available_width(), c.size.height(t)),
                                    )),
                                )
                            })
                            .inner;
                        ui.memory_mut(|m| m.ignore_focus(option.id));
                        a11y::describe(&option, Role::ListBoxOption, choice.label);
                        a11y::selected(&option, Some(choice.key) == *selected);
                        if highlighted {
                            a11y::set_active_descendant(ui.ctx(), r.id, option.id);
                            if previous_active != Some(c.id.with(choice.key)) {
                                // The first row of a group scrolls its heading into view too.
                                match heading.filter(|_| position == 0) {
                                    Some(heading) => {
                                        ui.scroll_to_rect(option.rect.union(heading), None)
                                    }
                                    None => option.scroll_to_me(None),
                                }
                            }
                        }
                        if option.clicked() {
                            *selected = Some(choice.key);
                            ui.close();
                            r.request_focus();
                        }
                    }
                };
                for block in choices.chunk_by(|a, b| a.group == b.group) {
                    if let Some(title) = block[0].group {
                        a11y::group(ui, popup_id.with(block[0].key), Role::Group, title, |ui| {
                            let heading = egui::Frame::NONE
                                .inner_margin(egui::Margin {
                                    left: label_inset.round() as i8,
                                    ..Default::default()
                                })
                                .show(ui, |ui| ui.strong(title))
                                .response
                                .rect;
                            rows(ui, block, Some(heading));
                        });
                    } else {
                        rows(ui, block, None);
                    }
                }
            });
    });
    open = list.open;
    if accept {
        if let Some(v) = enabled.get(active) {
            *selected = Some(v.key);
        }
    }
    ui.data_mut(|d| {
        if open {
            if let Some(v) = enabled.get(active) {
                d.insert_temp(active_id, c.id.with(v.key));
            }
        } else {
            d.remove::<Id>(active_id);
        }
    });
    c.decorate(ui, &r, Role::ComboBox);
    wire_trigger(&r, popup_id, egui::accesskit::HasPopup::Listbox, open);
    a11y::node(&r, |n| {
        n.set_value(
            choices
                .iter()
                .find(|v| Some(v.key) == *selected)
                .map_or("", |v| v.label),
        )
    });
    if before != *selected {
        r.mark_changed();
    }
    focus::ring(ui, &r);
    r
}
