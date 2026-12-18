//! A modal surface over a dimmed backdrop: dialogs, alert dialogs, sheets and
//! drawers all draw through [`ModalSurface`].
use super::placement::Side;
use super::stack::{self, Dismiss, DismissReason, Entry, InitialFocus, Open};
use super::surface::frame_inset;
use crate::Tokens;
use egui::{Align2, Area, Context, Frame, Id, LayerId, Rect, Role, Ui, UiKind, Vec2};

/// Where a modal keeps the overlay it opened from.
fn parent_key(id: Id) -> Id {
    id.with("tokito_ui.parent")
}

fn modal_seen_id() -> Id {
    Id::unique("tokito_ui_modal_seen_pass")
}

/// Whether any modal overlay (a dialog, alert dialog, sheet or drawer) was
/// on screen in the previous frame. A global shortcut asks this before
/// acting, so it never fires underneath a dialog it does not know about.
/// Call it before this frame's modals are drawn.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// if !tokito_ui::components::overlays::any_modal_open(ctx) {
///     // Handle the workspace shortcut.
/// }
/// # });
/// ```
#[must_use]
pub fn any_modal_open(ctx: &Context) -> bool {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(modal_seen_id()))
        .is_some_and(|seen| now.saturating_sub(seen) <= 2)
}

pub(crate) fn mark_modal_seen(ctx: &Context) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(modal_seen_id(), pass));
}

/// Where a modal surface sits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ModalPlacement {
    /// Centred, `width` wide (frame included).
    Center { width: f32 },
    /// Centred across, `width` wide (frame included), with its top edge
    /// `top_fraction` of the screen height down, so the top stays put as the
    /// content grows and shrinks. The top rises when the screen is too short
    /// to centre `tallest`, the most height the content takes (frame included).
    Top {
        width: f32,
        top_fraction: f32,
        tallest: f32,
    },
    /// Against one screen edge, `size` deep (frame included), the full
    /// length of that edge. Slides in from the edge.
    Edge { side: Side, size: f32 },
}

/// One modal surface for one pass. Build it, then call [`ModalSurface::show`].
#[must_use]
pub(crate) struct ModalSurface {
    id: Id,
    role: Role,
    name: String,
    frame: Frame,
    placement: ModalPlacement,
    closable: bool,
    dismiss: Dismiss,
    initial_focus: InitialFocus,
    close_reason: DismissReason,
}

/// What a [`ModalSurface`] pass did.
#[derive(Debug)]
pub(crate) struct ModalOutput<R> {
    pub inner: Option<R>,
    /// The surface rect, without the backdrop.
    pub rect: Option<Rect>,
    pub open: bool,
    pub opened: bool,
    pub closed: Option<DismissReason>,
}

impl ModalSurface {
    pub fn new(id: Id, name: impl Into<String>, frame: Frame, placement: ModalPlacement) -> Self {
        Self {
            id,
            role: Role::Dialog,
            name: name.into(),
            frame,
            placement,
            closable: true,
            dismiss: Dismiss::default(),
            initial_focus: InitialFocus::FirstFocusable,
            close_reason: DismissReason::Programmatic,
        }
    }

    pub fn role(mut self, role: Role) -> Self {
        self.role = role;
        self
    }
    /// With `closable` false nothing the user does closes the surface:
    /// Escape is still consumed, a backdrop press does nothing and
    /// `ui.close()` is ignored. Only the caller clears the open state.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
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
    /// The reason reported when the content calls `ui.close()`.
    pub fn close_reason(mut self, reason: DismissReason) -> Self {
        self.close_reason = reason;
        self
    }

    /// Dialogs fade over `motion.base`; sheets and drawers travel the
    /// whole screen edge, so they slide over `motion.slow`.
    fn duration(&self, t: &Tokens) -> f32 {
        match self.placement {
            ModalPlacement::Center { .. } | ModalPlacement::Top { .. } => t.motion.base,
            ModalPlacement::Edge { .. } => t.motion.slow,
        }
    }

    /// Draw the surface while it is open or animating out.
    pub fn show<R>(
        self,
        ctx: &Context,
        t: &Tokens,
        open: &mut Open<'_>,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> ModalOutput<R> {
        let id = self.id;
        super::focus::settle_return(ctx, id);
        let was_key = id.with("tokito_ui.was_open");
        let return_key = id.with("tokito_ui.return_focus");
        let parent_key = parent_key(id);
        let was = ctx.data(|d| d.get_temp::<bool>(was_key).unwrap_or(false));
        let mut is_open = open.get(ctx, id);
        let opened = is_open && !was;
        let mut closed = None;
        if opened {
            let previous = ctx.memory(|m| m.focused());
            let parent = stack::opener(ctx);
            ctx.data_mut(|d| {
                d.insert_temp(return_key, previous);
                d.insert_temp(parent_key, parent);
            });
            super::focus::want_initial(ctx, id, self.initial_focus);
        } else if is_open {
            let escape = self.dismiss.escape && stack::take_escape(ctx, id);
            let outside = self.dismiss.pointer_outside && stack::pressed_outside(ctx, id);
            if self.closable {
                closed = if escape {
                    Some(DismissReason::Escape)
                } else if outside {
                    Some(DismissReason::PointerOutside)
                } else {
                    None
                };
            }
        }
        if closed.is_some() {
            open.set(ctx, id, false);
            is_open = false;
        }
        let progress =
            crate::motion::animate(ctx, id.with("tokito_ui.enter"), is_open, self.duration(t));
        let mut out = ModalOutput {
            inner: None,
            rect: None,
            open: is_open,
            opened,
            closed,
        };
        if is_open || progress > 0.0 {
            self.draw(ctx, t, is_open, progress, &mut out, add);
            if out.closed.is_some() && is_open {
                open.set(ctx, id, false);
                out.open = false;
            }
        }
        if was && !out.open {
            super::floating::close_children(ctx, id);
            stack::remove(ctx, id);
            ctx.data_mut(|d| d.remove::<Option<Id>>(parent_key));
            match ctx
                .data_mut(|d| d.remove_temp::<Option<Id>>(return_key))
                .flatten()
            {
                Some(previous) => super::focus::want_return(ctx, id, previous),
                None => super::focus::forget(ctx, id),
            }
        }
        ctx.data_mut(|d| d.insert_temp(was_key, out.open));
        out
    }

