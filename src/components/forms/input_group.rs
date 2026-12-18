//! [`input_group`]: an editor, passive addons and buttons inside one border.
//!
//! Use it for a field that carries a unit ("mm"), a leading icon, or a small
//! action such as "Copy" or "Clear". The editor draws no border of its own;
//! the group draws one around everything and shows the focus ring when the
//! editor is focused.
use super::{editors::frame, Control};
use crate::{focus, theme, Tokens};
use egui::{Align, Id, Response, RichText, Role, Ui};

/// Where an addon sits in an [`input_group`]. Start and end follow the
/// reading direction, so they swap in a right-to-left theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AddonAlign {
    /// On the editor's row, before the editor.
    InlineStart,
    /// On the editor's row, after the editor.
    InlineEnd,
    /// On its own row above the editor.
    BlockStart,
    /// On its own row below the editor.
    BlockEnd,
}
/// The size and look of an [`AddonButton`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AddonButtonSize {
    /// A text button in the small type size.
    Xs,
    /// A text button in the button type size.
    Sm,
    /// An icon-only button with a small glyph (`sizes.icon_xs`). Without an
    /// icon it falls back to the text of its name.
    IconXs,
    /// An icon-only button with a larger glyph (`sizes.icon_sm`). Without an
    /// icon it falls back to the text of its name.
    IconSm,
}
/// A button placed inside an [`input_group`]. Every button is at least the
/// minimum touch target in size.
#[non_exhaustive]
#[must_use]
pub struct AddonButton<'a> {
    /// The button's id, stable across frames. [`InputGroupResponse::clicked`]
    /// reports it on the frame the button is clicked.
    pub id: Id,
    /// The accessible name, and the visible text of the text sizes.
    pub name: &'a str,
    /// The icon glyph shown by the icon sizes.
    pub icon: Option<&'a str>,
    /// The size and look of the button.
    pub size: AddonButtonSize,
    /// When false the button is dimmed and ignores clicks.
    pub enabled: bool,
}
impl<'a> AddonButton<'a> {
    /// Creates an enabled [`AddonButtonSize::Sm`] text button with no icon.
    pub fn new(id: Id, name: &'a str) -> Self {
        Self {
            id,
            name,
            icon: None,
            size: AddonButtonSize::Sm,
            enabled: true,
        }
    }
    /// Sets the icon glyph.
    pub fn icon(mut self, v: &'a str) -> Self {
        self.icon = Some(v);
        self
    }
    /// Sets the size and look of the button.
    pub fn size(mut self, v: AddonButtonSize) -> Self {
        self.size = v;
        self
    }
    /// Sets whether the button accepts clicks.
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
/// The options for [`input_group`]: the control and its addons. Addons are
/// drawn in the order they were added, within each [`AddonAlign`] slot.
#[must_use]
#[non_exhaustive]
pub struct InputGroup<'a> {
    /// Identity, name and state shared by the group and its editor.
    pub control: Control<'a>,
    addons: Vec<(AddonAlign, Addon<'a>)>,
}
impl<'a> InputGroup<'a> {
    /// Creates a group for `control` with no addons.
    pub fn new(control: Control<'a>) -> Self {
        Self {
            control,
            addons: Vec::new(),
        }
    }
    /// Adds muted passive text, such as a unit.
    pub fn text(mut self, align: AddonAlign, text: &'a str) -> Self {
        self.addons.push((align, Addon::Text(text)));
        self
    }
    /// Adds a passive icon glyph.
    pub fn icon(mut self, align: AddonAlign, icon: &'a str) -> Self {
        self.addons.push((align, Addon::Icon(icon)));
        self
    }
    /// Adds a clickable [`AddonButton`].
    pub fn button(mut self, align: AddonAlign, button: AddonButton<'a>) -> Self {
        self.addons.push((align, Addon::Button(button)));
        self
    }
}
/// What [`input_group`] returns: the group, the editor's result and any button
/// click.
#[must_use]
pub struct InputGroupResponse<R> {
    /// The group's response. `.changed()` is true when the editor's response
    /// changed this frame.
    pub response: Response,
    /// Whatever the editor closure returned.
    pub inner: R,
    /// The id of the [`AddonButton`] clicked this frame, if any.
    pub clicked: Option<Id>,
}
/// Draws an editor with addons inside one shared border: units, icons and
/// named action buttons placed before, after, above or below the text.
///
/// `edit` draws the editor. It receives a copy of the control with its own
/// border switched off and its width cut to leave room for the trailing
/// addons; pass that control on to [`input`](fn@crate::components::input),
/// [`number_field`](fn@crate::components::number_field) or similar. Check
/// [`InputGroupResponse::clicked`] for button clicks.
///
/// Clicking a passive text or icon addon moves focus to the editor. With
/// `enabled` false the whole group is disabled.
///
/// # Keyboard
///
/// Addon buttons are ordinary Tab stops in drawing order, and Space or Enter
/// activates one. Passive addons are not focusable.
///
/// # Accessibility
///
/// The group has the role `Group`, named by the control's name. Each button is
/// a `Button` named by its [`AddonButton::name`], even when it shows only an
/// icon. Passive text addons become part of the editor's accessible
/// description; icon addons carry no name.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut s = String::new();
/// let c = Control::new(ui.scope_id().with("length"), "Length");
/// let _group = input_group(
///     ui,
///     &t,
///     InputGroup::new(c).text(AddonAlign::InlineEnd, "mm"),
///     |ui, c| input(ui, &t, InputOptions::new(c), &mut s),
/// );
/// # });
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
    // The shared border already pads the rows vertically, so the rows give back that padding to
    // keep the group exactly as tall as a plain input.
    let row_height =
        (c.size.height(t) - super::editors::frame_padding_y(t)).max(t.sizes.target_size);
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
                                    // A button never grows the row past the input's own height.
                                    let fit = (row_height
                                        - ui.text_style_height(&egui::TextStyle::Button))
                                        / 2.0;
                                    let padding = &mut ui.spacing_mut().button_padding.y;
                                    *padding = padding.min(fit.max(0.0));
                                    ui.add_enabled(
                                        b.enabled,
                                        egui::Button::new(a.content(t))
                                            .min_size(focus::target(t, egui::Vec2::ZERO)),
                                    )
                                })
                                .inner;
                            crate::a11y::button(&r, b.name);
                            focus::ring_inset(ui, &r, r.rect.shrink(t.sizes.stroke));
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
            let row = egui::vec2(width, row_height);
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
