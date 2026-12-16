//! Caller-owned validation and semantic grouping for form controls.
use crate::{a11y, focus, theme, Tokens};
use egui::{Id, InnerResponse, Response, Role, Ui};

/// Height of a form control in the current theme.
#[non_exhaustive]
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldSize {
    Small,
    #[default]
    Default,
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

#[non_exhaustive]
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Validation<'a> {
    #[default]
    Unchecked,
    Valid,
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

/// Identity, accessible name, size and model state shared by Forms widgets.
#[must_use]
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Control<'a> {
    pub id: Id,
    pub name: &'a str,
    pub size: FieldSize,
    pub enabled: bool,
    pub read_only: bool,
    pub required: bool,
    pub validation: Validation<'a>,
    pub description: &'a str,
    /// Override the diagnostic shown when a slider's configuration is invalid.
    pub configuration_error: Option<&'a str>,
    pub width: Option<f32>,
    pub(super) grouped: bool,
    pub(super) borderless: bool,
}
impl<'a> Control<'a> {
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
    pub fn size(mut self, value: FieldSize) -> Self {
        self.size = value;
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
    pub fn read_only(mut self, value: bool) -> Self {
        self.read_only = value;
        self
    }
    pub fn required(mut self, value: bool) -> Self {
        self.required = value;
        self
    }
    pub fn validation(mut self, value: Validation<'a>) -> Self {
        self.validation = value;
        self
    }
    pub fn description(mut self, value: &'a str) -> Self {
        self.description = value;
        self
    }
    pub fn configuration_error(mut self, message: &'a str) -> Self {
        self.configuration_error = Some(message);
        self
    }
    pub fn width(mut self, value: f32) -> Self {
        self.width = Some(value);
        self
    }
    pub(super) fn dimensions(self, ui: &Ui, t: &Tokens) -> egui::Vec2 {
        focus::target(
            t,
            egui::vec2(
                self.width
                    .unwrap_or_else(|| ui.available_width())
                    .min(ui.available_width()),
                self.size.height(t),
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

#[non_exhaustive]
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldLayout {
    #[default]
    Vertical,
    Horizontal,
    Responsive,
}
#[non_exhaustive]
#[must_use]
#[derive(Clone, Copy)]
pub struct FieldOptions<'a> {
    pub control: Control<'a>,
    pub layout: FieldLayout,
}
impl<'a> FieldOptions<'a> {
    pub fn new(control: Control<'a>) -> Self {
        Self {
            control,
            layout: FieldLayout::Vertical,
        }
    }
    pub fn layout(mut self, value: FieldLayout) -> Self {
        self.layout = value;
        self
    }
}
#[non_exhaustive]
#[must_use]
pub struct FormOptions<'a> {
    pub id: Id,
    pub name: &'a str,
    pub enabled: bool,
    pub busy: bool,
}
impl<'a> FormOptions<'a> {
    pub fn new(id: Id, name: &'a str) -> Self {
        Self {
            id,
            name,
            enabled: true,
            busy: false,
        }
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
    pub fn busy(mut self, value: bool) -> Self {
        self.busy = value;
        self
    }
}
/// Named form landmark. The caller handles submission and owns validation.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens) {
/// form(
///     ui,
///     t,
///     FormOptions::new(ui.scope_id().with("contact"), "Contact"),
///     |ui| ui.label("Contact details"),
/// );
/// # }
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
/// Group related controls under a visible legend.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens) {
/// field_set(ui, t, ui.scope_id().with("identity"), "Identity", |ui| {
///     ui.label("Personal details")
/// });
/// # }
/// ```
pub fn field_set<R>(
    ui: &mut Ui,
    _t: &Tokens,
    id: Id,
    legend: &str,
    body: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    a11y::group(ui, id, Role::Group, legend, |ui| {
        let r = ui.strong(legend);
        a11y::node(&r, |n| n.set_role(Role::Legend));
        a11y::set_labelled_by(ui.ctx(), ui.unique_id(), r.id);
        body(ui)
    })
}
/// Group form rows without an additional visible legend.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens) {
/// field_group(ui, t, ui.scope_id().with("address"), "Address", |ui| {
///     ui.label("Postal address")
/// });
/// # }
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
/// Separate field groups with an optional caption.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens) {
/// field_separator(ui, t, ui.scope_id().with("other"), Some("Other settings"));
/// # }
/// ```
pub fn field_separator(ui: &mut Ui, t: &Tokens, id: Id, text: Option<&str>) -> Response {
    ui.push_id(id, |ui| {
        if let Some(text) = text {
            ui.colored_label(t.colors.muted_foreground, text);
        }
        ui.separator()
    })
    .inner
}
/// A visible label. Click it to focus the associated control.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, s: &mut String) {
/// let c = Control::new(ui.scope_id().with("name"), "Name");
/// field_label(ui, t, &c);
/// input(ui, t, InputOptions::new(c), s);
/// # }
/// ```
pub fn field_label(ui: &mut Ui, t: &Tokens, c: &Control<'_>) -> Response {
    let enabled = c.enabled && ui.is_enabled();
    let color = if enabled {
        t.colors.foreground
    } else {
        t.colors.disabled_foreground
    };
    let text = if c.required {
        format!("{} *", c.name)
    } else {
        c.name.to_owned()
    };
    let galley = ui.painter().layout(
        text,
        egui::TextStyle::Body.resolve(ui.style()),
        color,
        ui.available_width(),
    );
    let (_, rect) = ui.allocate_space(focus::target(t, galley.size()));
    let r = ui.interact(
        rect,
        c.id.with("label"),
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let x = if theme::is_rtl(ui.ctx()) {
        rect.right() - galley.size().x
    } else {
        rect.left()
    };
    ui.painter().galley(
        egui::pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    ui.memory_mut(|m| m.ignore_focus(r.id));
    a11y::node(&r, |node| {
        node.set_role(Role::Label);
        node.set_value(c.name);
        if !enabled {
            node.set_disabled();
        }
    });
    if enabled && r.clicked() {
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
/// Render a label, editor, help text and validation message as one field.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, s: &mut String) {
/// let c = Control::new(ui.scope_id().with("name"), "Project name").required(true);
/// field(ui, t, FieldOptions::new(c), |ui, c| {
///     input(ui, t, InputOptions::new(c), s)
/// });
/// # }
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
        let side = match opts.layout {
            FieldLayout::Vertical => false,
            FieldLayout::Horizontal => true,
            FieldLayout::Responsive => {
                let label_width = ui
                    .painter()
                    .layout_no_wrap(
                        c.name.to_owned(),
                        egui::TextStyle::Body.resolve(ui.style()),
                        t.colors.foreground,
                    )
                    .size()
                    .x;
                ui.available_width()
                    >= label_width + t.spacing.s3 + c.width.unwrap_or(t.sizes.menu_min_width)
            }
        };
        let draw = |ui: &mut Ui| {
            field_label(ui, t, &c);
            ui.vertical(|ui| {
                let inner = body(ui, c);
                let target = ui
                    .data(|d| {
                        d.get_temp::<(u64, Id)>(c.id.with("semantic-target"))
                            .map(|(_, id)| id)
                    })
                    .unwrap_or(c.id);
                if !c.description.is_empty() {
                    let r = ui.colored_label(t.colors.muted_foreground, c.description);
                    a11y::set_described_by(ui.ctx(), target, r.id);
                }
                let error = if let Validation::Invalid(text) = c.validation {
                    let r = ui.colored_label(t.colors.destructive, text);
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
            ui.vertical(draw).inner
        }
    })
}
