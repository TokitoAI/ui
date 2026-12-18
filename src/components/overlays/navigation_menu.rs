//! Navigation menus: [`NavigationMenu`], a bar of links and triggers that
//! open panels of links, and [`NavigationOrientation`] for which way it runs.
//!
//! Reach for it for a site's main navigation with grouped destinations. For
//! a list of actions use [`DropdownMenu`](super::DropdownMenu).
use super::engine::floating::Floating;
use super::engine::{
    arrow_points, surface_frame, Align, Arrow, Dismiss, InitialFocus, Open, Placed, Placement,
    Side, Surface,
};
use super::overlay_tokens;
use crate::icons::{self, ph};
use crate::keyboard::{Axis, Roving};
use crate::theme::{weighted_galley, Direction};
use crate::tokens::Tokens;
use egui::{
    accesskit::AriaCurrent, pos2, vec2, Align2, Color32, Context, Id, Key, Layout, Margin,
    Modifiers, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder, Vec2,
};
use std::hash::Hash;

/// Which way a [`NavigationMenu`] runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum NavigationOrientation {
    /// Items side by side, panels below.
    #[default]
    Horizontal,
    /// Items stacked, panels beside.
    Vertical,
}

/// A site navigation bar whose items are links or triggers that open a
/// panel of links (shadcn `NavigationMenu`).
///
/// The disclosure navigation pattern: each trigger is a button that reports
/// `expanded` and what it controls. Enter and Space toggle its panel, Down
/// (Right when vertical, mirrored under RTL) opens it and moves focus into
/// it, Escape closes it and focuses the trigger, and Tab walks the items and
/// into an open panel. Left and Right (Up and Down when vertical, mirrored
/// under RTL), Home and End move between the top-level items. Resting the
/// pointer on a trigger opens its panel after the delay; once one is open
/// the next opens at once, and so does the next within the skip window after
/// a panel closed.
///
/// With [`NavigationMenu::viewport`] (the default) the panels share one
/// surface under the whole bar that resizes to the open panel's content and
/// carries an indicator arrow under the open trigger. Without it each panel
/// is its own popover under its trigger.
///
/// The root is a `Navigation` node holding a `List`; links are `Link` nodes,
/// and the active one reports `aria-current = page`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::NavigationMenu;
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// NavigationMenu::new("main_nav").show(ui, &t, |nav| {
///     nav.trigger("Getting started", |panel| {
///         panel.link("Introduction", Some("Re-usable components."), false);
///         panel.link("Installation", None, false);
///     });
///     nav.link("Docs", true);
/// });
/// # });
/// ```
#[must_use]
pub struct NavigationMenu {
    id: Id,
    orientation: NavigationOrientation,
    viewport: bool,
    delay: Option<f32>,
    skip_delay: Option<f32>,
    content_width: Option<f32>,
    label: String,
}

/// What a [`NavigationMenu`] did this pass.
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub struct NavigationMenuResponse<R> {
    /// What the content closure returned.
    pub inner: R,
    /// The index of the open trigger, counting every top-level item.
    pub open_item: Option<usize>,
}

