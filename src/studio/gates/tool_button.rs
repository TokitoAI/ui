//! The CAD tool rail: square toggle buttons that act as one Tab stop.
use crate::lerp_color;
use crate::studio::roving::TabStop;
use crate::tokens::Tokens;
use egui::{Color32, Id, Rect, Response, Sense, Stroke, Ui, Vec2};
use std::hash::Hash;

/// The look of a [`cad_tool_button_with`], after shadcn's Toggle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CadToolVariant {
    /// No border at rest.
    #[default]
    Default,
    /// A border and a card fill at rest. This is the look of
    /// [`cad_tool_button`].
    Outline,
}

/// The size of a [`cad_tool_button_with`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CadToolSize {
    /// A `sizes.control_sm` square.
    Sm,
    /// A `sizes.control_md` square. The default.
    #[default]
    Md,
    /// A `sizes.control_lg` square.
    Lg,
}

/// Options for [`cad_tool_button_with`].
#[must_use]
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct CadToolButtonOptions<'a> {
    name: &'a str,
    shortcut: Option<&'a str>,
    selected: bool,
    variant: CadToolVariant,
    size: CadToolSize,
    disabled: bool,
    /// `false` for a tool that is not its rail's Tab stop.
    tab_stop: bool,
    /// The tooltip opens beside the tool, not below it: the tool is in a
    /// vertical rail, where below is the next tool.
    beside: bool,
}

impl<'a> CadToolButtonOptions<'a> {
    /// `name` is the accessible name and the tooltip ("Wire").
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            shortcut: None,
            selected: false,
            variant: CadToolVariant::Default,
            size: CadToolSize::Md,
            disabled: false,
            tab_stop: true,
            beside: false,
        }
    }
    /// The key that picks this tool, such as "W". It shows in the tooltip and
    /// is announced as the button's keyboard shortcut. The app binds the key.
    pub fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }
    /// The tool is active: a toggled (pressed) button.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// The button's look at rest; see [`CadToolVariant`].
    pub fn variant(mut self, variant: CadToolVariant) -> Self {
        self.variant = variant;
        self
    }
    /// The button's square size; see [`CadToolSize`].
    pub fn size(mut self, size: CadToolSize) -> Self {
        self.size = size;
        self
    }
    /// A disabled button is dimmed, has no hover and no click, and is reported
    /// disabled to assistive tech.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

fn side_of(t: &Tokens, size: CadToolSize) -> f32 {
    match size {
        CadToolSize::Sm => t.sizes.control_sm,
        CadToolSize::Md => t.sizes.control_md,
        CadToolSize::Lg => t.sizes.control_lg,
    }
}

/// A square, toggleable CAD-tool-rail button.
///
/// Used for the left-side tool rail in a schematic / PCB editor (select,
/// wire, label, bus, etc.). `side` is the width and height; `selected` paints
/// the active state (accent border + soft accent fill); `tooltip` shows on
/// hover and is the button's accessible name.
///
/// `paint_icon` is invoked with the button's `Painter`, the inner `Rect`, and
/// the current ink colour, the caller decides what symbol to draw (Phosphor
/// glyph, hand-drawn schematic strokes, an image, whatever). For the common
/// Phosphor case, use [`paint_phosphor_glyph`](crate::components::paint_phosphor_glyph) as the closure.
///
/// Hover eases an underlay fill in; the ink is `primary` when selected,
/// `subtle_foreground` at rest and eased to `foreground` on hover.
///
/// ```
/// # use tokito_ui::{components::paint_phosphor_glyph, icons::ph, studio::cad_tool_button, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut wire_tool = false;
/// if cad_tool_button(ui, &t, 34.0, wire_tool, "Wire", paint_phosphor_glyph(ph::PEN_NIB)).clicked() {
///     wire_tool = true;
/// }
/// # let _ = wire_tool;
/// # });
/// ```
///
/// # Keyboard
///
/// The button takes Tab focus, draws the focus ring and shows its tooltip on
/// keyboard focus. A focused button is pressed with Enter or Space. To group
/// tools into one Tab stop, use [`cad_tool_rail`].
///
/// # Accessibility
///
/// A [`egui::Role::Button`] named by `tooltip` (the `tool` label of
/// [`StudioLabels`](crate::studio::StudioLabels) when it is empty), with a
/// toggled state that follows `selected`.
pub fn cad_tool_button<F>(
    ui: &mut Ui,
    t: &Tokens,
    side: f32,
    selected: bool,
    tooltip: &str,
    paint_icon: F,
) -> Response
where
    F: FnOnce(&egui::Painter, Rect, Color32),
{
    let id = ui.next_auto_id();
    let tool = crate::studio::labels::StudioLabels::get(ui.ctx())
        .tool
        .clone();
    let name = if tooltip.is_empty() { &tool } else { tooltip };
    paint(
        ui,
        t,
        id,
        side,
        CadToolButtonOptions::new(name)
            .selected(selected)
            .variant(CadToolVariant::Outline),
        paint_icon,
    )
}