    #[allow(clippy::too_many_arguments)]
    fn draw<R>(
        &self,
        ctx: &Context,
        t: &Tokens,
        is_open: bool,
        progress: f32,
        out: &mut ModalOutput<R>,
        add: impl FnOnce(&mut Ui) -> R,
    ) {
        let id = self.id;
        if is_open {
            mark_modal_seen(ctx);
        }
        let screen = ctx.content_rect();
        let inset = frame_inset(&self.frame);
        let dir = crate::theme::direction(ctx);
        let (area, content_size) = match self.placement {
            ModalPlacement::Center { width } => (
                egui::Modal::default_area(id).anchor(Align2::CENTER_CENTER, Vec2::ZERO),
                Vec2::new((width - inset.x).max(0.0), 0.0),
            ),
            ModalPlacement::Top {
                width,
                top_fraction,
                tallest,
            } => {
                let top = (screen.height() * top_fraction)
                    .min(((screen.height() - tallest) / 2.0).max(0.0));
                (
                    egui::Modal::default_area(id).anchor(Align2::CENTER_TOP, Vec2::new(0.0, top)),
                    Vec2::new((width - inset.x).max(0.0), 0.0),
                )
            }
            ModalPlacement::Edge { side, size } => {
                let side = side.resolve(dir);
                let hidden = (1.0 - progress) * size;
                let (align, offset, content) = match side {
                    Side::Right => (
                        Align2::RIGHT_TOP,
                        Vec2::new(hidden, 0.0),
                        Vec2::new(size - inset.x, screen.height() - inset.y),
                    ),
                    Side::Left => (
                        Align2::LEFT_TOP,
                        Vec2::new(-hidden, 0.0),
                        Vec2::new(size - inset.x, screen.height() - inset.y),
                    ),
                    Side::Top => (
                        Align2::LEFT_TOP,
                        Vec2::new(0.0, -hidden),
                        Vec2::new(screen.width() - inset.x, size - inset.y),
                    ),
                    _ => (
                        Align2::LEFT_BOTTOM,
                        Vec2::new(0.0, hidden),
                        Vec2::new(screen.width() - inset.x, size - inset.y),
                    ),
                };
                (
                    egui::Modal::default_area(id).anchor(align, offset),
                    content.max(Vec2::ZERO),
                )
            }
        };
        let area: Area = area
            .order(crate::tokens::Layers::MODAL)
            .constrain(false)
            .interactable(is_open)
            .kind(UiKind::Modal)
            // The engine fades through `crate::motion`; egui's own fade-in
            // would add a second one that ignores reduced motion.
            .fade_in(false);
        let fade = !matches!(self.placement, ModalPlacement::Edge { .. });
        let role = self.role;
        let name = self.name.as_str();
        let mut node = None;
        let shown = egui::Modal::new(id)
            // The content's own node carries the dialog's role and name, so
            // a component can describe it through `ui.unique_id()`; egui's
            // area around it is a plain container.
            .area(area.role(Role::GenericContainer))
            .frame(self.frame)
            .backdrop_color(t.colors.backdrop.gamma_multiply(progress))
            .show(ctx, |ui| {
                if fade {
                    ui.multiply_opacity(progress);
                }
                let group = crate::a11y::group(ui, id, role, name, |ui| {
                    node = Some(ui.unique_id());
                    crate::a11y::set_modal(ui.ctx(), ui.unique_id(), true);
                    ui.set_width(content_size.x);
                    if content_size.y > 0.0 {
                        ui.set_min_height(content_size.y);
                        ui.set_max_height(content_size.y);
                    }
                    add(ui)
                });
                if let Some(node) = node {
                    super::surface::set_node_bounds(ui.ctx(), node, group.response.rect);
                }
                group.inner
            });
        let layer = LayerId::new(crate::tokens::Layers::MODAL, id);
        if is_open {
            stack::touch(
                ctx,
                Entry {
                    id,
                    layer,
                    parent: ctx
                        .data(|d| d.get_temp::<Option<Id>>(parent_key(id)))
                        .flatten(),
                    rect: shown.response.rect,
                    anchor: Rect::NOTHING,
                    owns_keys: true,
                    modal: true,
                    dialog: true,
                    seen: ctx.cumulative_pass_nr(),
                },
            );
            if self.closable && shown.response.should_close() && out.closed.is_none() {
                out.closed = Some(self.close_reason);
            }
            super::focus::settle_initial(ctx, id, layer);
        }
        out.rect = Some(shown.response.rect);
        out.inner = Some(shown.inner);
    }
}
