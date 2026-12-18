//! A floating surface anchored to a trigger, a rect or a point: popovers,
//! menus, lists, tooltips and hover cards all draw through [`Floating`].
use super::placement::{place, PlaceInput, Placed, Placement};
use super::stack::{self, Dismiss, DismissReason, Entry, InitialFocus, Open};
use super::surface::frame_inset;
use crate::Tokens;
use egui::emath::TSTransform;
use egui::{Area, Context, Frame, Id, LayerId, Order, Rect, Response, Role, Ui, UiKind};

/// One floating surface for one pass. Build it, then call [`Floating::show`].
#[must_use]
pub(crate) struct Floating {
    id: Id,
    anchor: Rect,
    clip: Rect,
    parent_layer: LayerId,
    trigger: Option<Id>,
    toggle: bool,
    placement: Placement,
    kind: UiKind,
    role: Option<Role>,
    name: Option<String>,
    frame: Frame,
    dismiss: Dismiss,
    initial_focus: InitialFocus,
    return_focus: bool,
    modal: bool,
    owns_keys: bool,
    width: Option<f32>,
    min_width: Option<f32>,
    close_reason: DismissReason,
    avoid_ancestors: bool,
}

/// What a [`Floating`] pass did.
#[derive(Debug)]
pub(crate) struct FloatingOutput<R> {
    pub inner: Option<R>,
    pub response: Option<Response>,
    /// Open at the end of this pass.
    pub open: bool,
    /// Opened this pass.
    pub opened: bool,
    pub closed: Option<DismissReason>,
    pub placed: Option<Placed>,
}

impl Floating {
    /// A surface placed against `trigger`, drawn above the trigger's layer.
    /// A click on the trigger toggles it.
    pub fn from_trigger(id: Id, trigger: &Response, placement: Placement, frame: Frame) -> Self {
        let mut f = Self::at(
            id,
            &trigger.ctx,
            trigger.rect,
            trigger.layer_id,
            placement,
            frame,
        );
        f.clip = trigger.interact_rect;
        f.trigger = Some(trigger.id);
        f.toggle = trigger.clicked();
        f
    }

    /// A surface placed against `anchor` (a zero-size rect for a point).
    pub fn at(
        id: Id,
        ctx: &Context,
        anchor: Rect,
        parent_layer: LayerId,
        placement: Placement,
        frame: Frame,
    ) -> Self {
        Self {
            id,
            anchor,
            clip: ctx.content_rect(),
            parent_layer,
            trigger: None,
            toggle: false,
            placement,
            kind: UiKind::Popup,
            role: None,
            name: None,
            frame,
            dismiss: Dismiss::default(),
            initial_focus: InitialFocus::None,
            return_focus: true,
            modal: false,
            owns_keys: true,
            width: None,
            min_width: None,
            close_reason: DismissReason::Programmatic,
            avoid_ancestors: false,
        }
    }

    pub fn trigger(mut self, trigger: Option<Id>) -> Self {
        self.trigger = trigger;
        self
    }
    pub fn toggle(mut self, toggle: bool) -> Self {
        self.toggle = toggle;
        self
    }
    pub fn kind(mut self, kind: UiKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }
    pub fn name(mut self, name: Option<String>) -> Self {
        self.name = name;
        self
    }
    pub fn dismiss(mut self, dismiss: Dismiss) -> Self {
        self.dismiss = dismiss;
        self
    }
    pub fn initial_focus(mut self, focus: InitialFocus) -> Self {
        self.initial_focus = focus;
        self
    }
    pub fn return_focus(mut self, yes: bool) -> Self {
        self.return_focus = yes;
        self
    }
    /// Make everything outside the surface inert while it is open.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }
    /// Whether the surface takes the keyboard ([`super::any_open`]).
    pub fn owns_keys(mut self, yes: bool) -> Self {
        self.owns_keys = yes;
        self
    }
    /// The surface's full width, frame included.
    pub fn width(mut self, width: Option<f32>) -> Self {
        self.width = width;
        self
    }
    pub fn min_width(mut self, width: Option<f32>) -> Self {
        self.min_width = width;
        self
    }
    /// The reason reported when the content calls `ui.close()`.
    pub fn close_reason(mut self, reason: DismissReason) -> Self {
        self.close_reason = reason;
        self
    }
    /// Keep clear of the surfaces this one's parent opened from, so a nested
    /// submenu that flips lies over its parent and no further.
    pub fn avoid_ancestors(mut self, yes: bool) -> Self {
        self.avoid_ancestors = yes;
        self
    }

