//! Select: a trigger that shows one value and opens a list of options.
//!
//! [`Select`] is the typed builder. [`select`] and [`select_option`] are the
//! label-driven form the desktop app uses; both run on the same list,
//! highlight and keyboard code. The list follows the WAI-ARIA select-only
//! combobox pattern: focus stays on the trigger and the highlight is virtual.
use super::engine::floating::Floating;
use super::engine::trigger::wire_trigger;
use super::engine::{
    frame_inset, surface_frame, Align, DismissReason, MatchWidth, Open, Placement, Surface,
};
use super::listbox::{self, Flow, NavKeys, OptionSpec, StartAt};
use super::*;
use crate::theme::{elided_weighted_galley, weighted_galley};
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Color32, Context, Id, Key, Modifiers, Rect, Response, Role, Sense, Stroke, Ui,
};
use std::hash::Hash;

/// The size of a [`Select`] or [`Combobox`] trigger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PickerSize {
    /// `control_sm` tall (shadcn `h-8`).
    Sm,
    /// `control_md` tall (shadcn `h-9`).
    #[default]
    Default,
}

impl PickerSize {
    pub(super) fn height(self, t: &Tokens) -> f32 {
        match self {
            PickerSize::Sm => t.sizes.control_sm,
            PickerSize::Default => t.sizes.control_md,
        }
    }
}

/// Where a [`Select`] list sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SelectPosition {
    /// The selected option lines up over the trigger (Radix `item-aligned`).
    /// A list that scrolls, or does not fit, opens below instead.
    #[default]
    ItemAligned,
    /// The list opens below the trigger and is at least as wide as it.
    Popper,
}

/// What one option of a [`Select`] shows.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct SelectOption<'a> {
    /// The option's text, which is also its accessible name and what
    /// typeahead matches.
    pub label: &'a str,
    /// A Phosphor glyph before the label.
    pub icon: Option<&'a str>,
    /// A muted second line.
    pub description: Option<&'a str>,
    /// Dim the option and make it impossible to choose.
    pub disabled: bool,
}

impl<'a> SelectOption<'a> {
    /// An option with only a label.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            description: None,
            disabled: false,
        }
    }
    /// Set a Phosphor glyph to draw before the label.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }
    /// Set a muted second line under the label. It is also the option's
    /// accessible description.
    pub fn description(mut self, text: &'a str) -> Self {
        self.description = Some(text);
        self
    }
    /// Set whether the option is disabled.
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
}

/// What a [`Select`] did this pass.
#[derive(Debug)]
#[non_exhaustive]
#[must_use]
pub struct SelectResponse {
    /// The trigger.
    pub response: Response,
    /// The user picked a different option this pass.
    pub changed: bool,
    /// Whether the list is open after this pass.
    pub open: bool,
    /// Why the list closed this pass.
    pub closed: Option<DismissReason>,
}

/// A dropdown that picks one value.
///
/// The trigger shows the label of the chosen option, or the placeholder while
/// `value` is `None`. Opening it lists the options the `show` closure adds;
/// the list opens on the chosen option. Closed, the closure still runs to
/// learn that label, so keep it cheap and side-effect free.
///
/// Keys on the trigger: Down, Up, Alt+Down, Home and End open the list
/// (Up on the first option, Home on the first, End on the last); a printable
/// character opens it and jumps to the first option starting with it. Open:
/// Down, Up, Home, End, PageUp and PageDown move the highlight, typing jumps
/// to a match, Enter or Space picks it, Alt+Up picks it, Tab picks it and
/// moves on, Escape closes with the value unchanged. Focus stays on the
/// trigger the whole time; the highlight is virtual.
///
/// # Accessibility
///
/// The trigger has role `ComboBox`, named by [`Select::label`] or else by
/// the text it shows, with that text as its value, and the placeholder while
/// nothing is chosen. It reports a listbox popup, whether it is expanded and
/// the list it controls, and invalid or disabled when set. The list has role
/// `ListBox`; each option is a `ListBoxOption` that reports selected, with
/// its description when it has one. The list reports the highlighted option as
/// the trigger's active descendant. A [`SelectUi::group`] is a `Group` named by
/// its label.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::Select;
/// let t = tokito_ui::Tokens::dark();
/// let mut fruit: Option<&str> = None;
/// let response = Select::new("fruit", &mut fruit)
///     .placeholder("Pick a fruit")
///     .show(ui, &t, |s| {
///         s.group("Fruits", |s| {
///             s.option("apple", "Apple");
///             s.option("banana", "Banana");
///         });
///     });
/// assert!(!response.changed);
/// # });
/// ```
#[must_use]
pub struct Select<'a, V: PartialEq + Clone> {
    id: Id,
    value: &'a mut Option<V>,
    placeholder: &'a str,
    size: PickerSize,
    width: Option<f32>,
    position: SelectPosition,
    invalid: bool,
    disabled: bool,
    label: Option<&'a str>,
    open: Option<&'a mut bool>,
}

