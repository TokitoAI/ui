//! A button that shows a date and opens a [`Calendar`] to change it.
//!
//! [`DatePicker`] picks one date and closes when the date is chosen.
//! [`DateRangePicker`] shows two months and closes when the range is complete.
//! Both follow the APG date-picker dialog: Enter, Space or Down on the button
//! opens the dialog with focus on the selected day (or today), Tab stays inside
//! it, and Escape closes it and returns focus to the button.
//!
//! ```
//! # egui::__run_test_ui(|ui| {
//! use tokito_ui::components::overlays::{CivilDate, DatePicker};
//! let t = tokito_ui::Tokens::dark();
//! let today = CivilDate::new(2026, 12, 16).unwrap();
//! let mut due = None;
//! let out = DatePicker::new("due", &mut due, today).clearable(true).show(ui, &t);
//! if out.changed {
//!     // `due` holds the new date.
//! }
//! # });
//! ```
use super::calendar::{forget, Calendar, CalendarOptions, CalendarSelection};
use super::date::{CalendarLabels, CalendarLocale, CivilDate, DateRange};
use super::engine::floating::Floating;
use super::engine::trigger::wire_trigger;
use super::engine::{surface_frame, Align, DismissReason, Open, Placement, Surface};
use crate::components::{ButtonKind, ButtonSize};
use crate::tokens::Tokens;
use egui::{pos2, vec2, Color32, Id, Key, Modifiers, Response, Role, Sense, Ui};
use std::hash::Hash;

/// What a picker did this pass.
#[must_use]
#[non_exhaustive]
pub struct DatePickerResponse {
    /// The trigger button. Marked changed when the value changed.
    pub response: Response,
    /// The value changed this pass.
    pub changed: bool,
    /// The dialog is open.
    pub open: bool,
    /// Why the dialog closed this pass, if it did.
    pub closed: Option<DismissReason>,
}

/// A value a picker holds: a date or a range of dates.
trait PickerValue: Copy + PartialEq + 'static {
    /// Months the dialog shows side by side.
    const MONTHS: u8;
    fn selection(slot: &mut Option<Self>) -> CalendarSelection<'_>;
    fn text(self, locale: &CalendarLocale) -> String;
    /// Whether the value is finished, which closes the dialog.
    fn complete(self) -> bool;
    fn placeholder(labels: &CalendarLabels) -> &str;
    fn dialog_name(labels: &CalendarLabels) -> &str;
    fn trigger_name(labels: &CalendarLabels) -> &str;
}

impl PickerValue for CivilDate {
    const MONTHS: u8 = 1;
    fn selection(slot: &mut Option<Self>) -> CalendarSelection<'_> {
        CalendarSelection::Single(slot)
    }
    fn text(self, locale: &CalendarLocale) -> String {
        locale.format_long(self)
    }
    fn complete(self) -> bool {
        true
    }
    fn placeholder(labels: &CalendarLabels) -> &str {
        &labels.pick_date
    }
    fn dialog_name(labels: &CalendarLabels) -> &str {
        &labels.choose_date
    }
    fn trigger_name(labels: &CalendarLabels) -> &str {
        &labels.date
    }
}

impl PickerValue for DateRange {
    const MONTHS: u8 = 2;
    fn selection(slot: &mut Option<Self>) -> CalendarSelection<'_> {
        CalendarSelection::Range(slot)
    }
    fn text(self, locale: &CalendarLocale) -> String {
        locale.format_range(&self)
    }
    fn complete(self) -> bool {
        self.end.is_some()
    }
    fn placeholder(labels: &CalendarLabels) -> &str {
        &labels.pick_date_range
    }
    fn dialog_name(labels: &CalendarLabels) -> &str {
        &labels.choose_date_range
    }
    fn trigger_name(labels: &CalendarLabels) -> &str {
        &labels.date_range
    }
}

/// A caller's text for the trigger.
type Formatter<'a, V> = &'a dyn Fn(V, &CalendarLocale) -> String;

/// The options both pickers share.
struct Core<'a, V: PickerValue> {
    id: Id,
    today: CivilDate,
    placeholder: Option<&'a str>,
    label: Option<&'a str>,
    format: Option<Formatter<'a, V>>,
    presets: &'a [(&'a str, V)],
    calendar: CalendarOptions<'a>,
    size: ButtonSize,
    width: Option<f32>,
    invalid: bool,
    disabled: bool,
    clearable: bool,
}

