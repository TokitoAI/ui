//! Drawer: a modal panel from a screen edge that you drag between snap points.
use super::dialog::{body_and_footer, header, Body, CloseSlot, DialogLabels, FooterAlign};
use super::engine::modal::{ModalPlacement, ModalSurface};
use super::engine::{surface_frame, Dismiss, DismissReason, InitialFocus, Open, Surface};
use super::overlay_tokens;
use super::sheet::SheetSide;
use crate::tokens::Tokens;
use egui::accesskit::Role as AkRole;
use egui::{
    pos2, vec2, Color32, Context, CornerRadius, Id, Key, Margin, Mesh, Modifiers, Rect, Sense,
    Shape, Ui, Vec2,
};
use std::cell::Cell;
use std::hash::Hash;

/// What a [`Drawer::show`] pass did.
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub struct DrawerResponse<R> {
    /// The drawer's rectangle, without the backdrop.
    pub rect: Option<egui::Rect>,
    /// The body's return value while the drawer is on screen.
    pub inner: Option<R>,
    /// The index of the snap point the drawer rests at, while it is open.
    pub snap: Option<usize>,
    /// The drawer opened in this pass.
    pub opened: bool,
    /// Why the drawer closed in this pass, if it did. A drag or fling past
    /// the dismiss threshold reports [`DismissReason::Programmatic`].
    pub closed: Option<DismissReason>,
}

#[derive(Clone, Copy, Debug, Default)]
struct State {
    snap: usize,
    /// The extent while the handle is held.
    drag: Option<f32>,
    seen: u64,
}

fn state_key(id: Id) -> Id {
    id.with("tokito_ui.drawer_state")
}

/// A modal panel from a screen edge with a drag handle, in the manner of
/// vaul (shadcn's Drawer).
///
/// Drag the handle to resize the drawer. On release it settles on the
/// nearest of its [`snap_points`](Drawer::snap_points). A drag past
/// [`OverlayTokens::drawer_dismiss_fraction`](super::OverlayTokens) of the
/// lowest point, or a fling faster than
/// [`OverlayTokens::drawer_fling_velocity`](super::OverlayTokens), dismisses it
/// (a [`dismissible`](Drawer::dismissible) drawer only). Without a handle the drawer
/// stays at its largest snap point.
///
/// The handle is a focusable `Slider` named by [`DialogLabels::resize_drawer`]
/// ("Resize drawer"). The arrow keys
/// along the drawer's axis move between snap points (the arrow that points
/// into the screen grows the drawer), Home goes to the smallest and End to the
/// largest. The surface behaves as a modal [`Dialog`](super::Dialog) otherwise:
/// role `Dialog` with `modal`, inert background, Tab trapped, Escape and the
/// backdrop dismiss, focus returns to the trigger. Snapping is instant with
/// reduced motion.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// use tokito_ui::components::Drawer;
/// let t = tokito_ui::Tokens::dark();
/// let mut open = true;
/// let out = Drawer::new("details")
///     .title("Details")
///     .snap_points(&[0.4, 1.0])
///     .open(&mut open)
///     .show(ctx, &t, |ui| {
///         ui.label("Body");
///     });
/// assert_eq!(out.snap, Some(0));
/// # });
/// ```
#[must_use]
pub struct Drawer<'a> {
    id: Id,
    direction: SheetSide,
    title: Option<String>,
    description: Option<String>,
    handle: Option<bool>,
    snap_points: &'a [f32],
    initial_snap: usize,
    dismissible: bool,
    open: Option<&'a mut bool>,
    default_open: bool,
    labels: DialogLabels,
}

