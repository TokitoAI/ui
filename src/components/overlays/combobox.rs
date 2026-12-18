//! Combobox: an editable field with a filtered list of options, for one
//! value or several shown as chips.
//!
//! It follows the WAI-ARIA combobox with list autocomplete: focus stays in the
//! text field, the list highlight is virtual, and Down, Up, Enter and Escape
//! drive the list while every other key edits the text.
use super::command::{empty_state, input_row, loading_row, match_score, PickerLabels};
use super::engine::floating::Floating;
use super::engine::trigger::wire_trigger;
use super::engine::{
    frame_inset, surface_frame, Align, Dismiss, DismissReason, InitialFocus, MatchWidth, Open,
    Placement, Surface,
};
use super::listbox::{self, Flow, NavKeys, OptionSpec, StartAt};
use super::select::{paint_trigger, Look, PickerSize};
use super::*;
use crate::a11y;
use crate::icons;
use crate::tokens::Tokens;
use egui::{
    pos2, vec2, Color32, Id, Key, Margin, Modifiers, Rect, Response, Role, Sense, Stroke, Ui,
};
use std::hash::Hash;

/// One option of a [`Combobox`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ComboItem<V> {
    /// The value the combobox writes when the option is chosen.
    pub value: V,
    /// The text listed for the option. It is what the query matches and what
    /// the field shows once the option is chosen.
    pub label: String,
    /// Extra words the query can match.
    pub keywords: Vec<String>,
    /// Options with the same group are listed together under a heading.
    pub group: Option<String>,
    /// Dim the option and make it impossible to choose.
    pub disabled: bool,
    /// A Phosphor glyph before the label.
    pub icon: Option<String>,
}

impl<V> ComboItem<V> {
    /// An option that writes `value` and is listed as `label`.
    pub fn new(value: V, label: impl Into<String>) -> Self {
        Self {
            value,
            label: label.into(),
            keywords: Vec::new(),
            group: None,
            disabled: false,
            icon: None,
        }
    }
    /// Set extra words that the query can match besides the label.
    pub fn keywords(mut self, words: &[&str]) -> Self {
        self.keywords = words.iter().map(|w| (*w).to_owned()).collect();
        self
    }
    /// Set the heading the option is listed under.
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = Some(group.into());
        self
    }
    /// Set whether the option is disabled.
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
    /// Set a Phosphor glyph to draw before the label.
    pub fn icon(mut self, glyph: impl Into<String>) -> Self {
        self.icon = Some(glyph.into());
        self
    }
}

/// What opens a [`Combobox`] list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ComboTrigger {
    /// The field is the trigger: type to filter.
    #[default]
    Input,
    /// A select-like button opens a popover with a search field and the list
    /// (the shadcn popover-plus-command pattern).
    Button,
}

/// What a [`Combobox`] did this pass.
#[derive(Debug)]
#[non_exhaustive]
#[must_use]
pub struct ComboboxResponse<V> {
    /// The field (or the button trigger).
    pub response: Response,
    /// The chosen value or values changed this pass.
    pub changed: bool,
    /// The text of a new option the user asked for through `creatable`.
    pub created: Option<String>,
    /// The value a chip's remove button, Backspace or a second pick took away.
    pub removed: Option<V>,
    /// Whether the list is open after this pass.
    pub open: bool,
}