impl NavigationMenu {
    /// A menu keyed by `id`, which must be stable and unique.
    pub fn new(id: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(id),
            orientation: NavigationOrientation::Horizontal,
            viewport: true,
            delay: None,
            skip_delay: None,
            content_width: None,
            label: "Main".to_owned(),
        }
    }

    /// Set which way the bar runs. [`NavigationOrientation::Horizontal`] by
    /// default.
    pub fn orientation(mut self, orientation: NavigationOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// One shared, resizing panel under the bar (the default), or a popover
    /// per item.
    pub fn viewport(mut self, yes: bool) -> Self {
        self.viewport = yes;
        self
    }

    /// Hover time in seconds before a trigger opens its panel.
    pub fn delay(mut self, secs: f32) -> Self {
        self.delay = Some(secs);
        self
    }

    /// The window in seconds after a panel closes in which the next opens at
    /// once.
    pub fn skip_delay(mut self, secs: f32) -> Self {
        self.skip_delay = Some(secs);
        self
    }

    /// The widest a panel's content grows. The default is the theme's panel
    /// width.
    pub fn content_width(mut self, width: f32) -> Self {
        self.content_width = Some(width);
        self
    }

    /// The accessible name of the `Navigation` landmark.
    pub fn accessible_name(mut self, name: impl Into<String>) -> Self {
        self.label = name.into();
        self
    }

    /// Draw the bar into `ui`. Call every pass.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add: impl FnOnce(&mut NavigationMenuUi<'_>) -> R,
    ) -> NavigationMenuResponse<R> {
        let ctx = ui.ctx().clone();
        let o = overlay_tokens(&ctx);
        let now = ctx.input(|i| i.time);
        let mut state = ctx
            .data(|d| d.get_temp::<State>(self.id))
            .unwrap_or_default();
        let config = Config {
            id: self.id,
            orientation: self.orientation,
            viewport: self.viewport,
            delay: f64::from(self.delay.unwrap_or(o.navigation_delay)),
            skip_delay: f64::from(self.skip_delay.unwrap_or(o.navigation_skip_delay)),
            close_delay: f64::from(o.navigation_delay),
            content_width: self.content_width.unwrap_or(t.sizes.panel_width),
            rtl: crate::theme::direction(&ctx) == Direction::Rtl,
        };
        state.track_pointer(&ctx, &config, now);

        let layout = match (config.orientation, config.rtl) {
            (NavigationOrientation::Horizontal, _) => {
                crate::theme::horizontal(&ctx, egui::Align::Min)
            }
            (NavigationOrientation::Vertical, false) => Layout::top_down(egui::Align::Min),
            (NavigationOrientation::Vertical, true) => Layout::top_down(egui::Align::Max),
        };
        let inner = crate::a11y::group(ui, self.id, Role::Navigation, &self.label, |ui| {
            let list = ui.scope_builder(
                UiBuilder::new()
                    .id_salt("list")
                    .layout(layout)
                    .accessibility_role(Role::List),
                |ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(t.spacing.s1);
                    let mut nav = NavigationMenuUi {
                        ui,
                        t,
                        config: &config,
                        state: &mut state,
                        now,
                        index: 0,
                        items: Vec::new(),
                        panel: None,
                    };
                    let result = add(&mut nav);
                    (result, nav.items, nav.panel)
                },
            );
            (list.inner, list.response.rect)
        });
        let ((result, items, panel), root) = inner.inner;
        state.root = Some(root);
        state.panel = panel;
        state.move_between(&ctx, &config, &items);
        let open_item = state.open;
        ctx.data_mut(|d| d.insert_temp(self.id, state));
        NavigationMenuResponse {
            inner: result,
            open_item,
        }
    }
}

struct Config {
    id: Id,
    orientation: NavigationOrientation,
    viewport: bool,
    delay: f64,
    skip_delay: f64,
    close_delay: f64,
    content_width: f32,
    rtl: bool,
}

/// What a menu remembers between passes.
#[derive(Clone, Default)]
struct State {
    open: Option<usize>,
    /// The item whose panel is fading out.
    linger: Option<usize>,
    /// Counts openings from closed, so the viewport starts at its content's size.
    session: u32,
    closed_at: Option<f64>,
    hover: Option<(usize, f64)>,
    /// The pointer has been over the bar or its panel since it opened.
    engaged: bool,
    left_at: Option<f64>,
    /// A trigger the pointer must leave before hovering opens it again.
    suppress: Option<usize>,
    /// The item the pointer opened; a click on it then keeps it open.
    hover_opened: Option<usize>,
    root: Option<Rect>,
    panel: Option<Rect>,
}

impl State {
    fn set_open(&mut self, next: Option<usize>, now: f64, viewport: bool) {
        let prev = self.open;
        if prev == next {
            return;
        }
        match next {
            None => {
                self.closed_at = Some(now);
                self.linger = prev;
            }
            Some(_) => {
                if prev.is_none() && self.linger.is_none() {
                    self.session += 1;
                }
                self.linger = if viewport { None } else { prev };
            }
        }
        self.open = next;
        self.hover_opened = None;
        self.hover = None;
        self.engaged = false;
        self.left_at = None;
    }