impl<'a> Drawer<'a> {
    /// A drawer keyed by `id` (stable and unique), rising from the bottom.
    pub fn new(id: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(id),
            direction: SheetSide::Bottom,
            title: None,
            description: None,
            handle: None,
            snap_points: &[1.0],
            initial_snap: 0,
            dismissible: true,
            open: None,
            default_open: false,
            labels: DialogLabels::default(),
        }
    }

    /// The words the drawer announces. Defaults to English.
    pub fn labels(mut self, labels: DialogLabels) -> Self {
        self.labels = labels;
        self
    }

    /// The edge the drawer comes from. Defaults to [`SheetSide::Bottom`].
    pub fn direction(mut self, side: SheetSide) -> Self {
        self.direction = side;
        self
    }

    /// The title, also the drawer's accessible name.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A line of supporting text under the title; the drawer's accessible
    /// description.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// Show the drag handle. Defaults to true. Without it the drawer cannot
    /// be resized and rests at its largest snap point.
    pub fn handle(mut self, show: bool) -> Self {
        self.handle = Some(show);
        self
    }

    /// The extents the drawer rests at, as fractions in `0..=1` of the
    /// largest extent a drawer may take
    /// ([`OverlayTokens::sheet_max_fraction`](super::OverlayTokens) of the
    /// window). Any order; the default is `[1.0]`.
    pub fn snap_points(mut self, points: &'a [f32]) -> Self {
        self.snap_points = points;
        self
    }

    /// The snap point (an index into the ascending points) a drawer starts
    /// at each time it opens. Defaults to 0, the smallest.
    pub fn initial_snap(mut self, index: usize) -> Self {
        self.initial_snap = index;
        self
    }

    /// Whether a drag or fling past the threshold, Escape or a backdrop press
    /// dismisses the drawer. Defaults to true.
    pub fn dismissible(mut self, yes: bool) -> Self {
        self.dismissible = yes;
        self
    }

    /// The caller's open flag. The drawer writes `false` when it closes.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Let the drawer keep its own open state, starting as `open`. Ignored
    /// when [`open`](Self::open) is set.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Draw the drawer while it is open or animating out. Call it at the top
    /// level of a frame, not inside a panel.
    pub fn show<R>(
        self,
        ctx: &Context,
        t: &Tokens,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> DrawerResponse<R> {
        let o = overlay_tokens(ctx);
        let screen = ctx.content_rect();
        let side = self.direction.physical(ctx);
        let vertical = matches!(side, super::engine::Side::Top | super::engine::Side::Bottom);
        let axis = if vertical {
            screen.height()
        } else {
            screen.width()
        };
        let largest = axis * o.sheet_max_fraction;
        let mut points: Vec<f32> = self.snap_points.iter().map(|p| p.clamp(0.0, 1.0)).collect();
        if points.is_empty() {
            points.push(1.0);
        }
        points.sort_by(f32::total_cmp);
        points.dedup();
        let sizes: Vec<f32> = points.iter().map(|p| p * largest).collect();
        let last = sizes.len() - 1;
        let handle = self.handle.unwrap_or(true);

        let pass = ctx.cumulative_pass_nr();
        let mut st = ctx
            .data(|d| d.get_temp::<State>(state_key(self.id)))
            .filter(|s| pass.saturating_sub(s.seen) <= 2)
            .unwrap_or(State {
                snap: self.initial_snap.min(last),
                drag: None,
                seen: pass,
            });
        if !handle {
            st.snap = last;
        }
        st.snap = st.snap.min(last);
        let anim = self.id.with("tokito_ui.drawer_extent");
        let extent = match st.drag {
            Some(drag) => {
                ctx.animate_value_with_time(anim, drag, 0.0);
                drag
            }
            None => crate::motion::value(ctx, anim, sizes[st.snap], t.motion.base),
        }
        .max(t.spacing.s4);

        let mut frame = surface_frame(t, Surface::Sheet);
        let round = t.radius.rounding_lg();
        frame.corner_radius = match side {
            super::engine::Side::Bottom => CornerRadius {
                nw: round.nw,
                ne: round.ne,
                sw: 0,
                se: 0,
            },
            super::engine::Side::Top => CornerRadius {
                nw: 0,
                ne: 0,
                sw: round.sw,
                se: round.se,
            },
            _ => CornerRadius::ZERO,
        };
        let narrow = false;
        let surface_fill = frame.fill;
        let Self {
            id,
            title,
            description,
            dismissible,
            open,
            default_open,
            labels,
            ..
        } = self;
        let name = title.clone().unwrap_or_else(|| labels.drawer.clone());
        let mut open_state = match open {
            Some(flag) => Open::Controlled(flag),
            None => Open::Uncontrolled {
                default: default_open,
            },
        };
        let next = Cell::new(st);
        let output =
            ModalSurface::new(id, name, frame, ModalPlacement::Edge { side, size: extent })
                .closable(dismissible)
                .dismiss(Dismiss::default())
                .initial_focus(InitialFocus::FirstFocusable)
                .close_reason(DismissReason::Programmatic)
                .show(ctx, t, &mut open_state, |ui| {
                    let node = ui.unique_id();
                    let margin = t.spacing.s5;
                    let content = ui.max_rect();
                    if handle {
                        let mut st = next.get();
                        st = drag_handle(
                            ui,
                            t,
                            &o,
                            side,
                            content,
                            margin,
                            &sizes,
                            st,
                            dismissible,
                            extent,
                            &labels.resize_drawer,
                        );
                        next.set(st);
                    }
                    let head = (title.is_some()).then(|| {
                        header(
                            ui,
                            t,
                            title.as_deref().unwrap_or(""),
                            description.as_deref(),
                            CloseSlot::Absent,
                        )
                    });
                    if let Some(d) = head.and_then(|h| h.description) {
                        crate::a11y::set_described_by(ui.ctx(), node, d);
                    }
                    let spec = Body {
                        id,
                        height: content.height(),
                        fill: true,
                        narrow,
                        inset: Margin::ZERO,
                        footer_align: FooterAlign::End,
                    };
                    let fill = surface_fill;
                    body_and_footer(
                        ui,
                        t,
                        &spec,
                        |ui| {
                            let out = add(ui);
                            fade_clipped_edges(ui, t, fill);
                            out
                        },
                        None,
                    )
                });
        let mut st = next.get();
        let open_now = output.open;
        st.seen = pass;
        if open_now {
            ctx.data_mut(|d| d.insert_temp(state_key(id), st));
        } else {
            ctx.data_mut(|d| d.remove_temp::<State>(state_key(id)));
        }
        DrawerResponse {
            rect: output.rect,
            inner: output.inner,
            snap: open_now.then_some(st.snap),
            opened: output.opened,
            closed: output.closed,
        }
    }
}