enum Choice<'a, V> {
    Single(&'a mut Option<V>),
    Multiple(&'a mut Vec<V>),
}

/// A picker with a text field and a filtered list.
///
/// Build it with [`Combobox::single`] or [`Combobox::multiple`], give it
/// [`Combobox::items`], and call [`Combobox::show`] every frame. Typing
/// filters the list (see [`Combobox::filter`]). A multiple combobox shows each
/// chosen value as a chip and keeps the list open after a pick.
///
/// # Keyboard
///
/// Focus stays in the text field and the list highlight is virtual.
/// With the field focused and the list closed, Down or Alt+Down opens it on
/// the chosen option and Up opens it on the last; typing opens it on the first
/// match. With the list open:
///
/// - Down and Up move the highlight by one option, Page Down and Page Up by a
///   page. Home and End stay with the text field's caret, as in the WAI-ARIA
///   combobox pattern.
/// - Enter picks the highlighted option.
/// - Escape closes the list and keeps focus in the field. With the list
///   closed, Escape clears the text.
/// - Tab or a click elsewhere closes the list.
/// - In a multiple combobox, Backspace in an empty field removes the last
///   chip.
///
/// With [`ComboTrigger::Button`], a click on the button opens a popover with
/// a search field that takes focus; Escape and a press outside close it.
///
/// # Accessibility
///
/// The field (or the button) has role `ComboBox`. The field is named by
/// [`Combobox::label`] or else by the placeholder. The trigger button is named
/// by the label, else by the chosen labels, else by the placeholder. It reports a listbox popup,
/// whether it is expanded, the list it controls and the highlighted option as
/// its active descendant, and invalid or disabled when set. A single
/// combobox's value is the chosen label; a multiple one describes itself with
/// its chosen labels. The list has role `ListBox`; each option is a
/// `ListBoxOption` that reports selected. Each chip's remove button is a
/// `Button` named "Remove" and the label. When nothing matches, the empty text
/// is announced politely.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::{ComboItem, Combobox};
/// let t = tokito_ui::Tokens::dark();
/// let items = [ComboItem::new("rust", "Rust"), ComboItem::new("go", "Go")];
/// let mut chosen: Option<&str> = None;
/// let response = Combobox::single("language", &mut chosen)
///     .items(&items)
///     .placeholder("Pick a language")
///     .show(ui, &t);
/// assert!(!response.changed);
/// # });
/// ```
#[must_use]
pub struct Combobox<'a, V: PartialEq + Clone> {
    id: Id,
    choice: Choice<'a, V>,
    items: &'a [ComboItem<V>],
    query: Option<&'a mut String>,
    filter: ComboFilter,
    create: Option<&'a mut Option<String>>,
    placeholder: &'a str,
    empty_text: &'a str,
    loading: bool,
    size: PickerSize,
    invalid: bool,
    disabled: bool,
    trigger: ComboTrigger,
    label: Option<&'a str>,
    labels: PickerLabels,
}

/// What a row of the list stands for.
#[derive(Clone, Copy)]
enum Pick {
    Item(usize),
    Create,
}