    /// Draw the surface while it is open or animating out.
    pub fn show<R>(
        self,
        ctx: &Context,
        t: &Tokens,
        open: &mut Open<'_>,
        add: impl FnOnce(&mut Ui, &Placed) -> R,
    ) -> FloatingOutput<R> {
        let id = self.id;
        super::focus::settle_return(ctx, id);
        let was_key = id.with("tokito_ui.was_open");
        let was = ctx.data(|d| d.get_temp::<bool>(was_key).unwrap_or(false));
        let mut closed = None;
        if self.toggle {
            let next = !open.get(ctx, id);
            open.set(ctx, id, next);
            if !next {
                closed = Some(DismissReason::Trigger);
            }
        }
        let mut is_open = open.get(ctx, id);
        let shown_key = id.with("tokito_ui.shown_pass");
        let pass = ctx.cumulative_pass_nr();
        if ctx.data(|d| d.get_temp::<u64>(shown_key)) == Some(pass) {
            // Another trigger already drew this surface this pass.
            return FloatingOutput {
                inner: None,
                response: None,
                open: is_open,
                opened: false,
                closed,
                placed: None,
            };
        }
        ctx.data_mut(|d| d.insert_temp(shown_key, pass));
        let opened = is_open && !was;
        if is_open && !opened && closed.is_none() {
            closed = if self.dismiss.escape && stack::take_escape(ctx, id) {
                Some(DismissReason::Escape)
            } else if self.dismiss.pointer_outside && stack::pressed_outside(ctx, id) {
                Some(DismissReason::PointerOutside)
            } else if self.dismiss.focus_outside && left_focus(ctx, id) {
                Some(DismissReason::FocusOutside)
            } else {
                None
            };
            if closed.is_some() {
                open.set(ctx, id, false);
                is_open = false;
            }
        }

        let progress =
            crate::motion::animate(ctx, id.with("tokito_ui.enter"), is_open, t.motion.fast);
        let order = if self.parent_layer.order > base_order(self.kind) {
            self.parent_layer.order
        } else {
            base_order(self.kind)
        };
        let layer = LayerId::new(order, id);
        let mut out = FloatingOutput {
            inner: None,
            response: None,
            open: is_open,
            opened,
            closed,
            placed: None,
        };
        if is_open || progress > 0.0 {
            out = self.draw(ctx, layer, is_open, opened, progress, out, add);
            if out.closed.is_some() && is_open {
                open.set(ctx, id, false);
                out.open = false;
            }
        }
        if was && !out.open {
            self.finish(ctx, out.closed);
        } else if !out.open {
            ctx.set_transform_layer(layer, TSTransform::IDENTITY);
        }
        ctx.data_mut(|d| d.insert_temp(was_key, out.open));
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn draw<R>(
        &self,
        ctx: &Context,
        layer: LayerId,
        is_open: bool,
        opened: bool,
        progress: f32,
        mut out: FloatingOutput<R>,
        add: impl FnOnce(&mut Ui, &Placed) -> R,
    ) -> FloatingOutput<R> {
        let id = self.id;
        let inset = frame_inset(&self.frame);
        let natural =
            egui::AreaState::load(ctx, id).map_or(egui::Vec2::ZERO, |s| s.size.unwrap_or_default());
        let mut size = natural;
        if let Some(w) = self.width {
            size.x = w;
        }
        if let Some(w) = self.min_width {
            size.x = size.x.max(w);
        }
        let input = PlaceInput::new(
            self.anchor,
            size,
            ctx.content_rect(),
            crate::theme::direction(ctx),
        )
        .clip(self.clip);
        let input = match self
            .avoid_ancestors
            .then(|| stack::beyond_parent(ctx, self.parent_layer))
            .flatten()
        {
            Some(rect) => input.avoid(rect),
            None => input,
        };
        let placed = place(input, &self.placement);
        out.placed = Some(placed);
        if placed.detached && self.placement.hide_when_detached {
            return out;
        }
        if opened {
            super::focus::want_initial(ctx, id, self.initial_focus);
        }
        if self.modal && is_open {
            ctx.memory_mut(|m| m.set_modal_layer(layer));
        }
        let mut area = Area::new(id)
            .kind(self.kind)
            .order(layer.order)
            .fixed_pos(placed.rect.min)
            .constrain(false)
            .interactable(is_open)
            // The engine fades through `crate::motion`; egui's own fade-in
            // would add a second one that ignores reduced motion.
            .fade_in(false);
        if let Some(role) = self.role {
            area = area.role(role);
        }
        if let Some(name) = &self.name {
            area = area.accessible_name(name.clone());
        }
        if let Some(trigger) = self.trigger {
            area = area.accessibility_parent(trigger);
        }
        let content_w = (placed.rect.width() - inset.x).max(0.0);
        let forced = self.width.is_some()
            || self.placement.match_anchor_width != super::placement::MatchWidth::No;
        let vertical = placed.side.vertical();
        // Beside its anchor a surface is no wider than the room on that side,
        // so it never covers the anchor.
        let side_room = if vertical {
            f32::INFINITY
        } else {
            (placed.available.x - inset.x).max(0.0)
        };
        let min_w = self
            .min_width
            .map(|w| (w - inset.x).max(0.0).min(side_room));
        let max_h = (placed.available.y - inset.y).max(0.0);
        let shown = area.show(ctx, |ui| {
            ui.multiply_opacity(progress);
            let inner = self
                .frame
                .show(ui, |ui| {
                    if forced {
                        ui.set_width(content_w);
                    } else if let Some(w) = min_w {
                        ui.set_min_width(w);
                    }
                    if vertical {
                        ui.set_max_height(max_h);
                    }
                    add(ui, &placed)
                })
                .inner;
            super::surface::set_node_bounds(ui.ctx(), ui.unique_id(), ui.min_rect());
            inner
        });
        if layer.order == self.parent_layer.order && self.parent_layer.order != Order::Background {
            ctx.set_sublayer(self.parent_layer, layer);
        }
        if let Some(arrow) = self.placement.arrow {
            super::surface::paint_arrow(&ctx.layer_painter(layer), &self.frame, &placed, &arrow);
        }
        let o = super::super::overlay_tokens(ctx);
        let scale = o.enter_scale + (1.0 - o.enter_scale) * progress;
        let origin = edge_point(&placed);
        let transform = TSTransform::from_translation(origin.to_vec2())
            * TSTransform::from_scaling(scale)
            * TSTransform::from_translation(-origin.to_vec2());
        ctx.set_transform_layer(layer, transform);
        if is_open {
            let parent = stack::owner_of(ctx, self.parent_layer);
            stack::touch(
                ctx,
                Entry {
                    id,
                    layer,
                    parent,
                    rect: shown.response.rect,
                    anchor: self.anchor,
                    owns_keys: self.owns_keys,
                    modal: self.modal,
                    dialog: false,
                    seen: ctx.cumulative_pass_nr(),
                },
            );
            if shown.response.should_close() && out.closed.is_none() {
                out.closed = Some(self.close_reason);
            }
            super::focus::settle_initial(ctx, id, layer);
        }
        out.inner = Some(shown.inner);
        out.response = Some(shown.response);
        out
    }

    /// Leave the stack, close children and hand focus back to the trigger.
    fn finish(&self, ctx: &Context, reason: Option<DismissReason>) {
        let within = stack::focus_within(ctx, self.id).unwrap_or(false);
        close_children(ctx, self.id);
        stack::remove(ctx, self.id);
        let give_back = match reason {
            Some(DismissReason::PointerOutside | DismissReason::FocusOutside) => false,
            Some(_) => true,
            None => within,
        };
        match self.trigger {
            Some(trigger) if self.return_focus && give_back => {
                super::focus::want_return(ctx, self.id, trigger);
            }
            _ => super::focus::forget(ctx, self.id),
        }
    }
}

fn base_order(kind: UiKind) -> Order {
    if kind == UiKind::Tooltip {
        Order::Tooltip
    } else {
        crate::tokens::Layers::OVERLAY
    }
}

/// The middle of the surface edge that faces the anchor: the origin of the
/// enter zoom, so the surface grows out of its trigger.
fn edge_point(placed: &Placed) -> egui::Pos2 {
    let r = placed.rect;
    match placed.side {
        super::placement::Side::Bottom => egui::pos2(r.center().x, r.top()),
        super::placement::Side::Top => egui::pos2(r.center().x, r.bottom()),
        super::placement::Side::Right => egui::pos2(r.left(), r.center().y),
        _ => egui::pos2(r.right(), r.center().y),
    }
}

/// Focus moved from inside `id` to a widget outside it this pass.
fn left_focus(ctx: &Context, id: Id) -> bool {
    let key = id.with("tokito_ui.focus_inside");
    let now = stack::focus_within(ctx, id);
    let before = ctx.data(|d| d.get_temp::<bool>(key).unwrap_or(false));
    if let Some(inside) = now {
        ctx.data_mut(|d| d.insert_temp(key, inside));
    }
    before && now == Some(false)
}

/// Close every uncontrolled overlay opened from `id`.
pub(crate) fn close_children(ctx: &Context, id: Id) {
    let entries = stack::live(ctx);
    for e in stack::family(&entries, id).iter().filter(|e| e.id != id) {
        Open::Uncontrolled { default: false }.set(ctx, e.id, false);
        stack::remove(ctx, e.id);
    }
}