    /// Close an open panel once the pointer has been over the bar or the
    /// panel and then left both for the close delay.
    fn track_pointer(&mut self, ctx: &Context, config: &Config, now: f64) {
        if self.open.is_none() {
            return;
        }
        let region = match (self.root, self.panel) {
            (Some(root), Some(panel)) => Some(root.union(panel)),
            (root, panel) => root.or(panel),
        };
        let inside = region.is_some_and(|region| {
            ctx.input(|i| {
                i.pointer.hover_pos().is_some_and(|p| region.contains(p))
                    || self
                        .panel
                        .is_some_and(|panel| i.pointer.is_moving_towards_rect(&panel))
            })
        });
        if inside {
            self.engaged = true;
            self.left_at = None;
        } else if self.engaged {
            let left = *self.left_at.get_or_insert(now);
            if now - left >= config.close_delay {
                self.set_open(None, now, config.viewport);
            } else {
                ctx.request_repaint_after_secs((config.close_delay - (now - left)) as f32);
            }
        }
    }

    /// Left, Right, Home and End move between the top-level items.
    fn move_between(&self, ctx: &Context, config: &Config, items: &[Id]) {
        let Some(current) = ctx
            .memory(|m| m.focused())
            .and_then(|focused| items.iter().position(|id| *id == focused))
        else {
            return;
        };
        let axis = match config.orientation {
            NavigationOrientation::Horizontal => Axis::Horizontal,
            NavigationOrientation::Vertical => Axis::Vertical,
        };
        if let Some(next) = Roving::new(axis).navigate(ctx, items.len(), current) {
            ctx.memory_mut(|m| m.request_focus(items[next]));
        }
    }
}

/// The top level of a [`NavigationMenu`]: links and triggers, in order.
pub struct NavigationMenuUi<'a> {
    ui: &'a mut Ui,
    t: &'a Tokens,
    config: &'a Config,
    state: &'a mut State,
    now: f64,
    index: usize,
    items: Vec<Id>,
    panel: Option<Rect>,
}

/// The content of one open panel.
pub struct NavigationContentUi<'a> {
    ui: &'a mut Ui,
    t: &'a Tokens,
}