impl<'a, V: PartialEq + Clone> Select<'a, V> {
    /// `id` must be stable and unique. `None` in `value` shows the placeholder.
    pub fn new(id: impl Hash + std::fmt::Debug, value: &'a mut Option<V>) -> Self {
        Self {
            id: Id::unique(id),
            value,
            placeholder: "Select",
            size: PickerSize::Default,
            width: None,
            position: SelectPosition::default(),
            invalid: false,
            disabled: false,
            label: None,
            open: None,
        }
    }
    /// Set the text shown while no option is chosen. `"Select"` by default.
    pub fn placeholder(mut self, text: &'a str) -> Self {
        self.placeholder = text;
        self
    }
    /// Set the trigger height. [`PickerSize::Default`] unless set.
    pub fn size(mut self, size: PickerSize) -> Self {
        self.size = size;
        self
    }
    /// The trigger width. By default it fills the row, at least `menu_min_width`.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    /// Set where the list opens. [`SelectPosition::ItemAligned`] unless set.
    pub fn position(mut self, position: SelectPosition) -> Self {
        self.position = position;
        self
    }
    /// Mark the value as invalid: a destructive border, and the accessible
    /// invalid state.
    pub fn invalid(mut self, yes: bool) -> Self {
        self.invalid = yes;
        self
    }
    /// Dim the trigger and make it unable to open.
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
    /// The accessible name, for a select with no visible label.
    pub fn label(mut self, text: &'a str) -> Self {
        self.label = Some(text);
        self
    }
    /// Let the caller own whether the list is open.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Draw the trigger and, while open, the list. `add` adds the options
    /// through the [`SelectUi`] it is given. Writes the chosen value into the
    /// `value` passed to [`Select::new`] and says so in
    /// [`SelectResponse::changed`].
    pub fn show(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add: impl FnOnce(&mut SelectUi<'_, V>),
    ) -> SelectResponse {
        let Self {
            id,
            value,
            placeholder,
            size,
            width,
            position,
            invalid,
            disabled,
            label,
            open,
        } = self;
        let ctx = ui.ctx().clone();
        let cache = id.with("tokito_ui.select_label");
        let width = width.unwrap_or_else(|| ui.available_width().max(t.sizes.menu_min_width));
        let selected_now: &Option<V> = value;
        let ran = run(
            ui,
            t,
            Params {
                id,
                open: match open {
                    Some(flag) => Open::Controlled(flag),
                    None => Open::Uncontrolled { default: false },
                },
                width,
                height: size.height(t),
                disabled,
                position,
                popper_min: t.sizes.menu_min_width,
            },
            |ui, list| {
                let mut s = SelectUi {
                    ui,
                    t,
                    list,
                    selected: selected_now,
                    state: State::default(),
                };
                add(&mut s);
                s.state
            },
        );
        let state = ran.inner.unwrap_or_default();
        let mut changed = false;
        if let Some(i) = ran.picked {
            if let Some(v) = state.values.get(i) {
                changed = value.as_ref() != Some(v);
                *value = Some(v.clone());
            }
        }
        if value.is_some() {
            if let Some(l) = &state.label {
                ctx.data_mut(|d| d.insert_temp(cache, l.clone()));
            }
        } else {
            ctx.data_mut(|d| d.remove::<(String, Option<String>)>(cache));
        }
        let shown: Option<(String, Option<String>)> = if value.is_some() {
            state.label.or_else(|| ctx.data(|d| d.get_temp(cache)))
        } else {
            None
        };
        let (text, icon) = match &shown {
            Some((l, i)) => (l.as_str(), i.as_deref()),
            None => (placeholder, None),
        };
        crate::a11y::describe(&ran.response, Role::ComboBox, label.unwrap_or(text));
        crate::a11y::node(&ran.response, |n| {
            n.set_value(crate::a11y::name(text));
            if shown.is_none() {
                n.set_placeholder(crate::a11y::name(placeholder));
            }
        });
        if invalid {
            crate::a11y::invalid(&ran.response);
        }
        paint_trigger(
            ui,
            t,
            ran.rect,
            &ran.response,
            &Look {
                text,
                placeholder: shown.is_none(),
                icon,
                open: ran.open,
                invalid,
                disabled,
            },
        );
        SelectResponse {
            response: ran.response,
            changed,
            open: ran.open,
            closed: ran.closed,
        }
    }
}

/// The label and icon of the chosen option, and the values of the options
/// added so far (a row index is an index into `values`).
struct State<V> {
    values: Vec<V>,
    label: Option<(String, Option<String>)>,
    groups: usize,
}

impl<V> Default for State<V> {
    fn default() -> Self {
        Self {
            values: Vec::new(),
            label: None,
            groups: 0,
        }
    }
}

/// Adds options to an open [`Select`].
pub struct SelectUi<'a, V: PartialEq + Clone> {
    ui: Option<&'a mut Ui>,
    t: &'a Tokens,
    list: listbox::List,
    selected: &'a Option<V>,
    state: State<V>,
}

