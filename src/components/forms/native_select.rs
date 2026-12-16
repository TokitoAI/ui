//! Egui-drawn select-only picker with native keyboard navigation.
use super::{Choice, Control};
use crate::{a11y, focus, keyboard, Tokens};
use egui::{Id, Key, Modifiers, Response, Role, Ui};
use std::hash::Hash;

#[must_use]
#[non_exhaustive]
pub struct NativeSelectOptions<'a> {
    pub control: Control<'a>,
    pub placeholder: &'a str,
}
impl<'a> NativeSelectOptions<'a> {
    pub fn new(control: Control<'a>) -> Self {
        Self {
            control,
            placeholder: "",
        }
    }
    pub fn placeholder(mut self, value: &'a str) -> Self {
        self.placeholder = value;
        self
    }
}
/// Select-only picker. Closed arrows and typeahead commit directly. Space or Alt+Down opens the list.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, v: &mut Option<u8>) {
/// native_select(
///     ui,
///     t,
///     NativeSelectOptions::new(Control::new(ui.scope_id().with("view"), "View"))
///         .placeholder("Choose a view"),
///     &[Choice::new(0, "Layout"), Choice::new(1, "Schematic")],
///     v,
/// );
/// # }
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
    let mut open = writable && ui.data(|d| d.get_temp::<bool>(popup_id)).unwrap_or(false);
    if open {
        keyboard::claim_escape(ui.ctx(), c.id);
    }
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
        if open && keyboard::take_escape(ui.ctx(), c.id) {
            open = false;
        } else if open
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
    if open || invalid {
        let fill = if open {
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
    if open {
        let list = egui::Popup::from_response(&r)
            .id(popup_id)
            .open_bool(&mut open)
            .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
            .width(r.rect.width())
            .show(|ui| {
                a11y::group(ui, popup_id.with("options"), Role::ListBox, c.name, |ui| {
                    a11y::set_controls(ui.ctx(), r.id, &[ui.unique_id()]);
                    egui::ScrollArea::vertical()
                        .max_height(t.sizes.menu_scroll_height)
                        .show(ui, |ui| {
                            let mut rows = |ui: &mut Ui, rows: &[Choice<'_, K>]| {
                                for choice in rows {
                                    let highlighted =
                                        enabled.get(active).is_some_and(|v| v.key == choice.key);
                                    let option = ui
                                        .push_id(choice.key, |ui| {
                                            ui.add_enabled(
                                                choice.enabled,
                                                egui::Button::selectable(
                                                    highlighted,
                                                    if Some(choice.key) == *selected {
                                                        format!(
                                                            "{}  {}",
                                                            crate::icons::ph::CHECK,
                                                            choice.label
                                                        )
                                                    } else {
                                                        choice.label.to_owned()
                                                    },
                                                )
                                                .min_size(focus::target(
                                                    t,
                                                    egui::vec2(
                                                        ui.available_width(),
                                                        c.size.height(t),
                                                    ),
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
                                            option.scroll_to_me(None);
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
                                    a11y::group(
                                        ui,
                                        popup_id.with(block[0].key),
                                        Role::Group,
                                        title,
                                        |ui| {
                                            ui.strong(title);
                                            rows(ui, block);
                                        },
                                    );
                                } else {
                                    rows(ui, block);
                                }
                            }
                        });
                });
            });
        if list.is_some_and(|x| x.response.should_close()) {
            open = false;
        }
    }
    if accept {
        if let Some(v) = enabled.get(active) {
            *selected = Some(v.key);
        }
    }
    ui.data_mut(|d| {
        d.insert_temp(popup_id, open);
        if open {
            if let Some(v) = enabled.get(active) {
                d.insert_temp(active_id, c.id.with(v.key));
            }
        } else {
            d.remove::<Id>(active_id);
        }
    });
    c.decorate(ui, &r, Role::ComboBox);
    a11y::expanded(&r, open);
    a11y::set_has_popup(ui.ctx(), r.id, egui::accesskit::HasPopup::Listbox);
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