impl<'a, V: PickerValue> Core<'a, V> {
    fn new(id: impl Hash + std::fmt::Debug, today: CivilDate) -> Self {
        Self {
            id: Id::unique(id),
            today,
            placeholder: None,
            label: None,
            format: None,
            presets: &[],
            calendar: CalendarOptions::default().number_of_months(V::MONTHS),
            size: ButtonSize::Md,
            width: None,
            invalid: false,
            disabled: false,
            clearable: false,
        }
    }
}

macro_rules! picker_options {
    ($picker:ident, $value:ty, $what:literal) => {
        impl<'a> $picker<'a> {
            #[doc = concat!("Text on the button while no ", $what, " is picked. \"Pick a date\" by default.")]
            pub fn placeholder(mut self, text: &'a str) -> Self {
                self.core.placeholder = Some(text);
                self
            }
            /// The accessible name of the button, ahead of the value.
            pub fn label(mut self, label: &'a str) -> Self {
                self.core.label = Some(label);
                self
            }
            /// How the value reads on the button.
            pub fn format(mut self, f: &'a dyn Fn($value, &CalendarLocale) -> String) -> Self {
                self.core.format = Some(f);
                self
            }
            /// Named choices in a dropdown above the calendar.
            pub fn presets(mut self, presets: &'a [(&'a str, $value)]) -> Self {
                self.core.presets = presets;
                self
            }
            /// Settings of the calendar inside the dialog (window, disabled
            /// days, locale, caption).
            pub fn calendar(mut self, options: CalendarOptions<'a>) -> Self {
                self.core.calendar = options;
                self
            }
            /// The button's size: `Sm` is 30 pt tall, `Md` 34 pt.
            pub fn size(mut self, size: ButtonSize) -> Self {
                self.core.size = size;
                self
            }
            /// The button's width in points.
            pub fn width(mut self, width: f32) -> Self {
                self.core.width = Some(width);
                self
            }
            /// Mark the value as failing validation.
            pub fn invalid(mut self, yes: bool) -> Self {
                self.core.invalid = yes;
                self
            }
            /// A disabled picker cannot open.
            pub fn disabled(mut self, yes: bool) -> Self {
                self.core.disabled = yes;
                self
            }
            /// Offer a Clear button in the dialog while a value is set.
            pub fn clearable(mut self, yes: bool) -> Self {
                self.core.clearable = yes;
                self
            }
            /// Draw the button and, while open, the dialog.
            pub fn show(self, ui: &mut Ui, t: &Tokens) -> DatePickerResponse {
                run(self.core, self.value, ui, t)
            }
            /// The id of the dialog of the picker keyed `id`, for
            /// `set_open` and `is_open`.
            #[must_use]
            pub fn popup_id(id: impl Hash + std::fmt::Debug) -> Id {
                popup_id(Id::unique(id))
            }
        }
    };
}

/// Picks one date. Clicking the picked date again keeps it; [`clearable`]
/// adds a Clear button.
///
/// # Keyboard
///
/// With the button focused, Enter or Space (a click) or Down opens the dialog
/// on the selected day, or on today. The dialog is modal: the page behind is
/// inert. Escape or a press outside closes it, and Escape hands focus back to
/// the button. Choosing a date closes it. The calendar's own keys are those of
/// [`Calendar`].
///
/// # Accessibility
///
/// The button has role `Button`, named by [`DatePicker::label`] (or "Date")
/// followed by the picked date, or "not set" while empty. It reports a dialog
/// popup, whether it is expanded and the dialog it controls, and invalid or
/// disabled when set. The dialog has role `Dialog`, named "Choose date".
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::overlays::{CivilDate, DatePicker};
/// let t = tokito_ui::Tokens::dark();
/// let today = CivilDate::new(2026, 12, 16).unwrap();
/// let mut due: Option<CivilDate> = None;
/// let out = DatePicker::new("due_date", &mut due, today)
///     .placeholder("Due date")
///     .show(ui, &t);
/// assert!(!out.changed);
/// # });
/// ```
///
/// [`clearable`]: DatePicker::clearable
#[must_use]
pub struct DatePicker<'a> {
    core: Core<'a, CivilDate>,
    value: &'a mut Option<CivilDate>,
}