impl<V: PartialEq + Clone> SelectUi<'_, V> {
    /// An option labelled `label`. Returns its row's response while the list
    /// is open, and `None` while it is closed.
    pub fn option(&mut self, value: V, label: &str) -> Option<Response> {
        self.option_with(value, SelectOption::new(label))
    }

    /// An option with an icon, a description or a disabled state.
    pub fn option_with(&mut self, value: V, opt: SelectOption<'_>) -> Option<Response> {
        let selected = self.selected.as_ref() == Some(&value);
        if selected && self.state.label.is_none() {
            self.state.label = Some((opt.label.to_owned(), opt.icon.map(str::to_owned)));
        }
        self.state.values.push(value);
        let ui = self.ui.as_deref_mut()?;
        Some(
            self.list
                .option(
                    ui,
                    self.t,
                    OptionSpec {
                        label: opt.label,
                        icon: opt.icon,
                        description: opt.description,
                        selected,
                        enabled: !opt.disabled,
                        check: true,
                        hint: None,
                    },
                )
                .response,
        )
    }

    /// A labelled group of options.
    pub fn group(&mut self, label: &str, add: impl FnOnce(&mut SelectUi<'_, V>)) {
        let (t, list, selected) = (self.t, self.list, self.selected);
        let mut state = std::mem::take(&mut self.state);
        state.groups += 1;
        match self.ui.as_deref_mut() {
            Some(ui) => {
                let gid = list.id.with(("group", state.groups));
                self.state = crate::a11y::group(ui, gid, Role::Group, label, |ui| {
                    crate::components::menu_label(ui, t, label);
                    let mut inner = SelectUi {
                        ui: Some(ui),
                        t,
                        list,
                        selected,
                        state,
                    };
                    add(&mut inner);
                    inner.state
                })
                .inner;
            }
            None => {
                let mut inner = SelectUi {
                    ui: None,
                    t,
                    list,
                    selected,
                    state,
                };
                add(&mut inner);
                self.state = inner.state;
            }
        }
    }

    /// A hairline between options.
    pub fn separator(&mut self) {
        if let Some(ui) = self.ui.as_deref_mut() {
            crate::components::menu_separator(ui, self.t);
        }
    }
}