/// [`cad_tool_button`] with a variant, a size, a shortcut and a disabled state.
///
/// The button is `Role::Button` named by `name`, toggled when selected, with
/// its shortcut announced. The tooltip shows on hover and on keyboard focus.
/// Enter and Space press it (WAI-ARIA Button pattern). In a
/// [`cad_tool_rail`] the buttons are one Tab stop with the arrow keys moving
/// between them.
///
/// ```
/// # use tokito_ui::{components::paint_phosphor_glyph, icons::ph, studio::*};
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let r = cad_tool_button_with(
///     ui, &t, "wire",
///     CadToolButtonOptions::new("Wire").shortcut("W").selected(true),
///     paint_phosphor_glyph(ph::PEN_NIB),
/// );
/// assert!(!r.clicked());
/// # });
/// ```
pub fn cad_tool_button_with<F>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    opts: CadToolButtonOptions<'_>,
    paint_icon: F,
) -> Response
where
    F: FnOnce(&egui::Painter, Rect, Color32),
{
    let id = ui.make_persistent_id(id_salt);
    paint(ui, t, id, side_of(t, opts.size), opts, paint_icon)
}

fn paint<F>(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    side: f32,
    opts: CadToolButtonOptions<'_>,
    paint_icon: F,
) -> Response
where
    F: FnOnce(&egui::Painter, Rect, Color32),
{
    let (rect, _) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::hover());
    let sense = if opts.disabled {
        Sense::hover()
    } else if opts.tab_stop {
        Sense::click()
    } else {
        // Not the rail's Tab stop: reached with the arrow keys.
        Sense::CLICK
    };
    let response = ui.interact(rect, id, sense);
    crate::focus::ring(ui, &response);
    response.widget_info(|| crate::a11y::labelled(egui::Role::Button, !opts.disabled, opts.name));
    crate::a11y::checked(&response, opts.selected);
    if let Some(key) = opts.shortcut {
        let key = key.to_owned();
        crate::a11y::node(&response, move |n| n.set_keyboard_shortcut(key));
    }

    let factor = crate::motion::hover(ui, response.id, response.hovered() && !opts.disabled);
    let painter = ui.painter();
    let outline = opts.variant == CadToolVariant::Outline;
    let (fill, stroke) = if opts.selected {
        let stroke = Stroke::new(t.sizes.stroke_active, t.colors.primary);
        let fill = lerp_color(t.colors.primary_soft, t.colors.row_selected, factor);
        (fill, stroke)
    } else if outline {
        let fill = lerp_color(t.colors.card, t.colors.card_hover, factor);
        let stroke_color = lerp_color(t.colors.border, t.colors.border_strong, factor);
        (fill, Stroke::new(t.sizes.stroke, stroke_color))
    } else {
        let fill = lerp_color(Color32::TRANSPARENT, t.colors.card_hover, factor);
        (fill, Stroke::NONE)
    };

    painter.rect_filled(rect, t.radius.rounding_sm(), fill);
    if stroke != Stroke::NONE {
        painter.rect_stroke(
            rect,
            t.radius.rounding_sm(),
            stroke,
            egui::StrokeKind::Inside,
        );
    }

    let ink = if opts.selected {
        t.colors.primary
    } else {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, factor)
    };
    let ink = if opts.disabled {
        ink.gamma_multiply(t.opacity.disabled)
    } else {
        ink
    };
    paint_icon(painter, rect, ink);

    let tip = match opts.shortcut {
        Some(key) => format!("{} ({key})", opts.name),
        None => opts.name.to_owned(),
    };
    let focused = response.has_focus() && crate::focus::is_focus_visible(ui, &response);
    if opts.beside {
        let show =
            focused || (response.enabled() && egui::Tooltip::should_show_tooltip(&response, false));
        side_tooltip(ui, &response, show, &tip);
        response
    } else if focused {
        response.show_tooltip_text(&tip);
        response
    } else {
        response.on_hover_text(tip)
    }
}