impl NavigationMenuUi<'_> {
    /// A plain link. `active` marks the current page. Returns the link's
    /// response; the caller navigates on `clicked`.
    pub fn link(&mut self, label: &str, active: bool) -> Response {
        self.index += 1;
        let response = paint_item(self.ui, self.t, label, None, active);
        crate::a11y::link(&response, label);
        if active {
            crate::a11y::node(&response, |n| n.set_aria_current(AriaCurrent::Page));
        }
        self.items.push(response.id);
        if response.clicked() && self.state.open.is_some() {
            self.state.set_open(None, self.now, self.config.viewport);
        }
        response
    }

    /// A trigger that opens a panel built by `add`. `add` runs only while
    /// the panel is on screen, and its result is returned then.
    pub fn trigger<R>(
        &mut self,
        label: &str,
        add: impl FnOnce(&mut NavigationContentUi<'_>) -> R,
    ) -> Option<R> {
        let index = self.index;
        self.index += 1;
        let (ctx, t) = (self.ui.ctx().clone(), self.t);
        let open = self.state.open == Some(index);
        let response = paint_item(self.ui, t, label, Some(open), false);
        crate::a11y::describe(&response, Role::Button, label);
        crate::a11y::expanded(&response, open);
        self.items.push(response.id);
        self.interact(&ctx, &response, index);

        let State { open, linger, .. } = *self.state;
        let drawn = if self.config.viewport {
            open.or(linger) == Some(index)
        } else {
            open == Some(index) || linger == Some(index)
        };
        if !drawn {
            return None;
        }
        self.draw_panel(&ctx, &response, label, index, add)
    }

    fn panel_id(&self, index: usize) -> Id {
        if self.config.viewport {
            self.config.id.with("viewport")
        } else {
            self.config.id.with(("panel", index))
        }
    }

    fn interact(&mut self, ctx: &Context, response: &Response, index: usize) {
        let (now, viewport) = (self.now, self.config.viewport);
        let hovered = response.contains_pointer();
        if self.state.suppress == Some(index) && !hovered {
            self.state.suppress = None;
        }
        if self.state.hover_opened == Some(index) && !hovered {
            self.state.hover_opened = None;
        }
        if response.clicked() {
            if self.state.hover_opened == Some(index) {
                self.state.hover_opened = None;
            } else if self.state.open == Some(index) {
                self.state.suppress = Some(index);
                self.state.set_open(None, now, viewport);
            } else {
                self.state.set_open(Some(index), now, viewport);
            }
            return;
        }
        if response.has_focus() {
            let key = open_key(self.config);
            if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                ctx.data_mut(|d| d.insert_temp(keyboard_open_key(self.panel_id(index)), true));
                self.state.set_open(Some(index), now, viewport);
                return;
            }
        }
        if !hovered || self.state.suppress == Some(index) {
            if self.state.hover.is_some_and(|(i, _)| i == index) {
                self.state.hover = None;
            }
            return;
        }
        if self.state.open == Some(index) {
            return;
        }
        let skipping = self
            .state
            .closed_at
            .is_some_and(|closed| now - closed <= self.config.skip_delay);
        let opens_at_once = self.state.open.is_some() || skipping;
        let since = match self.state.hover {
            Some((i, since)) if i == index => since,
            _ => {
                self.state.hover = Some((index, now));
                now
            }
        };
        if opens_at_once || now - since >= self.config.delay {
            self.state.set_open(Some(index), now, viewport);
            self.state.hover_opened = Some(index);
        } else {
            ctx.request_repaint_after_secs((self.config.delay - (now - since)).max(0.0) as f32);
        }
    }

    fn draw_panel<R>(
        &mut self,
        ctx: &Context,
        trigger: &Response,
        label: &str,
        index: usize,
        add: impl FnOnce(&mut NavigationContentUi<'_>) -> R,
    ) -> Option<R> {
        let (t, config) = (self.t, self.config);
        let o = overlay_tokens(ctx);
        let (side, align) = match config.orientation {
            NavigationOrientation::Horizontal => (Side::Bottom, Align::Center),
            NavigationOrientation::Vertical => (Side::End, Align::Start),
        };
        let align = if config.viewport { align } else { Align::Start };
        let arrow = Arrow::new(t, &o);
        let placement = Placement::new(t, side)
            .align(align)
            .side_offset(t.spacing.s1 + crate::focus::reach(t) + arrow.height);
        let mut frame = surface_frame(t, Surface::Popover);
        frame = frame.inner_margin(Margin::same(t.spacing.s2 as i8));
        let id = self.panel_id(index);
        let by_keyboard = ctx
            .data_mut(|d| d.remove_temp::<bool>(keyboard_open_key(id)))
            .unwrap_or(false);
        let anchor = if config.viewport {
            self.state.root.unwrap_or(trigger.rect)
        } else {
            trigger.rect
        };
        let floating = Floating::at(id, ctx, anchor, trigger.layer_id, placement, frame)
            .trigger(Some(trigger.id))
            .role(Role::Group)
            .name(Some(label.to_owned()))
            .dismiss(Dismiss::default().focus_outside(true))
            .initial_focus(if by_keyboard {
                InitialFocus::FirstFocusable
            } else {
                InitialFocus::None
            });
        let mut flag = self.state.open == Some(index);
        let was_open = flag;
        let trigger_rect = trigger.rect;
        let size_key = config.config_key(self.state.session);
        let content_width = config.content_width;
        let viewport = config.viewport;
        let orientation = config.orientation;
        let out = floating.show(ctx, t, &mut Open::Controlled(&mut flag), |ui, placed| {
            indicator(ui, &arrow, placed, trigger_rect, orientation, frame);
            let body = |ui: &mut Ui| add(&mut NavigationContentUi { ui, t });
            // Beside a vertical bar the panel is no wider than the room that side has.
            let content_width = if placed.side.vertical() {
                content_width
            } else {
                content_width
                    .min((placed.available.x - super::engine::frame_inset(&frame).x).max(0.0))
            };
            if viewport {
                sized(ui, t, size_key, content_width, body)
            } else {
                ui.set_max_width(content_width);
                body(ui)
            }
        });
        if was_open {
            crate::a11y::set_controls(ctx, trigger.id, &[id]);
        }
        if out.closed.is_some() && self.state.open == Some(index) {
            if out.closed == Some(super::DismissReason::Escape) {
                self.state.suppress = Some(index);
            }
            self.state.set_open(None, self.now, config.viewport);
        }
        match out.response {
            Some(response) => {
                if self.state.open == Some(index) {
                    self.panel = Some(response.rect);
                }
            }
            None if self.state.open != Some(index) && self.state.linger == Some(index) => {
                self.state.linger = None;
            }
            None => {}
        }
        out.inner
    }
}

