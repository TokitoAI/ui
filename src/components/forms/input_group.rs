//! Compose text editors, passive addons and buttons inside one border.
use super::{editors::frame, Control};
use crate::{focus, theme, Tokens};
use egui::{Align, Id, Response, RichText, Role, Ui};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AddonAlign {
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AddonButtonSize {
    Xs,
    Sm,
    IconXs,
    IconSm,
}
#[non_exhaustive]
#[must_use]
pub struct AddonButton<'a> {
    pub id: Id,
    pub name: &'a str,
    pub icon: Option<&'a str>,
    pub size: AddonButtonSize,
    pub enabled: bool,
}
impl<'a> AddonButton<'a> {
    pub fn new(id: Id, name: &'a str) -> Self {
        Self {
            id,
            name,
            icon: None,
            size: AddonButtonSize::Sm,
            enabled: true,
        }
    }
    pub fn icon(mut self, v: &'a str) -> Self {
        self.icon = Some(v);
        self
    }
    pub fn size(mut self, v: AddonButtonSize) -> Self {
        self.size = v;
        self
    }
    pub fn enabled(mut self, v: bool) -> Self {
        self.enabled = v;
        self
    }
}
enum Addon<'a> {
    Text(&'a str),
    Icon(&'a str),
    Button(AddonButton<'a>),
}
impl Addon<'_> {
    fn content(&self, t: &Tokens) -> RichText {
        match self {
            Self::Text(text) => RichText::new(*text).color(t.colors.muted_foreground),
            Self::Icon(icon) => RichText::new(*icon)
                .font(crate::icons::font(t.sizes.icon_sm))
                .color(t.colors.muted_foreground),
            Self::Button(b) => {
                if matches!(b.size, AddonButtonSize::IconXs | AddonButtonSize::IconSm)
                    && b.icon.is_some()
                {
                    RichText::new(b.icon.unwrap_or_default()).font(crate::icons::font(
                        if b.size == AddonButtonSize::IconXs {
                            t.sizes.icon_xs
                        } else {
                            t.sizes.icon_sm
                        },
                    ))
                } else {
                    RichText::new(b.name).size(if b.size == AddonButtonSize::Xs {
                        t.typography.small
                    } else {
                        t.typography.button
                    })
                }
            }
        }
    }
    fn width(&self, ui: &Ui, t: &Tokens) -> f32 {
        let galley = egui::WidgetText::from(self.content(t)).into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Body,
        );
        if matches!(self, Self::Button(_)) {
            (galley.size().x + ui.spacing().button_padding.x * 2.0)
                .max(focus::target(t, egui::Vec2::ZERO).x)
        } else {
            galley.size().x
        }
    }
}
#[must_use]
#[non_exhaustive]
pub struct InputGroup<'a> {
    pub control: Control<'a>,
    addons: Vec<(AddonAlign, Addon<'a>)>,
}
impl<'a> InputGroup<'a> {
    pub fn new(control: Control<'a>) -> Self {
        Self {
            control,
            addons: Vec::new(),
        }
    }
    pub fn text(mut self, align: AddonAlign, text: &'a str) -> Self {
        self.addons.push((align, Addon::Text(text)));
        self
    }
    pub fn icon(mut self, align: AddonAlign, icon: &'a str) -> Self {
        self.addons.push((align, Addon::Icon(icon)));
        self
    }
    pub fn button(mut self, align: AddonAlign, button: AddonButton<'a>) -> Self {
        self.addons.push((align, Addon::Button(button)));
        self
    }
}
#[must_use]
pub struct InputGroupResponse<R> {
    pub response: Response,
    pub inner: R,
    pub clicked: Option<Id>,
}
/// Attach passive units or named actions to the same border as the editor.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, s: &mut String) {
/// let c = Control::new(ui.scope_id().with("length"), "Length");
/// let _group = input_group(
///     ui,
///     t,
///     InputGroup::new(c).text(AddonAlign::InlineEnd, "mm"),
///     |ui, c| input(ui, t, InputOptions::new(c), s),
/// );
/// # }
/// ```
pub fn input_group<R>(
    ui: &mut Ui,
    t: &Tokens,
    opts: InputGroup<'_>,
    edit: impl FnOnce(&mut Ui, Control<'_>) -> R,
) -> InputGroupResponse<R> {
    let mut c = opts.control;
    let mut clicked = None;
    let mut descriptions = Vec::new();
    let surface = frame(t, c);
    let width = (c.dimensions(ui, t).x - surface.total_margin().sum().x).max(t.sizes.target_size);
    c.borderless = true;
    let mut body = crate::a11y::group(ui, c.id.with("addons"), Role::Group, c.name, |ui| {
        if !c.enabled {
            ui.disable();
        }
        surface.show(ui, |ui| {
            ui.set_width(width);
            let mut addons = |ui: &mut Ui, align| {
                for (_, a) in opts.addons.iter().filter(|(side, _)| *side == align) {
                    match a {
                        Addon::Button(b) => {
                            let r = ui
                                .push_id(b.id, |ui| {
                                    ui.add_enabled(
                                        b.enabled,
                                        egui::Button::new(a.content(t))
                                            .min_size(focus::target(t, egui::Vec2::ZERO)),
                                    )
                                })
                                .inner;
                            crate::a11y::button(&r, b.name);
                            focus::ring(ui, &r);
                            if r.clicked() {
                                clicked = Some(b.id);
                            }
                        }
                        _ => {
                            let r = match a {
                                Addon::Icon(icon) => {
                                    let (icon_id, rect) =
                                        ui.allocate_space(egui::Vec2::splat(t.sizes.icon_sm));
                                    ui.painter().text(
                                        rect.center(),
                                        egui::Align2::CENTER_CENTER,
                                        *icon,
                                        crate::icons::font(t.sizes.icon_sm),
                                        t.colors.muted_foreground,
                                    );
                                    ui.interact(rect, icon_id, egui::Sense::hover())
                                }
                                _ => {
                                    let r = ui.label(a.content(t));
                                    descriptions.push(r.id);
                                    r
                                }
                            };
                            if ui.is_enabled()
                                && r.contains_pointer()
                                && ui.input(|i| i.pointer.primary_clicked())
                            {
                                let id = c.focus_target(ui);
                                ui.memory_mut(|m| m.request_focus(id));
                            }
                        }
                    }
                }
            };
            let row = egui::vec2(width, c.size.height(t));
            let layout = theme::horizontal(ui.ctx(), Align::Center);
            if opts
                .addons
                .iter()
                .any(|(side, _)| *side == AddonAlign::BlockStart)
            {
                ui.allocate_ui_with_layout(row, layout, |ui| addons(ui, AddonAlign::BlockStart));
            }
            let inner = ui
                .allocate_ui_with_layout(row, layout, |ui| {
                    addons(ui, AddonAlign::InlineStart);
                    let trailing: f32 = opts
                        .addons
                        .iter()
                        .filter(|(a, _)| *a == AddonAlign::InlineEnd)
                        .map(|(_, a)| a.width(ui, t) + ui.spacing().item_spacing.x)
                        .sum();
                    let inner = edit(
                        ui,
                        c.width((ui.available_width() - trailing).max(t.sizes.target_size)),
                    );
                    addons(ui, AddonAlign::InlineEnd);
                    inner
                })
                .inner;
            if opts
                .addons
                .iter()
                .any(|(side, _)| *side == AddonAlign::BlockEnd)
            {
                ui.allocate_ui_with_layout(row, layout, |ui| addons(ui, AddonAlign::BlockEnd));
            }
            inner
        })
    });
    if let Some(r) = ui.ctx().read_response(c.focus_target(ui)) {
        if r.changed() {
            body.response.mark_changed();
        }
        for id in descriptions {
            crate::a11y::described_by(&r, id);
        }
        focus::ring_at(ui, &r, body.response.rect);
    }
    InputGroupResponse {
        response: body.response,
        inner: body.inner.inner,
        clicked,
    }
}
