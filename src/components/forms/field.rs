//! The shared model behind every Forms control, and the layout around it.
//!
//! A [`Control`] carries the id, accessible name, size and state that each
//! editor, picker and slider takes. [`field`] wraps one control with a visible
//! label, a description and an error message, and wires the three to the
//! control for assistive technology. [`form`], [`field_set`] and
//! [`field_group`] add a landmark or a named group around several fields.
//!
//! Validation is owned by the caller: pass [`Validation::Invalid`] with a
//! message each frame the value is wrong. TokitoUI draws and announces it but
//! never decides what is valid. Reach for this module when you build a form;
//! for a lone control, pass a [`Control`] straight to the editor.
use crate::components::data::caption_job;
use crate::{a11y, focus, theme, Tokens};
use egui::{Id, InnerResponse, Response, Role, Ui};

/// The height of a form control. Each size reads a token, so a theme can
/// change it.
#[non_exhaustive]
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldSize {
    /// A compact control, `sizes.control_sm` (30 pt by default).
    Small,
    /// The standard control, `sizes.control_md` (34 pt by default).
    #[default]
    Default,
    /// A roomy control, `sizes.control_lg` (40 pt by default).
    Large,
}
impl FieldSize {
    pub(super) fn height(self, t: &Tokens) -> f32 {
        match self {
            Self::Small => t.sizes.control_sm,
            Self::Default => t.sizes.control_md,
            Self::Large => t.sizes.control_lg,
        }
    }
}

/// The caller's verdict on a control's value. TokitoUI shows it; it never
/// computes it.
///
/// Only [`Validation::Invalid`] changes how a control looks or what it
/// reports. [`Validation::Unchecked`] and [`Validation::Valid`] draw and
/// report the same.
///
/// ```
/// # use tokito_ui::components::*;
/// # egui::__run_test_ui(|ui| {
/// let name = "";
/// let c = Control::new(ui.scope_id().with("name"), "Name").validation(if name.is_empty() {
///     Validation::Invalid("Enter a name.")
/// } else {
///     Validation::Valid
/// });
/// # let _ = c;
/// # });
/// ```
#[non_exhaustive]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Validation<'a> {
    /// The value has not been judged yet. The default.
    #[default]
    Unchecked,
    /// The value passed. It looks the same as `Unchecked`.
    Valid,
    /// The value failed, with a message for the user. The control gets a
    /// `destructive` border and reports itself invalid; [`field`] also shows
    /// the message under the control.
    Invalid(&'a str),
}

impl<'a> Validation<'a> {
    pub(super) fn message(self) -> Option<&'a str> {
        match self {
            Self::Invalid(message) => Some(message),
            _ => None,
        }
    }
    pub(super) fn border(self, t: &Tokens, normal: egui::Color32) -> egui::Color32 {
        if self.message().is_some() {
            t.colors.destructive
        } else {
            normal
        }
    }
}