impl<'a> DatePicker<'a> {
    /// A picker keyed by `id`, storing into `value`. `today` marks the current
    /// day in the calendar.
    pub fn new(
        id: impl Hash + std::fmt::Debug,
        value: &'a mut Option<CivilDate>,
        today: CivilDate,
    ) -> Self {
        let mut core = Core::new(id, today);
        core.calendar = core.calendar.required(true);
        Self { core, value }
    }
}
picker_options!(DatePicker, CivilDate, "date");

/// Picks a range of dates in a two-month calendar.
///
/// The dialog stays open until both ends are picked. Its keyboard and
/// accessibility behaviour is that of [`DatePicker`], except that the button
/// is named "Date range" and the dialog "Choose date range" by default.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::overlays::{CivilDate, DateRange, DateRangePicker};
/// let t = tokito_ui::Tokens::dark();
/// let today = CivilDate::new(2026, 12, 16).unwrap();
/// let mut stay: Option<DateRange> = None;
/// let _ = DateRangePicker::new("stay", &mut stay, today).show(ui, &t);
/// # });
/// ```
#[must_use]
pub struct DateRangePicker<'a> {
    core: Core<'a, DateRange>,
    value: &'a mut Option<DateRange>,
}

impl<'a> DateRangePicker<'a> {
    /// A picker keyed by `id`, storing into `value`.
    pub fn new(
        id: impl Hash + std::fmt::Debug,
        value: &'a mut Option<DateRange>,
        today: CivilDate,
    ) -> Self {
        Self {
            core: Core::new(id, today),
            value,
        }
    }
}
picker_options!(DateRangePicker, DateRange, "range");

fn popup_id(id: Id) -> Id {
    id.with("popup")
}

fn button_height(t: &Tokens, size: ButtonSize) -> f32 {
    match size {
        ButtonSize::Sm => t.sizes.control_sm,
        _ => t.sizes.control_md,
    }
}