impl<'a, V: PartialEq + Clone> Combobox<'a, V> {
    fn new(id: impl Hash + std::fmt::Debug, choice: Choice<'a, V>) -> Self {
        Self {
            id: Id::unique(id),
            choice,
            items: &[],
            query: None,
            filter: ComboFilter::Contains,
            create: None,
            placeholder: "Search",
            empty_text: "No results.",
            loading: false,
            size: PickerSize::Default,
            invalid: false,
            disabled: false,
            trigger: ComboTrigger::Input,
            label: None,
            labels: PickerLabels::default(),
        }
    }
    /// One value. `None` shows the placeholder.
    pub fn single(id: impl Hash + std::fmt::Debug, value: &'a mut Option<V>) -> Self {
        Self::new(id, Choice::Single(value))
    }
    /// Several values, shown as removable chips.
    pub fn multiple(id: impl Hash + std::fmt::Debug, values: &'a mut Vec<V>) -> Self {
        Self::new(id, Choice::Multiple(values))
    }
    /// Set the options to list.
    pub fn items(mut self, items: &'a [ComboItem<V>]) -> Self {
        self.items = items;
        self
    }
    /// Keep the search text in `query` instead of inside the widget.
    pub fn query(mut self, query: &'a mut String) -> Self {
        self.query = Some(query);
        self
    }
    /// Set how the query narrows the items. [`ComboFilter::Contains`] unless
    /// set.
    pub fn filter(mut self, filter: ComboFilter) -> Self {
        self.filter = filter;
        self
    }
    /// Offer a "Create" row when no option matches the text exactly. Choosing
    /// it writes the text to `on_create` and reports it in
    /// [`ComboboxResponse::created`].
    pub fn creatable(mut self, on_create: &'a mut Option<String>) -> Self {
        self.create = Some(on_create);
        self
    }
    /// Set the text shown in the empty field. `"Search"` by default.
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }
    /// Set the text shown when no option matches. `"No results."` by default.
    pub fn empty_text(mut self, text: &'a str) -> Self {
        self.empty_text = text;
        self
    }
    /// Show a spinner row and mark the list busy.
    pub fn loading(mut self, yes: bool) -> Self {
        self.loading = yes;
        self
    }
    /// Set the field height. [`PickerSize::Default`] unless set.
    pub fn size(mut self, size: PickerSize) -> Self {
        self.size = size;
        self
    }
    /// Mark the value as invalid: a destructive border, and the accessible
    /// invalid state.
    pub fn invalid(mut self, yes: bool) -> Self {
        self.invalid = yes;
        self
    }
    /// Dim the field and make it unable to open.
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
    /// Set what opens the list. [`ComboTrigger::Input`] unless set.
    pub fn trigger(mut self, kind: ComboTrigger) -> Self {
        self.trigger = kind;
        self
    }
    /// The accessible name, for a combobox with no visible label.
    pub fn label(mut self, text: &'a str) -> Self {
        self.label = Some(text);
        self
    }
    /// The words the combobox shows and announces. Defaults to English.
    pub fn labels(mut self, labels: PickerLabels) -> Self {
        self.labels = labels;
        self
    }

    fn selected(&self, i: usize) -> bool {
        let v = &self.items[i].value;
        match &self.choice {
            Choice::Single(c) => c.as_ref() == Some(v),
            Choice::Multiple(c) => c.contains(v),
        }
    }

    fn label_of(&self, v: &V) -> Option<&'a str> {
        self.items
            .iter()
            .find(|i| i.value == *v)
            .map(|i| i.label.as_str())
    }

    /// Draw the field and, while open, the list. Writes the chosen value or
    /// values into the state passed to [`Combobox::single`] or
    /// [`Combobox::multiple`] and says so in [`ComboboxResponse::changed`].
    pub fn show(mut self, ui: &mut Ui, t: &Tokens) -> ComboboxResponse<V> {
        let ctx = ui.ctx().clone();
        let id = self.id;
        let button = self.trigger == ComboTrigger::Button;
        let field_id = id.with(if button { "search" } else { "field" });
        let enabled = !self.disabled && ui.is_enabled();
        let multiple = matches!(self.choice, Choice::Multiple(_));
        let mut open = Open::Uncontrolled { default: false };
        let was_open = open.get(&ctx, id);
        let had_focus_key = id.with("tokito_ui.had_focus");
        let query_key = id.with("tokito_ui.query");
        let mut internal = ctx
            .data(|d| d.get_temp::<String>(query_key))
            .unwrap_or_default();
        let mut query = self.query.take();
        let q: &mut String = match query.as_deref_mut() {
            Some(q) => q,
            None => &mut internal,
        };
        let mut out = Outcome::<V>::default();

        // Keys the field would otherwise read.
        let owns = enabled && ctx.memory(|m| m.has_focus(field_id));
        let had = enabled && (owns || ctx.memory(|m| m.had_focus_last_frame(field_id)));
        let (mut nav, mut activate) = (None, false);
        if owns && was_open {
            nav = listbox::take_nav(
                &ctx,
                NavKeys {
                    home_end: false,
                    page: true,
                    vim: false,
                },
            );
            if !crate::keyboard::composing(&ctx) {
                activate = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter));
            }
        }
        if owns && !was_open {
            let start = ctx.input_mut(|i| {
                if i.consume_key(Modifiers::ALT, Key::ArrowDown)
                    || i.consume_key(Modifiers::NONE, Key::ArrowDown)
                {
                    Some(StartAt::Selected)
                } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    Some(StartAt::Last)
                } else {
                    None
                }
            });
            if let Some(start) = start {
                ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                open.set(&ctx, id, true);
                listbox::open_at(&ctx, id.with("list"), start);
            }
        }
        if had && !button {
            let escape = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            if escape {
                ctx.memory_mut(|m| m.request_focus(field_id));
                if was_open {
                    open.set(&ctx, id, false);
                    out.closed = Some(DismissReason::Escape);
                } else if !q.is_empty() {
                    q.clear();
                }
            }
        }
        if multiple && owns && q.is_empty() && ctx.input(|i| i.key_pressed(Key::Backspace)) {
            if let Choice::Multiple(values) = &mut self.choice {
                out.removed = values.pop();
                out.changed = out.removed.is_some();
            }
        }

        // The field, or the trigger button.
        let before = q.clone();
        let rect;
        let response;
        if button {
            let (r, _) = ui.allocate_exact_size(
                crate::focus::target(t, vec2(ui.available_width(), self.size.height(t))),
                Sense::hover(),
            );
            rect = r;
            response = ui.interact(
                r,
                id.with("trigger"),
                if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
        } else {
            let field = self.field(ui, t, field_id, q, enabled);
            rect = field.rect;
            response = field.edit;
            if let Some(i) = field.removed {
                if let Choice::Multiple(values) = &mut self.choice {
                    out.removed = Some(values.remove(i));
                    out.changed = true;
                }
            }
            if field.chevron {
                let next = !was_open;
                open.set(&ctx, id, next);
                if next {
                    listbox::open_at(&ctx, id.with("list"), StartAt::Selected);
                    ctx.memory_mut(|m| m.request_focus(field_id));
                }
            }
        }
        if !button && *q != before {
            if !open.get(&ctx, id) {
                open.set(&ctx, id, true);
            }
            listbox::open_at(&ctx, id.with("list"), StartAt::First);
        }
        if !was_open && !open.get(&ctx, id) {
            listbox::reset(&ctx, id.with("list"));
        }

        // The list.
        let frame = surface_frame(t, Surface::Menu);
        let inset = frame_inset(&frame);
        let outer = listbox::width(&ctx, t, id, rect.width(), inset.x);
        let placement = Placement::below(t)
            .align(Align::Start)
            .match_anchor_width(MatchWidth::AtLeast);
        let list_id = id.with("list");
        let floating = if button {
            Floating::from_trigger(id, &response, placement, frame)
                .initial_focus(InitialFocus::Widget(field_id))
                .dismiss(Dismiss::default().focus_outside(true))
        } else {
            Floating::at(id, &ctx, rect, ui.layer_id(), placement, frame)
                .trigger(Some(field_id))
                .dismiss(Dismiss::default().escape(false))
        };
        let multi = multiple;
        let this = &self;
        let shown = floating
            .role(Role::ListBox)
            .width(Some(outer))
            .close_reason(DismissReason::ItemSelected)
            .show(&ctx, t, &mut open, |ui, _| {
                let list = listbox::begin(&ctx, list_id, nav, activate);
                let before_search = q.clone();
                if button {
                    let search = input_row(ui, t, field_id, q, this.placeholder);
                    a11y::node(&search, |n| {
                        n.set_role(Role::ComboBox);
                        n.set_label(a11y::name(this.placeholder));
                    });
                    if *q != before_search {
                        listbox::reset(&ctx, list_id);
                    }
                }
                let (rows, create) = this.rows(q);
                let mut flat: Vec<Pick> = Vec::new();
                list.surface(ui, t, t.sizes.menu_scroll_height, |ui| {
                    this.draw_rows(ui, t, list, &rows, create.as_deref(), &mut flat);
                });
                a11y::announce(
                    &ctx,
                    id.with("empty"),
                    egui::accesskit::Live::Polite,
                    if flat.is_empty() && !this.loading {
                        this.empty_text
                    } else {
                        ""
                    },
                );
                let outcome = list.end(&ctx, t, field_id, false, false);
                let picked = outcome.picked.and_then(|p| flat.get(p).copied());
                if picked.is_some() && !multi {
                    ui.close();
                }
                picked
            });
        wire_trigger(
            &response,
            id,
            egui::accesskit::HasPopup::Listbox,
            shown.open,
        );
        let picked = shown.inner.flatten();
        out.open = shown.open;
        if shown.closed.is_some() {
            out.closed = shown.closed;
        }
        if shown.open
            && shown.response.is_some()
            && ctx.input(|i| i.pointer.any_pressed() || i.pointer.any_released())
        {
            // A press or click on a row must not take the caret out of the field.
            let inside = ctx
                .input(|i| i.pointer.interact_pos())
                .zip(shown.response.as_ref())
                .is_some_and(|(p, r)| r.rect.contains(p));
            if inside {
                ctx.memory_mut(|m| m.request_focus(field_id));
            }
        }
        // Leaving the field with Tab or a click elsewhere closes the list.
        let focus_now = response.has_focus() || ctx.memory(|m| m.has_focus(field_id));
        let focus_before = ctx
            .data(|d| d.get_temp::<bool>(had_focus_key))
            .unwrap_or(false);
        ctx.data_mut(|d| d.insert_temp(had_focus_key, focus_now));
        if !button && was_open && shown.open && focus_before && !focus_now {
            open.set(&ctx, id, false);
            out.open = false;
            out.closed = Some(DismissReason::FocusOutside);
        }

        let mut create_text = None;
        if let Some(pick) = picked {
            match pick {
                Pick::Item(i) => self.apply_item(i, &mut out),
                Pick::Create => create_text = Some(q.trim().to_owned()),
            }
            if let Some(text) = &create_text {
                if let Some(slot) = self.create.as_deref_mut() {
                    *slot = Some(text.clone());
                }
                out.created = Some(text.clone());
                out.changed = true;
            }
            q.clear();
            if !multiple {
                out.open = false;
            }
        }
        if button && !out.open && !q.is_empty() {
            q.clear();
        }

        // The trigger button paints from the chosen labels.
        let name = self.summary();
        if button {
            let text = name.clone().unwrap_or_else(|| self.placeholder.to_owned());
            a11y::describe(&response, Role::ComboBox, self.label.unwrap_or(&text));
            a11y::node(&response, |n| n.set_value(a11y::name(&text)));
            if self.invalid {
                a11y::invalid(&response);
            }
            paint_trigger(
                ui,
                t,
                rect,
                &response,
                &Look {
                    text: &text,
                    placeholder: name.is_none(),
                    icon: None,
                    open: out.open,
                    invalid: self.invalid,
                    disabled: !enabled,
                },
            );
        } else {
            a11y::node(&response, |n| {
                n.set_role(Role::ComboBox);
                n.set_label(a11y::name(self.label.unwrap_or(self.placeholder)));
                if multiple {
                    n.set_description(a11y::name(&name.clone().unwrap_or_default()));
                } else if q.is_empty() {
                    n.set_value(a11y::name(&name.clone().unwrap_or_default()));
                }
            });
            if self.invalid {
                a11y::invalid(&response);
            }
        }
        if query.is_none() {
            ctx.data_mut(|d| d.insert_temp(query_key, internal));
        }
        a11y::node_by_id(&ctx, id, |n| {
            if multiple {
                n.set_multiselectable();
            }
            if self.loading {
                n.set_busy();
            }
        });
        ComboboxResponse {
            response,
            changed: out.changed,
            created: out.created,
            removed: out.removed,
            open: out.open,
        }
    }

    /// The chosen labels, joined; `None` while nothing is chosen.
    fn summary(&self) -> Option<String> {
        let labels: Vec<&str> = match &self.choice {
            Choice::Single(v) => v.iter().filter_map(|v| self.label_of(v)).collect(),
            Choice::Multiple(v) => v.iter().filter_map(|v| self.label_of(v)).collect(),
        };
        (!labels.is_empty()).then(|| labels.join(", "))
    }

    fn apply_item(&mut self, i: usize, out: &mut Outcome<V>) {
        let value = self.items[i].value.clone();
        match &mut self.choice {
            Choice::Single(slot) => {
                out.changed = slot.as_ref() != Some(&value);
                **slot = Some(value);
            }
            Choice::Multiple(values) => {
                if let Some(at) = values.iter().position(|v| *v == value) {
                    out.removed = Some(values.remove(at));
                } else {
                    values.push(value);
                }
                out.changed = true;
            }
        }
    }

    /// The items the query keeps, best first, and the text a Create row
    /// would use.
    fn rows(&self, q: &str) -> (Vec<usize>, Option<String>) {
        let mut scored: Vec<(usize, f32)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| {
                let words: Vec<&str> = item.keywords.iter().map(String::as_str).collect();
                match_score(self.filter, q, &item.label, &words).map(|s| (i, s))
            })
            .collect();
        if self.filter == ComboFilter::Fuzzy && !q.trim().is_empty() {
            scored.sort_by(|a, b| b.1.total_cmp(&a.1));
        }
        let q = q.trim();
        let create = (self.create.is_some()
            && !q.is_empty()
            && !self.items.iter().any(|i| i.label.eq_ignore_ascii_case(q)))
        .then(|| q.to_owned());
        (scored.into_iter().map(|(i, _)| i).collect(), create)
    }

    fn draw_rows(
        &self,
        ui: &mut Ui,
        t: &Tokens,
        list: listbox::List,
        rows: &[usize],
        create: Option<&str>,
        flat: &mut Vec<Pick>,
    ) {
        let mut groups: Vec<Option<&str>> = Vec::new();
        for &i in rows {
            let g = self.items[i].group.as_deref();
            if !groups.contains(&g) {
                groups.push(g);
            }
        }
        for (n, group) in groups.iter().enumerate() {
            let mut draw = |ui: &mut Ui| {
                for &i in rows
                    .iter()
                    .filter(|&&i| self.items[i].group.as_deref() == *group)
                {
                    let item = &self.items[i];
                    list.option(
                        ui,
                        t,
                        OptionSpec {
                            label: &item.label,
                            icon: item.icon.as_deref(),
                            description: None,
                            selected: self.selected(i),
                            enabled: !item.disabled,
                            check: true,
                            hint: None,
                        },
                    );
                    flat.push(Pick::Item(i));
                }
            };
            match group {
                Some(heading) => {
                    a11y::group(ui, list.id.with(("group", n)), Role::Group, heading, |ui| {
                        menu_label(ui, t, heading);
                        draw(ui);
                    });
                }
                None => draw(ui),
            }
        }
        if let Some(text) = create {
            let label = format!("Create \u{201c}{text}\u{201d}");
            list.option(
                ui,
                t,
                OptionSpec {
                    label: &label,
                    icon: Some(icons::ph::PLUS),
                    description: None,
                    selected: false,
                    enabled: true,
                    check: false,
                    hint: None,
                },
            );
            flat.push(Pick::Create);
        }
        if self.loading {
            loading_row(ui, t, &self.labels.loading);
        } else if flat.is_empty() {
            empty_state(ui, t, self.empty_text);
        }
    }

    /// The text field with its chips and chevron.
    fn field(&self, ui: &mut Ui, t: &Tokens, id: Id, q: &mut String, enabled: bool) -> Field {
        let ctx = ui.ctx().clone();
        let rtl = crate::theme::is_rtl(&ctx);
        let height = self.size.height(t);
        let chevron_w = t.sizes.control_xs;
        // The frame's stroke is part of the control's height.
        let pad_y = ((height - t.sizes.control_xs) / 2.0 - t.sizes.stroke).max(0.0);
        let margin = |near: f32, far: f32| {
            let (l, r) = if rtl { (far, near) } else { (near, far) };
            Margin {
                left: l as i8,
                right: r as i8,
                top: pad_y as i8,
                bottom: pad_y as i8,
            }
        };
        let mut frame = egui::Frame::new()
            .fill(t.colors.popover)
            .corner_radius(t.radius.rounding_sm())
            .inner_margin(margin(
                t.spacing.s3 - t.sizes.stroke,
                chevron_w + t.spacing.s2,
            ));
        frame.stroke = Stroke::new(t.sizes.stroke, t.colors.border);
        let mut prepared = frame.begin(ui);
        let mut removed = None;
        let mut edit = None;
        {
            let inner = &mut prepared.content_ui;
            inner.set_min_height(t.sizes.control_xs);
            inner.add_enabled_ui(enabled, |ui| {
                let layout =
                    crate::theme::horizontal(&ctx, egui::Align::Center).with_main_wrap(true);
                // Sized to one row, as `horizontal_wrapped` does; a bare
                // `with_layout` would take the whole remaining height.
                let row = vec2(ui.available_width(), t.sizes.control_xs);
                ui.allocate_ui_with_layout(row, layout, |ui| {
                    ui.spacing_mut().item_spacing = vec2(t.spacing.s1, t.spacing.s1);
                    if let Choice::Multiple(values) = &self.choice {
                        for (i, v) in values.iter().enumerate() {
                            if let Some(label) = self.label_of(v) {
                                if chip(ui, t, id.with(("chip", i)), label) {
                                    removed = Some(i);
                                }
                            }
                        }
                    }
                    let hint = if matches!(&self.choice, Choice::Multiple(v) if !v.is_empty()) {
                        String::new()
                    } else {
                        self.summary()
                            .unwrap_or_else(|| self.placeholder.to_owned())
                    };
                    let hint_color =
                        if self.summary().is_some() && hint == self.summary().unwrap_or_default() {
                            t.colors.foreground
                        } else {
                            t.colors.muted_foreground
                        };
                    // egui paints a hint in the style's weak colour whatever
                    // the hint's own colour says, so set that.
                    ui.visuals_mut().weak_text_color = Some(hint_color);
                    // Beside the chips the editor takes what the row has left
                    // while it is empty or unfocused. It asks for room of its
                    // own, on a new row, only once there is text to edit.
                    let beside_chips = matches!(&self.choice, Choice::Multiple(v) if !v.is_empty())
                        && (q.is_empty() || !ctx.memory(|m| m.has_focus(id)));
                    let min_w = if beside_chips {
                        0.0
                    } else {
                        t.sizes.menu_min_width / 2.0
                    };
                    // A wrapping row reports its whole width; the row has what is left of it.
                    let width = ui.available_size_before_wrap().x.max(min_w);
                    let text_edit =
                        crate::keyboard::guard_enter(&ctx, egui::TextEdit::singleline(q))
                            .id(id)
                            .font(egui::FontId::proportional(t.typography.label))
                            .hint_text(egui::RichText::new(hint).color(hint_color))
                            .frame(egui::Frame::NONE)
                            .desired_width(width)
                            .min_size(vec2(width, t.sizes.control_xs))
                            .align(if rtl {
                                egui::Align2::RIGHT_CENTER
                            } else {
                                egui::Align2::LEFT_CENTER
                            });
                    edit = Some(ui.add(text_edit));
                });
            });
        }
        let edit = edit.expect("the text field is drawn");
        let focused = edit.has_focus();
        prepared.frame.stroke = Stroke::new(
            t.sizes.stroke,
            if self.invalid {
                t.colors.destructive
            } else if focused {
                t.colors.ring
            } else {
                t.colors.border
            },
        );
        if !enabled {
            prepared.frame.fill = prepared.frame.fill.gamma_multiply(t.opacity.disabled);
        }
        let response = prepared.end(ui);
        let rect = response.rect;
        crate::focus::ring_at(ui, &edit, rect);
        // The chevron at the end of the field.
        let side = if rtl { rect.left() } else { rect.right() };
        let dir = if rtl { 1.0 } else { -1.0 };
        let chev = Rect::from_center_size(
            pos2(
                side + dir * (t.spacing.s2 + chevron_w / 2.0),
                rect.center().y,
            ),
            vec2(chevron_w, chevron_w),
        );
        let chev_resp = ui.interact(
            chev,
            id.with("chevron"),
            if enabled {
                Sense::CLICK
            } else {
                Sense::hover()
            },
        );
        a11y::describe(&chev_resp, Role::Button, &self.labels.toggle_options);
        ui.painter().text(
            chev.center(),
            egui::Align2::CENTER_CENTER,
            icons::ph::CARET_DOWN,
            icons::font(t.sizes.icon_base),
            if enabled {
                t.colors.muted_foreground
            } else {
                t.colors.disabled_foreground
            },
        );
        if chev_resp.hovered() && enabled {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        Field {
            rect,
            edit,
            removed,
            chevron: chev_resp.clicked(),
        }
    }
}