/// The identity, accessible name, size and state that every Forms control
/// takes. Build one with [`Control::new`] and chain the setters.
///
/// ```
/// # use tokito_ui::components::*;
/// # egui::__run_test_ui(|ui| {
///
/// let c = Control::new(ui.scope_id().with("email"), "Email")
///     .required(true)
///     .description("We only use it to sign you in.")
///     .size(FieldSize::Large);
/// # let _ = c;
/// # });
/// ```
#[must_use]
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Control<'a> {
    /// The control's id. Keep it stable and unique on screen: focus, edit
    /// state and the ids of the label and field group are derived from it.
    pub id: Id,
    /// The accessible name, and the text [`field_label`] draws.
    pub name: &'a str,
    /// The control's height.
    pub size: FieldSize,
    /// When false the control is greyed out, ignores input and reports itself
    /// disabled.
    pub enabled: bool,
    /// When true the value is shown but cannot be edited; the control stays
    /// focusable and reports itself read-only.
    pub read_only: bool,
    /// When true the control reports itself required and [`field_label`]
    /// appends ` *` to the label.
    pub required: bool,
    /// The caller's verdict on the value.
    pub validation: Validation<'a>,
    /// Help text, reported as the accessible description. [`field`] also draws
    /// it under the control.
    pub description: &'a str,
    /// Replaces the message shown when a slider or tier field has a bad
    /// bound, step, value or stop list.
    pub configuration_error: Option<&'a str>,
    /// The preferred width in points, capped at the width available. `None` uses
    /// all of the width available.
    pub width: Option<f32>,
    pub(super) grouped: bool,
    pub(super) borderless: bool,
}
impl<'a> Control<'a> {
    /// Creates a control with default state: [`FieldSize::Default`], enabled,
    /// editable, optional, [`Validation::Unchecked`], no description and no
    /// width.
    pub fn new(id: Id, name: &'a str) -> Self {
        Self {
            id,
            name,
            size: FieldSize::Default,
            enabled: true,
            read_only: false,
            required: false,
            validation: Validation::Unchecked,
            description: "",
            configuration_error: None,
            width: None,
            grouped: false,
            borderless: false,
        }
    }
    /// Sets the height of the control.
    pub fn size(mut self, value: FieldSize) -> Self {
        self.size = value;
        self
    }
    /// Sets whether the control accepts input.
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
    /// Sets whether the control shows its value without letting the user edit it.
    pub fn read_only(mut self, value: bool) -> Self {
        self.read_only = value;
        self
    }
    /// Marks the control as required.
    pub fn required(mut self, value: bool) -> Self {
        self.required = value;
        self
    }
    /// Sets the caller's verdict on the value.
    pub fn validation(mut self, value: Validation<'a>) -> Self {
        self.validation = value;
        self
    }
    /// Sets the help text.
    pub fn description(mut self, value: &'a str) -> Self {
        self.description = value;
        self
    }
    /// Sets the message shown when a slider's configuration is invalid.
    pub fn configuration_error(mut self, message: &'a str) -> Self {
        self.configuration_error = Some(message);
        self
    }
    /// Sets the preferred width in points.
    pub fn width(mut self, value: f32) -> Self {
        self.width = Some(value);
        self
    }
    pub(super) fn dimensions(self, ui: &Ui, t: &Tokens) -> egui::Vec2 {
        // A borderless editor sits inside a group's border, which pads it vertically already.
        let pad = if self.borderless {
            super::editors::frame_padding_y(t)
        } else {
            0.0
        };
        focus::target(
            t,
            egui::vec2(
                self.width
                    .unwrap_or_else(|| ui.available_width())
                    .min(ui.available_width()),
                self.size.height(t) - pad,
            ),
        )
    }
    pub(super) fn decorate(self, ui: &Ui, r: &Response, role: Role) {
        a11y::node(r, |n| {
            n.set_role(role);
            n.set_label(a11y::name(self.name));
            if !self.description.is_empty() {
                n.set_description(self.description);
            }
            if self.required {
                n.set_required();
            }
            if self.read_only {
                n.set_read_only();
            }
            if !self.enabled || !r.enabled() {
                n.set_disabled();
            }
            if let Validation::Invalid(message) = self.validation {
                n.set_invalid(egui::accesskit::Invalid::True);
                if !self.grouped {
                    n.set_description(format!("{} {message}", self.description).trim());
                }
            }
        });
        let pass = ui.ctx().cumulative_pass_nr();
        ui.data_mut(|d| d.insert_temp(self.id.with("semantic-target"), (pass, r.id)));
        if let Some((pass, label)) =
            ui.data(|d| d.get_temp::<(u64, Id)>(self.id.with("field-label")))
        {
            if pass == ui.ctx().cumulative_pass_nr() {
                a11y::labelled_by(r, label);
            }
        }
    }
    pub(super) fn focus_target(self, ui: &Ui) -> Id {
        ui.data(|d| {
            d.get_temp(self.id.with("focus-target")).or_else(|| {
                d.get_temp::<(u64, Id)>(self.id.with("semantic-target"))
                    .map(|(_, id)| id)
            })
        })
        .unwrap_or(self.id)
    }
}