/// A dropdown select. The trigger box shows `current` and a caret; clicking it
/// opens a popup below, which `add_options` fills with [`select_option`] rows.
///
/// `id_source` must be stable and unique, the open state is keyed off it
/// (`set_open(ctx, Id::unique(id_source), true)` opens it from code). `width`
/// fixes the trigger width. Returns the trigger [`Response`]; the caller learns
/// of a new choice from the [`select_option`] it builds.
///
/// This is the legacy API. The [`Select`] builder is the recommended one: it
/// holds a typed value, and adds groups, descriptions, sizes and an invalid
/// state. The keyboard and accessibility behaviour is that of [`Select`],
/// except that the trigger's name is the `current` text.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::select(ui, &t, "format", "PDF", 160.0, |ui| {
///     for label in ["PDF", "SVG"] {
///         tokito_ui::components::select_option(ui, &t, label, label == "PDF");
///     }
/// });
/// # });
/// ```
pub fn select(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    current: &str,
    width: f32,
    add_options: impl FnOnce(&mut Ui),
) -> Response {
    let ran = run(
        ui,
        t,
        Params {
            id: Id::unique(id_source),
            open: Open::Uncontrolled { default: false },
            width,
            height: t.sizes.control_md,
            disabled: false,
            position: SelectPosition::Popper,
            popper_min: width.max(t.sizes.menu_min_width),
        },
        |ui, _| {
            if let Some(ui) = ui {
                add_options(ui);
            }
        },
    );
    crate::a11y::describe(&ran.response, Role::ComboBox, current);
    paint_trigger(
        ui,
        t,
        ran.rect,
        &ran.response,
        &Look {
            text: current,
            placeholder: false,
            icon: None,
            open: ran.open,
            invalid: false,
            disabled: false,
        },
    );
    ran.response
}

/// One option row inside a [`select`] popup. Shows a tick when `selected`,
/// and returns `true` on the frame it is chosen, by a click or by the
/// keyboard (which also closes the list). Use it only inside the `add_options`
/// of a [`select`]; [`Select`] adds options through [`SelectUi::option`]. Its
/// role is `ListBoxOption`, which reports selected.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::{select, select_option};
/// let t = tokito_ui::Tokens::dark();
/// let mut size = "M";
/// select(ui, &t, "size", size, 120.0, |ui| {
///     for label in ["S", "M", "L"] {
///         if select_option(ui, &t, label, label == size) {
///             size = label;
///         }
///     }
/// });
/// # });
/// ```
pub fn select_option(ui: &mut Ui, t: &Tokens, label: &str, selected: bool) -> bool {
    match listbox::current(ui.ctx()) {
        Some(list) => {
            list.option(
                ui,
                t,
                OptionSpec {
                    label,
                    icon: None,
                    description: None,
                    selected,
                    enabled: true,
                    check: true,
                    hint: None,
                },
            )
            .picked
        }
        None => {
            let row = menu_row(
                ui,
                t,
                MenuRow {
                    label,
                    checked: selected,
                    ..Default::default()
                },
            );
            crate::a11y::node(&row, |n| {
                n.set_role(Role::ListBoxOption);
                n.clear_toggled();
                n.set_selected(selected);
            });
            row.clicked()
        }
    }
}

struct Params<'a> {
    id: Id,
    open: Open<'a>,
    width: f32,
    height: f32,
    disabled: bool,
    position: SelectPosition,
    /// The least outer width of the list.
    popper_min: f32,
}

struct Run<R> {
    response: Response,
    rect: Rect,
    open: bool,
    closed: Option<DismissReason>,
    picked: Option<usize>,
    inner: Option<R>,
}