/// A tooltip at the end side of a tool in a vertical rail, so it never covers
/// the next tool below.
fn side_tooltip(ui: &Ui, response: &Response, show: bool, tip: &str) {
    let (side, other) = if crate::theme::is_rtl(ui.ctx()) {
        (egui::RectAlign::LEFT, egui::RectAlign::RIGHT)
    } else {
        (egui::RectAlign::RIGHT, egui::RectAlign::LEFT)
    };
    let alternatives = [other];
    egui::Popup::from_response(response)
        .kind(egui::PopupKind::Tooltip)
        .align(side)
        .align_alternatives(&alternatives)
        .gap(crate::theme::tokens(ui.ctx()).spacing.s1)
        .width(ui.style().spacing.tooltip_width)
        .sense(egui::Sense::hover())
        .open(show)
        .show(|ui| {
            ui.style_mut().interaction.selectable_labels = false;
            ui.label(tip)
        });
}

/// The tools of a [`cad_tool_rail`].
pub struct CadToolRail<'u> {
    ui: &'u mut Ui,
    t: &'u Tokens,
    id: Id,
    items: Vec<(Id, String, bool, bool)>,
    vertical: bool,
}

impl CadToolRail<'_> {
    /// Add the next tool button.
    pub fn button<F>(&mut self, opts: CadToolButtonOptions<'_>, paint_icon: F) -> Response
    where
        F: FnOnce(&egui::Painter, Rect, Color32),
    {
        let id = self.id.with(self.items.len());
        let name = opts.name.to_owned();
        let (enabled, selected) = (!opts.disabled, opts.selected);
        let widget = self.ui.make_persistent_id(id);
        let mut opts = opts;
        opts.tab_stop = TabStop::new(self.id).is_stop(self.ui.ctx(), widget);
        opts.beside = self.vertical;
        let r = cad_tool_button_with(self.ui, self.t, id, opts, paint_icon);
        self.items.push((r.id, name, enabled, selected));
        r
    }
    /// The rail's `Ui`, for a divider or gap between tools.
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }
}

/// A group of tool buttons that is one Tab stop: the arrow keys along the
/// rail's axis move focus between tools, Home and End jump to either end, and
/// Enter or Space presses the focused one (WAI-ARIA Toolbar pattern). The rail
/// is a named `Role::Toolbar`. `axis` is the way the tools lie and the arrow
/// keys that move between them: [`Axis::Vertical`](crate::keyboard::Axis) lays
/// them top to bottom; any other value lays them along the line of text.
///
/// ```
/// # use tokito_ui::{components::paint_phosphor_glyph, icons::ph, keyboard::Axis, studio::*};
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// cad_tool_rail(ui, &t, "tools", "Schematic tools", Axis::Vertical, |rail| {
///     let _ = rail.button(
///         CadToolButtonOptions::new("Select").shortcut("V").selected(true),
///         paint_phosphor_glyph(ph::CURSOR),
///     );
///     let _ = rail.button(
///         CadToolButtonOptions::new("Wire").shortcut("W"),
///         paint_phosphor_glyph(ph::PEN_NIB),
///     );
/// });
/// # });
/// ```
pub fn cad_tool_rail<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    label: &str,
    axis: crate::keyboard::Axis,
    add: impl FnOnce(&mut CadToolRail<'_>) -> R,
) -> R {
    let vertical = axis == crate::keyboard::Axis::Vertical;
    let id = ui.make_persistent_id(id_salt);
    let mut out = None;
    let layout = if vertical {
        egui::Layout::top_down(egui::Align::Min)
    } else {
        crate::theme::horizontal(ui.ctx(), egui::Align::Min)
    };
    ui.with_layout(layout, |ui| {
        crate::a11y::group(ui, id, egui::Role::Toolbar, label, |ui| {
            crate::a11y::node_by_id(ui.ctx(), ui.unique_id(), |n| {
                n.set_orientation(if vertical {
                    egui::accesskit::Orientation::Vertical
                } else {
                    egui::accesskit::Orientation::Horizontal
                });
            });
            let mut rail = CadToolRail {
                ui,
                t,
                id,
                items: Vec::new(),
                vertical,
            };
            out = Some(add(&mut rail));
            let items = std::mem::take(&mut rail.items);
            let list: Vec<(Id, &str, bool)> = items
                .iter()
                .map(|(i, n, e, _)| (*i, n.as_str(), *e))
                .collect();
            let selected = items.iter().position(|i| i.3).unwrap_or(0);
            TabStop::new(id).finish(ui.ctx(), &list, selected, axis, false);
        });
    });
    out.expect("the rail closure always runs")
}