/// Where [`field`] puts the label relative to the control.
#[non_exhaustive]
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldLayout {
    /// The label sits above the control, small (the small text size, 12 pt by default, medium weight) and muted. The
    /// default.
    #[default]
    Vertical,
    /// The label sits beside the control, in the reading direction.
    Horizontal,
    /// Beside the control when the label, a gap and the control's width fit
    /// the space available, above it otherwise.
    Responsive,
}
/// The options for [`field`]: the control and the label layout.
#[non_exhaustive]
#[must_use]
#[derive(Clone, Copy)]
pub struct FieldOptions<'a> {
    /// The control the field labels.
    pub control: Control<'a>,
    /// Where the label goes.
    pub layout: FieldLayout,
    /// Draw the label as a [`caption_label`](crate::components::caption_label):
    /// small, upper-case and tracked, to sit among other captions. The label
    /// still names the control. Default false.
    pub caption_label: bool,
}
impl<'a> FieldOptions<'a> {
    /// Creates options for `control` with [`FieldLayout::Vertical`].
    pub fn new(control: Control<'a>) -> Self {
        Self {
            control,
            layout: FieldLayout::Vertical,
            caption_label: false,
        }
    }
    /// Sets where the label goes.
    pub fn layout(mut self, value: FieldLayout) -> Self {
        self.layout = value;
        self
    }
    /// Sets whether the label is drawn in the caption style.
    pub fn caption_label(mut self, value: bool) -> Self {
        self.caption_label = value;
        self
    }
}
/// The options for [`form`].
#[non_exhaustive]
#[must_use]
pub struct FormOptions<'a> {
    /// The id of the form's scope. Keep it stable.
    pub id: Id,
    /// The accessible name of the form landmark.
    pub name: &'a str,
    /// When false every control inside is disabled and the form reports
    /// itself disabled.
    pub enabled: bool,
    /// When true the form reports itself busy to assistive technology. It
    /// does not disable the controls.
    pub busy: bool,
}
impl<'a> FormOptions<'a> {
    /// Creates options for an enabled form that is not busy.
    pub fn new(id: Id, name: &'a str) -> Self {
        Self {
            id,
            name,
            enabled: true,
            busy: false,
        }
    }
    /// Sets whether the controls inside accept input.
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
    /// Sets whether the form reports itself busy.
    pub fn busy(mut self, value: bool) -> Self {
        self.busy = value;
        self
    }
}
/// Draws a named form landmark around `body`. The caller handles submission
/// and owns validation: this adds no submit button and no key handling.
///
/// Reach for it once per form, around the fields. It adds no visible chrome.
///
/// # Accessibility
///
/// The group has the AccessKit role `Form` and `opts.name` as its name. It
/// reports busy when [`FormOptions::busy`] is set and disabled when
/// [`FormOptions::enabled`] is false.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// form(
///     ui,
///     &t,
///     FormOptions::new(ui.scope_id().with("contact"), "Contact"),
///     |ui| ui.label("Contact details"),
/// );
/// # });
/// ```
pub fn form<R>(
    ui: &mut Ui,
    _t: &Tokens,
    opts: FormOptions<'_>,
    body: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    a11y::group(ui, opts.id, Role::Form, opts.name, |ui| {
        if opts.busy {
            a11y::set_busy(ui.ctx(), ui.unique_id());
        }
        if !opts.enabled {
            ui.disable();
            a11y::set_disabled(ui.ctx(), ui.unique_id());
        }
        body(ui)
    })
}
/// Groups related controls under a visible legend, such as the options of one
/// question.
///
/// # Accessibility
///
/// The group has the role `Group`, named by `legend`. The legend text is drawn
/// in bold and carries the role `Legend`.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// field_set(ui, &t, ui.scope_id().with("identity"), "Identity", |ui| {
///     ui.label("Personal details")
/// });
/// # });
/// ```
pub fn field_set<R>(
    ui: &mut Ui,
    _t: &Tokens,
    id: Id,
    legend: &str,
    body: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    a11y::group(ui, id, Role::Group, legend, |ui| {
        ui.with_layout(theme::vertical(ui.ctx()), |ui| {
            let r = ui.strong(legend);
            a11y::node(&r, |n| n.set_role(Role::Legend));
            a11y::set_labelled_by(ui.ctx(), ui.unique_id(), r.id);
            body(ui)
        })
        .inner
    })
}
/// Groups form rows under an accessible name without drawing a legend. Use
/// [`field_set`] when the group needs a visible title.
///
/// # Accessibility
///
/// The group has the role `Group` and `name` as its name.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// field_group(ui, &t, ui.scope_id().with("address"), "Address", |ui| {
///     ui.label("Postal address")
/// });
/// # });
/// ```
pub fn field_group<R>(
    ui: &mut Ui,
    _t: &Tokens,
    id: Id,
    name: &str,
    body: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    a11y::group(ui, id, Role::Group, name, body)
}
/// Draws a horizontal rule between field groups, with an optional muted
/// caption above it. It is visual only. Returns the separator's response.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// field_separator(ui, &t, ui.scope_id().with("other"), Some("Other settings"));
/// # });
/// ```
pub fn field_separator(ui: &mut Ui, t: &Tokens, id: Id, text: Option<&str>) -> Response {
    ui.push_id(id, |ui| {
        ui.with_layout(theme::vertical(ui.ctx()), |ui| {
            if let Some(text) = text {
                ui.colored_label(t.colors.muted_foreground, text);
            }
            ui.separator()
        })
        .inner
    })
    .inner
}
/// Draws the visible label for `c`: its name, followed by ` *` when the
/// control is required. [`field`] calls this for you; call it yourself to
/// place the label away from the control.
///
/// This is the stacked label: the small text size (12 pt by default), medium weight, in muted ink. A label that sits
/// beside the control is drawn by [`field`] in the Body style instead.
///
/// Clicking an enabled label moves focus to the control. The label itself is
/// not a Tab stop. A disabled control gets a muted label that ignores clicks.
///
/// # Accessibility
///
/// The label has the role `Label`. Draw it and the control in the same frame
/// from the same [`Control`] (same id): the label then becomes the control's
/// accessible name through an AccessKit `labelled_by` link, whichever of the
/// two is drawn first.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut s = String::new();
/// let c = Control::new(ui.scope_id().with("name"), "Name");
/// field_label(ui, &t, &c);
/// input(ui, &t, InputOptions::new(c), &mut s);
/// # });
/// ```
pub fn field_label(ui: &mut Ui, t: &Tokens, c: &Control<'_>) -> Response {
    label_row(ui, t, c, 0.0, true, false)
}
/// The (size, weight, colour) of a stacked label: small, medium, muted. The
/// side label is not styled here: it keeps the Body text style.
fn stacked_label_style(t: &Tokens, enabled: bool) -> (f32, f32, egui::Color32) {
    let color = if enabled {
        t.colors.muted_foreground
    } else {
        t.colors.disabled_foreground
    };
    (t.typography.small, t.typography.weight_medium, color)
}
/// The key under which a multi-line editor records the height of its first line, so a label drawn
/// beside it can be centred on that line rather than on the whole editor.
pub(super) fn first_row_key(id: Id) -> Id {
    id.with("first-row-height")
}
/// [`field_label`] in a row at least `min_height` tall, with the text centred in the row.
/// A `stacked` label is small and muted; a side label is Body in `foreground`.
/// A `caption` label is drawn in the caption style.
fn label_row(
    ui: &mut Ui,
    t: &Tokens,
    c: &Control<'_>,
    min_height: f32,
    stacked: bool,
    caption: bool,
) -> Response {
    let enabled = c.enabled && ui.is_enabled();
    let (size, weight, stacked_color) = stacked_label_style(t, enabled);
    let color = if !enabled {
        t.colors.disabled_foreground
    } else if caption {
        t.colors.subtle_foreground
    } else if stacked {
        stacked_color
    } else {
        t.colors.foreground
    };
    let text = if c.required {
        format!("{} *", c.name)
    } else {
        c.name.to_owned()
    };
    let rtl = theme::is_rtl(ui.ctx());
    let galley = if caption {
        let mut job = caption_job(t, &text, color);
        job.wrap.max_width = ui.available_width();
        ui.painter().layout_job(job)
    } else if stacked {
        theme::wrapped_weighted_galley(ui, &text, size, weight, color, ui.available_width(), rtl)
    } else {
        ui.painter().layout(
            text,
            egui::TextStyle::Body.resolve(ui.style()),
            color,
            ui.available_width(),
        )
    };
    // A stacked label is as big as its text: the control under it is the real target.
    let size = if stacked {
        galley.size()
    } else {
        focus::target(
            t,
            egui::vec2(galley.size().x, galley.size().y.max(min_height)),
        )
    };
    let (_, rect) = ui.allocate_space(size);
    let r = ui.interact(
        rect,
        c.id.with("label"),
        if enabled {
            egui::Sense::CLICK
        } else {
            egui::Sense::hover()
        },
    );
    let x = if rtl && stacked && !caption {
        // A right-aligned galley's rows end at its origin.
        rect.right()
    } else if rtl {
        rect.right() - galley.size().x
    } else {
        rect.left()
    };
    ui.painter().galley(
        egui::pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    // `Sense::CLICK` is not focusable, so egui does not fill the node's bounds
    // or its Click action; set them here.
    a11y::node(&r, |node| {
        node.set_role(Role::Label);
        node.set_value(c.name);
        node.set_bounds(egui::accesskit::Rect {
            x0: r.rect.min.x.into(),
            y0: r.rect.min.y.into(),
            x1: r.rect.max.x.into(),
            y1: r.rect.max.y.into(),
        });
        if enabled {
            node.add_action(egui::accesskit::Action::Click);
        } else {
            node.set_disabled();
        }
    });
    // Focus the control on the frame after the click. On the click frame egui
    // takes focus back from any widget the pointer is not over, which would
    // undo a request made then.
    let focus_pending = c.id.with("label-focus-pending");
    if enabled && r.clicked() {
        ui.data_mut(|d| d.insert_temp(focus_pending, true));
        ui.ctx().request_repaint();
    }
    if enabled
        && !ui.input(|i| i.pointer.any_click())
        && ui
            .data_mut(|d| d.remove_temp::<bool>(focus_pending))
            .unwrap_or(false)
    {
        let id = c.focus_target(ui);
        ui.memory_mut(|m| m.request_focus(id));
    }
    let pass = ui.ctx().cumulative_pass_nr();
    let target = ui.data_mut(|d| {
        d.insert_temp(c.id.with("field-label"), (pass, r.id));
        d.get_temp::<(u64, Id)>(c.id.with("semantic-target"))
            .filter(|(seen, _)| *seen == pass)
    });
    if let Some((_, id)) = target {
        a11y::set_labelled_by(ui.ctx(), id, r.id);
    }

    r
}
/// Draws a label, a control, its description and its validation message as
/// one field. `body` receives a copy of the control to hand to an editor.
///
/// A label above the control is small and muted (see [`field_label`]); a
/// label beside it is Body in `foreground`.
///
/// Under the control the field draws `description` in muted text, then the
/// [`Validation::Invalid`] message in the `destructive` colour. Use
/// [`FieldOptions::layout`] to put the label beside the control.
///
/// # Accessibility
///
/// The field is a `Group` named by the control's name. Inside it the label
/// names the control (see [`field_label`]), the description is linked as the
/// control's accessible description, and the error is linked as its error
/// message and marks it invalid. The error text is also announced through a
/// polite live region each time it changes; an empty message clears the
/// region.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut s = String::new();
/// let c = Control::new(ui.scope_id().with("name"), "Project name").required(true);
/// field(ui, &t, FieldOptions::new(c), |ui, c| {
///     input(ui, &t, InputOptions::new(c), &mut s)
/// });
/// # });
/// ```
pub fn field<R>(
    ui: &mut Ui,
    t: &Tokens,
    opts: FieldOptions<'_>,
    body: impl FnOnce(&mut Ui, Control<'_>) -> R,
) -> InnerResponse<R> {
    let mut c = opts.control;
    c.grouped = true;
    a11y::group(ui, c.id.with("field"), Role::Group, c.name, |ui| {
        // The label, control, description and error sit close together whatever spacing the
        // parent uses between its own children.
        ui.spacing_mut().item_spacing.y = t.spacing.s1;
        let side = match opts.layout {
            FieldLayout::Vertical => false,
            FieldLayout::Horizontal => true,
            FieldLayout::Responsive => {
                let label_width = if opts.caption_label {
                    ui.painter()
                        .layout_job(caption_job(t, c.name, t.colors.subtle_foreground))
                        .size()
                        .x
                } else {
                    ui.painter()
                        .layout_no_wrap(
                            c.name.to_owned(),
                            egui::TextStyle::Body.resolve(ui.style()),
                            t.colors.foreground,
                        )
                        .size()
                        .x
                };
                let control_width = c
                    .width
                    .unwrap_or(t.sizes.menu_min_width)
                    .max(t.sizes.column_narrow);
                ui.available_width() >= label_width + t.spacing.s3 + control_width
            }
        };
        let draw = |ui: &mut Ui| {
            if side {
                let first_row = ui
                    .data(|d| d.get_temp::<f32>(first_row_key(c.id)))
                    .unwrap_or_else(|| c.size.height(t));
                label_row(ui, t, &c, first_row, false, opts.caption_label);
            } else {
                label_row(ui, t, &c, 0.0, true, opts.caption_label);
            }
            ui.with_layout(theme::vertical(ui.ctx()), |ui| {
                let inner = body(ui, c);
                let target = ui
                    .data(|d| {
                        d.get_temp::<(u64, Id)>(c.id.with("semantic-target"))
                            .map(|(_, id)| id)
                    })
                    .unwrap_or(c.id);
                if !c.description.is_empty() {
                    let r = ui.add(egui::Label::new(
                        egui::RichText::new(c.description)
                            .size(t.typography.small)
                            .color(t.colors.muted_foreground),
                    ));
                    a11y::set_described_by(ui.ctx(), target, r.id);
                }
                let error = if let Validation::Invalid(text) = c.validation {
                    let r = ui.add(egui::Label::new(
                        egui::RichText::new(text)
                            .size(t.typography.small)
                            .color(t.colors.destructive),
                    ));
                    a11y::set_error_message(ui.ctx(), target, r.id);
                    text
                } else {
                    ""
                };
                a11y::announce(
                    ui.ctx(),
                    c.id.with("validation"),
                    egui::accesskit::Live::Polite,
                    error,
                );
                inner
            })
            .inner
        };
        if side {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), c.size.height(t)),
                theme::horizontal(ui.ctx(), egui::Align::Min),
                draw,
            )
            .inner
        } else {
            ui.with_layout(theme::vertical(ui.ctx()), draw).inner
        }
    })
}