fn run<V: PickerValue>(
    core: Core<'_, V>,
    value: &mut Option<V>,
    ui: &mut Ui,
    t: &Tokens,
) -> DatePickerResponse {
    let ctx = ui.ctx().clone();
    let locale = core.calendar.resolved_locale();
    let labels = &locale.labels;
    let popup = popup_id(core.id);
    let calendar_id = (core.id, "calendar");
    let formatted = value.map(|v| match core.format {
        Some(f) => f(v, locale),
        None => v.text(locale),
    });

    let width = core.width.unwrap_or(t.sizes.menu_width);
    let height = button_height(t, core.size);
    let sense = if core.disabled {
        Sense::hover()
    } else {
        Sense::click()
    };
    let (rect, trigger) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), sense);
    if !core.disabled
        && trigger.has_focus()
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::ArrowDown))
    {
        super::set_open(&ctx, popup, true);
    }

    let name = format!(
        "{}, {}",
        core.label.unwrap_or_else(|| V::trigger_name(labels)),
        formatted.as_deref().unwrap_or(&labels.not_set)
    );
    crate::a11y::describe(&trigger, Role::Button, &name);
    if core.disabled {
        crate::a11y::set_disabled(&ctx, trigger.id);
    }
    if core.invalid {
        crate::a11y::invalid(&trigger);
    }
    if !core.disabled {
        crate::focus::ring(ui, &trigger);
        if trigger.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    let mut cal_width = 0.0;
    let mut changed = false;
    let placement = Placement::below(t).align(Align::Start);
    let frame = surface_frame(t, Surface::Popover);
    let out = Floating::from_trigger(popup, &trigger, placement, frame)
        .role(Role::Dialog)
        .name(Some(V::dialog_name(labels).to_owned()))
        .modal(true)
        .close_reason(DismissReason::ItemSelected)
        .show(
            &ctx,
            t,
            &mut Open::Uncontrolled { default: false },
            |ui, _| {
                cal_width = super::calendar::calendar_width(&ctx, t, &core.calendar);
                let current = *value;
                let mut chosen = None;
                if !core.presets.is_empty() {
                    super::select(
                        ui,
                        t,
                        (core.id, "presets"),
                        &labels.presets,
                        cal_width,
                        |ui| {
                            for (label, preset) in core.presets {
                                if super::select_option(ui, t, label, current == Some(*preset)) {
                                    chosen = Some(*preset);
                                }
                            }
                        },
                    );
                    ui.add_space(t.spacing.s2);
                }
                if let Some(preset) = chosen {
                    *value = Some(preset);
                    forget(&ctx, calendar_id);
                    changed = true;
                }
                let picked = Calendar::new(calendar_id, V::selection(value), core.today)
                    .options(core.calendar)
                    .autofocus(true)
                    .show(ui, t);
                changed |= picked.changed;
                if core.clearable && value.is_some() {
                    ui.add_space(t.spacing.s2);
                    let clear = crate::components::text_button_sized(
                        ui,
                        t,
                        ButtonKind::Secondary,
                        ButtonSize::Sm,
                        &labels.clear,
                    );
                    if clear.clicked() {
                        *value = None;
                        changed = true;
                        ui.close();
                    }
                } else if changed && value.is_some_and(V::complete) {
                    ui.close();
                }
            },
        );
    wire_trigger(&trigger, popup, egui::accesskit::HasPopup::Dialog, out.open);
    if out.response.is_none() {
        forget(&ctx, calendar_id);
    }

    // Painted after the dialog so the trigger shows this pass's value.
    let formatted = value.map(|v| match core.format {
        Some(f) => f(v, locale),
        None => v.text(locale),
    });
    paint_trigger(
        ui,
        t,
        &core,
        &trigger,
        rect,
        formatted.as_deref(),
        locale,
        out.open,
    );

    let mut response = trigger;
    if changed {
        response.mark_changed();
    }
    DatePickerResponse {
        response,
        changed,
        open: out.open,
        closed: out.closed,
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_trigger<V: PickerValue>(
    ui: &Ui,
    t: &Tokens,
    core: &Core<'_, V>,
    trigger: &Response,
    rect: egui::Rect,
    text: Option<&str>,
    locale: &CalendarLocale,
    open: bool,
) {
    let fade = |c: Color32| {
        if core.disabled {
            c.gamma_multiply(t.opacity.disabled)
        } else {
            c
        }
    };
    let hv = crate::motion::hover(ui, trigger.id, trigger.hovered() && !core.disabled);
    let radius = t.radius.rounding_sm();
    let painter = ui.painter();
    painter.rect_filled(rect, radius, fade(t.colors.popover));
    let border = if core.invalid {
        t.colors.destructive
    } else if open {
        t.colors.primary
    } else {
        crate::lerp_color(t.colors.border, t.colors.border_strong, hv)
    };
    if core.invalid {
        painter.rect_stroke(
            rect,
            radius,
            egui::Stroke::new(
                t.sizes.ring_width,
                t.colors.destructive.gamma_multiply(t.opacity.invalid_ring),
            ),
            egui::StrokeKind::Outside,
        );
    }
    painter.rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        radius,
        egui::Stroke::new(t.sizes.stroke, fade(border)),
        egui::StrokeKind::Outside,
    );
    let pad = t.typography.label;
    let (leading, align) = if crate::theme::is_rtl(ui.ctx()) {
        (rect.right() - pad, egui::Align2::RIGHT_CENTER)
    } else {
        (rect.left() + pad, egui::Align2::LEFT_CENTER)
    };
    let dir = if align == egui::Align2::RIGHT_CENTER {
        -1.0
    } else {
        1.0
    };
    painter.text(
        pos2(leading, rect.center().y),
        align,
        crate::icons::ph::CALENDAR_BLANK,
        crate::icons::font(t.sizes.icon_md),
        fade(t.colors.muted_foreground),
    );
    let text_x = leading + dir * (t.sizes.icon_md + t.spacing.s2);
    let room = (rect.width() - pad * 2.0 - t.sizes.icon_md - t.spacing.s2).max(1.0);
    let (shown, ink) = match text {
        Some(text) => (text, t.colors.foreground),
        None => (
            core.placeholder
                .unwrap_or_else(|| V::placeholder(&locale.labels)),
            t.colors.muted_foreground,
        ),
    };
    let galley = crate::theme::elided_weighted_galley(
        ui,
        shown,
        t.typography.label,
        t.typography.weight_regular,
        Color32::PLACEHOLDER,
        room,
    );
    let size = galley.size();
    let at = if dir > 0.0 {
        pos2(text_x, rect.center().y - size.y / 2.0)
    } else {
        pos2(text_x - size.x, rect.center().y - size.y / 2.0)
    };
    painter.galley(at, galley, fade(ink));
}