/// What the keyboard asks of a closed select that has focus.
fn closed_key(ctx: &Context) -> Option<StartAt> {
    ctx.input_mut(|i| {
        if i.consume_key(Modifiers::ALT, Key::ArrowDown)
            || i.consume_key(Modifiers::NONE, Key::ArrowDown)
        {
            Some(StartAt::Selected)
        } else if i.consume_key(Modifiers::NONE, Key::ArrowUp)
            || i.consume_key(Modifiers::NONE, Key::Home)
        {
            Some(StartAt::First)
        } else if i.consume_key(Modifiers::NONE, Key::End) {
            Some(StartAt::Last)
        } else {
            None
        }
    })
    .or_else(|| listbox::typed_text(ctx).then_some(StartAt::Selected))
}

/// The trigger, its keys and its list. `body` draws the rows when the list is
/// open (`Some(ui)`) and only reports them while it is closed (`None`).
fn run<R>(
    ui: &mut Ui,
    t: &Tokens,
    p: Params<'_>,
    body: impl FnOnce(Option<&mut Ui>, listbox::List) -> R,
) -> Run<R> {
    let ctx = ui.ctx().clone();
    let id = p.id;
    let trigger_id = id.with("trigger");
    let mut open = p.open;
    let was_open = open.get(&ctx, id);
    let enabled = !p.disabled && ui.is_enabled();
    if !was_open {
        listbox::reset(&ctx, id);
    }
    let focused = enabled && ctx.memory(|m| m.has_focus(trigger_id));
    if focused && !was_open {
        if let Some(start) = closed_key(&ctx) {
            open.set(&ctx, id, true);
            listbox::open_at(&ctx, id, start);
        }
    }
    let (mut nav, mut activate) = (None, false);
    if focused && was_open {
        // Alt+Up first: a bare Up also matches while Alt is held.
        activate = ctx.input_mut(|i| {
            let enter = i.consume_key(Modifiers::NONE, Key::Enter);
            let space = i.consume_key(Modifiers::NONE, Key::Space);
            let alt_up = i.consume_key(Modifiers::ALT, Key::ArrowUp);
            enter || space || alt_up || i.key_pressed(Key::Tab)
        });
        nav = listbox::take_nav(
            &ctx,
            NavKeys {
                home_end: true,
                page: true,
                vim: false,
            },
        );
    }

    let (rect, _) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(p.width, p.height)),
        Sense::hover(),
    );
    let response = ui.interact(
        rect,
        trigger_id,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if !enabled {
        crate::a11y::disabled(&response);
    }

    let frame = surface_frame(t, Surface::Menu);
    let inset = frame_inset(&frame);
    let outer = listbox::width(&ctx, t, id, p.popper_min, inset.x);
    let measure_key = id.with("tokito_ui.select_measure");
    let mut placement = Placement::below(t)
        .align(Align::Start)
        .match_anchor_width(MatchWidth::AtLeast);
    if p.position == SelectPosition::ItemAligned {
        if let Some((offset, height, scrolls)) =
            ctx.data(|d| d.get_temp::<(f32, f32, bool)>(measure_key))
        {
            let top = rect.center().y - offset;
            let screen = ctx.content_rect().shrink(placement.collision_padding);
            if !scrolls && top >= screen.top() && top + height <= screen.bottom() {
                placement = placement.side_offset(top - rect.bottom());
            }
        }
    }

    let mut body = Some(body);
    let out = Floating::from_trigger(id, &response, placement, frame)
        .role(Role::ListBox)
        .width(Some(outer))
        .close_reason(DismissReason::ItemSelected)
        .show(&ctx, t, &mut open, |ui, placed| {
            let body = body.take().expect("the list draws once per pass");
            let list = listbox::begin(&ctx, id, nav, activate);
            let inner = list.surface(ui, t, t.sizes.menu_scroll_height, |ui| body(Some(ui), list));
            let outcome = list.end(&ctx, t, trigger_id, false, true);
            if outcome.picked.is_some() {
                ui.close();
            }
            let height = placed.rect.height();
            let scrolls = height + 0.5 >= t.sizes.menu_scroll_height + inset.y;
            match outcome.selected_centre {
                Some(c) => ctx.data_mut(|d| {
                    d.insert_temp(measure_key, (c - placed.rect.top(), height, scrolls));
                }),
                None => ctx.data_mut(|d| d.remove::<(f32, f32, bool)>(measure_key)),
            }
            (inner, outcome.picked)
        });
    wire_trigger(&response, id, egui::accesskit::HasPopup::Listbox, out.open);
    let (inner, picked) = match out.inner {
        Some((inner, picked)) => (Some(inner), picked),
        None => (
            body.take().map(|body| body(None, listbox::List { id })),
            None,
        ),
    };
    Run {
        response,
        rect,
        open: out.open,
        closed: out.closed,
        picked,
        inner,
    }
}