struct Outcome<V> {
    changed: bool,
    created: Option<String>,
    removed: Option<V>,
    open: bool,
    closed: Option<DismissReason>,
}

impl<V> Default for Outcome<V> {
    fn default() -> Self {
        Self {
            changed: false,
            created: None,
            removed: None,
            open: false,
            closed: None,
        }
    }
}

struct Field {
    rect: Rect,
    edit: Response,
    removed: Option<usize>,
    chevron: bool,
}

/// A removable chip. Returns `true` when its remove button was used.
fn chip(ui: &mut Ui, t: &Tokens, id: Id, label: &str) -> bool {
    let g = crate::theme::weighted_galley(
        ui,
        label,
        t.typography.small,
        t.typography.weight_medium,
        Color32::PLACEHOLDER,
    );
    let x_side = t.sizes.control_xs;
    let size = vec2(t.spacing.s2 + g.size().x + x_side, t.sizes.control_xs);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let flow = Flow::new(rect, crate::theme::is_rtl(ui.ctx()));
    ui.painter()
        .rect_filled(rect, t.radius.rounding_sm(), t.colors.muted);
    let top = rect.center().y - g.size().y / 2.0;
    listbox::paint_galley(ui, &flow, t.spacing.s2, top, g, t.colors.foreground);
    let x_rect = Rect::from_center_size(
        pos2(flow.at_end(x_side / 2.0), rect.center().y),
        vec2(x_side, x_side),
    );
    let x = ui.interact(x_rect, id, Sense::click());
    a11y::describe(&x, Role::Button, &format!("Remove {label}"));
    crate::focus::ring(ui, &x);
    ui.painter().text(
        x_rect.center(),
        egui::Align2::CENTER_CENTER,
        icons::ph::X,
        icons::font(t.sizes.icon_sm),
        if x.hovered() {
            t.colors.foreground
        } else {
            t.colors.muted_foreground
        },
    );
    if x.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    x.clicked()
}