impl Config {
    fn config_key(&self, session: u32) -> Id {
        self.id.with(("viewport_size", session))
    }
}

/// The key that opens the focused trigger's panel: Down, or Right (Left
/// under RTL) when the bar is vertical.
fn open_key(config: &Config) -> Key {
    match (config.orientation, config.rtl) {
        (NavigationOrientation::Horizontal, _) => Key::ArrowDown,
        (NavigationOrientation::Vertical, false) => Key::ArrowRight,
        (NavigationOrientation::Vertical, true) => Key::ArrowLeft,
    }
}

/// Lay `body` out at its natural size and let the surface follow that size,
/// easing toward it so a change between two panels resizes the viewport.
fn sized<R>(
    ui: &mut Ui,
    t: &Tokens,
    key: Id,
    max_width: f32,
    body: impl FnOnce(&mut Ui) -> R,
) -> R {
    let ctx = ui.ctx().clone();
    let origin = ui.cursor().min;
    let room = vec2(max_width, ui.available_height());
    let layout = if crate::theme::is_rtl(&ctx) {
        Layout::top_down(egui::Align::Max)
    } else {
        Layout::top_down(egui::Align::Min)
    };
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(origin, room))
            .layout(layout),
    );
    let previous = ctx.data(|d| d.get_temp::<Vec2>(key));
    if let Some(shown) = previous.filter(|_| !crate::motion::reduced(&ctx)) {
        child.set_clip_rect(Rect::from_min_size(origin, shown).intersect(ui.clip_rect()));
    }
    let result = body(&mut child);
    let natural = child.min_rect().size();
    let shown = vec2(
        crate::motion::value(&ctx, key.with("w"), natural.x, t.motion.base),
        crate::motion::value(&ctx, key.with("h"), natural.y, t.motion.base),
    );
    ui.allocate_exact_size(shown, Sense::hover());
    ctx.data_mut(|d| d.insert_temp(key, shown));
    result
}

/// The arrow on the panel's near edge that points at the open trigger.
fn indicator(
    ui: &Ui,
    arrow: &Arrow,
    placed: &Placed,
    trigger: Rect,
    orientation: NavigationOrientation,
    frame: egui::Frame,
) {
    let (lo, hi, at) = match orientation {
        NavigationOrientation::Horizontal => {
            (placed.rect.left(), placed.rect.right(), trigger.center().x)
        }
        NavigationOrientation::Vertical => {
            (placed.rect.top(), placed.rect.bottom(), trigger.center().y)
        }
    };
    let inset = arrow.padding + arrow.width / 2.0;
    if hi - lo < inset * 2.0 {
        return;
    }
    let mut at_trigger = *placed;
    at_trigger.arrow_at = Some(at.clamp(lo + inset, hi - inset));
    let Some([a, b, tip]) = arrow_points(&at_trigger, arrow) else {
        return;
    };
    let painter = ui.painter().clone().with_clip_rect(ui.ctx().content_rect());
    painter.add(egui::epaint::PathShape::convex_polygon(
        vec![a, b, tip],
        frame.fill,
        Stroke::NONE,
    ));
    painter.line_segment([a, tip], frame.stroke);
    painter.line_segment([tip, b], frame.stroke);
}