/// What the trigger paints.
pub(super) struct Look<'a> {
    pub text: &'a str,
    pub placeholder: bool,
    pub icon: Option<&'a str>,
    pub open: bool,
    pub invalid: bool,
    pub disabled: bool,
}

/// The trigger width that shows each of `labels` in full: the widest label
/// plus the trigger's padding, gap and caret.
pub(crate) fn trigger_width_for<'a>(
    ui: &Ui,
    t: &Tokens,
    labels: impl IntoIterator<Item = &'a str>,
) -> f32 {
    let widest = labels
        .into_iter()
        .map(|text| {
            weighted_galley(
                ui,
                text,
                t.typography.label,
                t.typography.weight_regular,
                Color32::PLACEHOLDER,
            )
            .size()
            .x
        })
        .fold(0.0, f32::max);
    t.spacing.s3 + widest + t.spacing.s2 + t.sizes.icon_base + t.spacing.s3
}

/// The select trigger: a bordered box with the value and a caret.
pub(super) fn paint_trigger(ui: &Ui, t: &Tokens, rect: Rect, response: &Response, look: &Look<'_>) {
    let fade = if look.disabled {
        t.opacity.disabled
    } else {
        1.0
    };
    let hv = crate::motion::hover(ui, response.id, response.hovered() || look.open);
    let border = if look.invalid {
        t.colors.destructive
    } else if look.open {
        t.colors.primary
    } else {
        lerp_color(t.colors.border, t.colors.border_strong, hv)
    };
    ui.painter().rect_filled(
        rect,
        t.radius.rounding_sm(),
        t.colors.popover.gamma_multiply(fade),
    );
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, border.gamma_multiply(fade)),
        egui::StrokeKind::Outside,
    );
    crate::focus::ring(ui, response);
    let flow = Flow::new(rect, crate::theme::is_rtl(ui.ctx()));
    let ink = if look.placeholder {
        t.colors.muted_foreground
    } else {
        t.colors.foreground
    }
    .gamma_multiply(fade);
    let mut x = t.spacing.s3;
    if let Some(glyph) = look.icon {
        ui.painter().text(
            pos2(flow.at(x + t.sizes.icon_md / 2.0), rect.center().y),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(t.sizes.icon_md),
            t.colors.subtle_foreground.gamma_multiply(fade),
        );
        x += t.sizes.icon_md + t.spacing.s2;
    }
    let caret = t.sizes.icon_base;
    let room = rect.width() - x - t.spacing.s3 - caret - t.spacing.s2;
    let galley = weighted_galley(
        ui,
        look.text,
        t.typography.label,
        t.typography.weight_regular,
        Color32::PLACEHOLDER,
    );
    let galley = if galley.size().x > room {
        elided_weighted_galley(
            ui,
            look.text,
            t.typography.label,
            t.typography.weight_regular,
            Color32::PLACEHOLDER,
            room,
        )
    } else {
        galley
    };
    let top = rect.center().y - galley.size().y / 2.0;
    super::listbox::paint_galley(ui, &flow, x, top, galley, ink);
    ui.painter().text(
        pos2(flow.at_end(t.spacing.s3 + caret / 2.0), rect.center().y),
        egui::Align2::CENTER_CENTER,
        icons::ph::CARET_DOWN,
        icons::font(caret),
        if look.disabled {
            t.colors.disabled_foreground
        } else {
            t.colors.muted_foreground
        },
    );
    if response.hovered() && !look.disabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}