/// Fades the body into the surface where it runs on past the edge of its
/// viewport, so a half-clipped line of text at a snap point does not show as
/// dust. It paints only on an edge that hides content.
fn fade_clipped_edges(ui: &Ui, t: &Tokens, fill: Color32) {
    let view = ui.clip_rect();
    let content = ui.min_rect();
    let depth = t.spacing.s3;
    let clear = fill.gamma_multiply(0.0);
    let fade = |near: f32, far: f32| {
        let mut mesh = Mesh::default();
        for (y, colour) in [(near, fill), (far, clear)] {
            mesh.colored_vertex(pos2(view.left(), y), colour);
            mesh.colored_vertex(pos2(view.right(), y), colour);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 2, 3);
        ui.painter().add(Shape::mesh(mesh));
    };
    if content.bottom() > view.bottom() + 0.5 {
        fade(view.bottom(), view.bottom() - depth);
    }
    if content.top() < view.top() - 0.5 {
        fade(view.top(), view.top() + depth);
    }
}

/// Draw the handle in the frame's margin on the drawer's inner edge, apply
/// a drag, a release or a key to `st`, and return the new state.
#[allow(clippy::too_many_arguments)]
fn drag_handle(
    ui: &mut Ui,
    t: &Tokens,
    o: &super::OverlayTokens,
    side: super::engine::Side,
    content: Rect,
    margin: f32,
    sizes: &[f32],
    mut st: State,
    dismissible: bool,
    extent: f32,
    label: &str,
) -> State {
    use super::engine::Side;
    let strip = match side {
        Side::Bottom => Rect::from_min_max(
            egui::pos2(content.left() - margin, content.top() - margin),
            egui::pos2(content.right() + margin, content.top()),
        ),
        Side::Top => Rect::from_min_max(
            egui::pos2(content.left() - margin, content.bottom()),
            egui::pos2(content.right() + margin, content.bottom() + margin),
        ),
        Side::Right => Rect::from_min_max(
            egui::pos2(content.left() - margin, content.top() - margin),
            egui::pos2(content.left(), content.bottom() + margin),
        ),
        _ => Rect::from_min_max(
            egui::pos2(content.right(), content.top() - margin),
            egui::pos2(content.right() + margin, content.bottom() + margin),
        ),
    };
    let handle_id = ui.scope_id().with("tokito_ui.drawer_handle");
    let response = ui.interact(strip, handle_id, Sense::click_and_drag());
    let last = sizes.len() - 1;
    let largest = sizes[last];
    // Positive means towards the edge the drawer came from.
    let toward_edge = |v: Vec2| match side {
        Side::Bottom => v.y,
        Side::Top => -v.y,
        Side::Right => v.x,
        _ => -v.x,
    };
    if response.dragged() {
        let grow = -toward_edge(response.drag_delta());
        st.drag = Some((st.drag.unwrap_or(extent) + grow).clamp(0.0, largest));
    }
    if response.drag_stopped() {
        let released = st.drag.take().unwrap_or(extent);
        let velocity = toward_edge(ui.input(|i| i.pointer.velocity()));
        let past = released < sizes[0] * (1.0 - o.drawer_dismiss_fraction);
        if dismissible && (velocity > o.drawer_fling_velocity || past) {
            st.snap = nearest(sizes, released);
            ui.close();
        } else if velocity > o.drawer_fling_velocity {
            st.snap = nearest(sizes, released).saturating_sub(1);
        } else if velocity < -o.drawer_fling_velocity {
            st.snap = (nearest(sizes, released) + 1).min(last);
        } else {
            st.snap = nearest(sizes, released);
        }
    }
    if response.has_focus() && st.drag.is_none() {
        let (grow, shrink) = match side {
            Side::Bottom => (Key::ArrowUp, Key::ArrowDown),
            Side::Top => (Key::ArrowDown, Key::ArrowUp),
            Side::Right => (Key::ArrowLeft, Key::ArrowRight),
            _ => (Key::ArrowRight, Key::ArrowLeft),
        };
        ui.input_mut(|i| {
            if i.consume_key(Modifiers::NONE, grow) {
                st.snap = (st.snap + 1).min(last);
            } else if i.consume_key(Modifiers::NONE, shrink) {
                st.snap = st.snap.saturating_sub(1);
            } else if i.consume_key(Modifiers::NONE, Key::Home) {
                st.snap = 0;
            } else if i.consume_key(Modifiers::NONE, Key::End) {
                st.snap = last;
            }
        });
    }
    let bar = if matches!(side, Side::Top | Side::Bottom) {
        o.drawer_handle
    } else {
        vec2(o.drawer_handle.y, o.drawer_handle.x)
    };
    // Centre the bar and its ring together in the frame margin, leaving
    // padding on both the outer edge and the body side.
    let bar = Rect::from_center_size(strip.center(), bar);
    let ink = if response.hovered() || response.dragged() {
        t.colors.subtle_foreground
    } else {
        t.colors.border_strong
    };
    ui.painter().rect_filled(
        bar,
        CornerRadius::same((bar.width().min(bar.height()) / 2.0) as u8),
        ink,
    );
    crate::focus::ring_inset(ui, &response, bar.expand(crate::focus::reach(t)));
    if response.hovered() || response.dragged() {
        let icon = if matches!(side, Side::Top | Side::Bottom) {
            egui::CursorIcon::ResizeVertical
        } else {
            egui::CursorIcon::ResizeHorizontal
        };
        ui.ctx().set_cursor_icon(icon);
    }
    let snap = st.snap;
    let count = sizes.len();
    crate::a11y::node(&response, |n| {
        n.set_role(AkRole::Slider);
        n.set_label(label);
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(count.saturating_sub(1) as f64);
        n.set_numeric_value_step(1.0);
        n.set_numeric_value(snap as f64);
    });
    st
}

fn nearest(sizes: &[f32], extent: f32) -> usize {
    sizes
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1 - extent).abs().total_cmp(&(b.1 - extent).abs()))
        .map_or(0, |(i, _)| i)
}