/// A top-level item: a link, or with `open` a trigger with a chevron.
fn paint_item(ui: &mut Ui, t: &Tokens, label: &str, open: Option<bool>, active: bool) -> Response {
    let rtl = crate::theme::is_rtl(ui.ctx());
    let galley = weighted_galley(
        ui,
        label,
        t.typography.label,
        t.typography.weight_medium,
        Color32::PLACEHOLDER,
    );
    let chevron = t.sizes.icon_xs;
    let width = t.spacing.s4 * 2.0 + galley.size().x + open.map_or(0.0, |_| t.spacing.s1 + chevron);
    let size = crate::focus::target(t, vec2(width, t.sizes.control_md));
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    crate::focus::ring(ui, &response);
    let hover = crate::motion::hover(ui, response.id, response.hovered() || response.has_focus());
    let selected = active || open == Some(true);
    let fill = if response.is_pointer_button_down_on() {
        t.colors.row_selected
    } else if selected {
        t.colors.row_hover.gamma_multiply(t.opacity.row_hover)
    } else {
        t.colors.row_hover.gamma_multiply(hover)
    };
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    }
    let ink = t.colors.foreground;
    let cy = rect.center().y;
    let text_x = if rtl {
        rect.right() - t.spacing.s4 - galley.size().x
    } else {
        rect.left() + t.spacing.s4
    };
    ui.painter().galley(
        pos2(text_x, cy - galley.size().y / 2.0),
        galley.clone(),
        ink,
    );
    if let Some(open) = open {
        let glyph = if open { ph::CARET_UP } else { ph::CARET_DOWN };
        let cx = if rtl {
            text_x - t.spacing.s1 - chevron / 2.0
        } else {
            text_x + galley.size().x + t.spacing.s1 + chevron / 2.0
        };
        ui.painter().text(
            pos2(cx, cy),
            Align2::CENTER_CENTER,
            glyph,
            icons::font(chevron),
            t.colors.muted_foreground,
        );
    }
    response
}

impl NavigationContentUi<'_> {
    /// A link with a title and an optional description, filling the panel's
    /// width. `active` marks the current page.
    pub fn link(&mut self, title: &str, description: Option<&str>, active: bool) -> Response {
        let (ui, t) = (&mut *self.ui, self.t);
        let pad = t.spacing.s2;
        let width = ui.available_width();
        let title_galley = weighted_galley(
            ui,
            title,
            t.typography.label,
            t.typography.weight_medium,
            Color32::PLACEHOLDER,
        );
        let description_galley = description.map(|text| {
            let mut job = egui::text::LayoutJob::single_section(
                text.to_owned(),
                crate::theme::text_format(
                    t.typography.small,
                    Color32::PLACEHOLDER,
                    t.typography.weight_regular,
                ),
            );
            job.wrap.max_width = (width - pad * 2.0).max(1.0);
            job.wrap.max_rows = 2;
            ui.fonts_mut(|f| f.layout_job(job))
        });
        let text_height = title_galley.size().y
            + description_galley
                .as_ref()
                .map_or(0.0, |g| t.spacing.s1 + g.size().y);
        let size = crate::focus::target(t, vec2(width, text_height + pad * 2.0));
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        crate::focus::ring(ui, &response);
        crate::a11y::link(&response, title);
        if active {
            crate::a11y::node(&response, |n| n.set_aria_current(AriaCurrent::Page));
        }
        if let Some(text) = description {
            crate::a11y::node(&response, |n| n.set_description(text));
        }
        let hover =
            crate::motion::hover(ui, response.id, response.hovered() || response.has_focus());
        let fill = if response.is_pointer_button_down_on() {
            t.colors.row_selected
        } else if active {
            t.colors.row_hover.gamma_multiply(t.opacity.row_hover)
        } else {
            t.colors.row_hover.gamma_multiply(hover)
        };
        if fill.a() > 0 {
            ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
        }
        let rtl = crate::theme::is_rtl(ui.ctx());
        let x = |galley: &egui::Galley| {
            if rtl {
                rect.right() - pad - galley.size().x
            } else {
                rect.left() + pad
            }
        };
        let mut y = rect.top() + pad;
        ui.painter().galley(
            pos2(x(&title_galley), y),
            title_galley.clone(),
            t.colors.foreground,
        );
        y += title_galley.size().y + t.spacing.s1;
        if let Some(galley) = description_galley {
            ui.painter().galley(
                pos2(x(&galley), y),
                galley.clone(),
                t.colors.muted_foreground,
            );
        }
        response
    }

    /// The panel's `Ui`, for content that is not a link: a heading, a
    /// featured card, a grid.
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }
}

/// Set for one pass when a panel opens from the keyboard, so its first link
/// takes focus; a panel opened by hover leaves focus on the trigger.
fn keyboard_open_key(panel: Id) -> Id {
    panel.with("tokito_ui.keyboard_open")
}
