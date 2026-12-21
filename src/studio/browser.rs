//! Drag and drop for file-browser style lists, with a keyboard path.
//!
//! Reach for this module to let cards or rows be dragged onto folders or
//! other targets. [`drag_source`] makes a card draggable without stealing its
//! clicks; [`drag_source_named`] and [`drop_zone`] add a way to do the same
//! drag from the keyboard, announced to assistive technology;
//! [`drop_highlight`] paints the "will land here" mark; [`action_row`] is the
//! one-button list row used by trash and archive lists.
use crate::icons;
use crate::studio::labels::{fill, StudioLabels};
use crate::tokens::Tokens;
use egui::{pos2, vec2, Rect, Response, Sense, Stroke, TextStyle, Ui};
use std::hash::Hash;

/// Make `add_contents` (a card, a row) draggable, carrying `payload`, while
/// clicks still reach what it draws (the card, its menu button).
///
/// `Ui::dnd_drag_source` registers its drag area on top of the body, and
/// egui gives a click on a drag-only area to nobody, so a draggable card
/// could no longer be clicked open. Here the drag area sits underneath the
/// body (at the body's rect from the last frame), so egui reports the click
/// to the body and the drag to this area. The body only lifts off and
/// follows the pointer once the press has moved far enough to be a drag; while
/// it is lifted it is drawn at `studio.kit.drag_grab_alpha` opacity, read from
/// the tokens applied with [`theme::apply`](crate::theme::apply).
///
/// This is pointer only. Use [`drag_source_named`] to give the same card a
/// keyboard path. While lifted the body is drawn on the modal layer, so it
/// floats above the page.
///
/// ```
/// use tokito_ui::studio::drag_source;
/// # egui::__run_test_ui(|ui| {
/// // The payload is any `Send + Sync` value; here, the id of the dragged card.
/// let card = drag_source(ui, "card-7", 7_u32, |ui| ui.label("Bench supply"));
/// // A click on the card still reaches what it draws.
/// let _opened = card.inner.clicked();
/// // A drop target reads the payload with `Response::dnd_release_payload`.
/// let target = ui.label("Archive");
/// if let Some(id) = target.dnd_release_payload::<u32>() {
///     assert_eq!(*id, 7);
/// }
/// # });
/// ```
pub fn drag_source<Payload, R>(
    ui: &mut Ui,
    id_source: impl Hash + std::fmt::Debug,
    payload: Payload,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R>
where
    Payload: std::any::Any + Send + Sync,
{
    let id = egui::Id::unique(id_source);
    let t = crate::theme::tokens(ui.ctx());
    let last: Option<Rect> = ui.ctx().data(|d| d.get_temp(id));
    if let Some(rect) = last {
        let _ = ui.interact(rect, id, Sense::DRAG);
    }
    let lifted = ui.ctx().is_being_dragged(id) && ui.input(|i| i.pointer.is_decidedly_dragging());
    if !lifted {
        let inner = ui.scope(add_contents);
        let rect = inner.response.rect;
        // The clickable child can own hover while its parent owns dragging.
        let hovered = ui.rect_contains_pointer(rect);
        ui.ctx().data_mut(|d| d.insert_temp(id, rect));
        // A card that can be picked up says so: it takes the row hover wash
        // and the grab cursor.
        let hv = crate::motion::hover(ui, id.with("hover"), hovered);
        if hv > 0.0 {
            ui.painter().rect_filled(
                rect,
                t.radius.rounding_md(),
                t.colors.row_hover.gamma_multiply(hv),
            );
        }
        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        // The layout moved since last frame (a tile arrived, the window
        // resized): a press on the old spot belongs to whatever is there
        // now, so this one must not start dragging.
        if last != Some(rect)
            && ui.ctx().is_being_dragged(id)
            && ui
                .input(|i| i.pointer.press_origin())
                .is_some_and(|origin| !rect.contains(origin))
        {
            ui.ctx().stop_dragging();
        }
        return inner;
    }
    egui::DragAndDrop::set_payload(ui.ctx(), payload);
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    // The slot the card left stays marked, so the page does not look as if
    // the card were gone.
    if let Some(slot) = last {
        ui.painter().rect(
            slot,
            t.radius.rounding_md(),
            t.colors.row_selected,
            Stroke::new(t.sizes.stroke, t.colors.border),
            egui::StrokeKind::Inside,
        );
    }
    let layer = egui::LayerId::new(crate::tokens::Layers::MODAL, id);
    let alpha = t.studio.kit.drag_grab_alpha;
    let inner = ui.scope_builder(egui::UiBuilder::new().layer_id(layer), |ui| {
        ui.set_opacity(alpha);
        // The lifted card: a shadow, a card fill and a strong border under
        // its own drawing, so it reads as a whole card in flight.
        if let Some(body) = last {
            let radius = t.radius.rounding_md();
            ui.painter().add(t.elevation.md.as_shape(body, radius));
            ui.painter().rect(
                body,
                radius,
                t.colors.card,
                Stroke::new(t.sizes.stroke, t.colors.border_strong),
                egui::StrokeKind::Inside,
            );
        }
        add_contents(ui)
    });
    if let Some(pointer) = ui.ctx().pointer_interact_pos() {
        let delta = pointer - inner.response.rect.center();
        ui.ctx()
            .transform_layer_shapes(layer, egui::emath::TSTransform::from_translation(delta));
    }
    inner
}

/// One row of a list with a single action: a glyph chip, a title, a quiet
/// detail line under it, and a secondary button on the right (a Trash row:
/// "Bench supply", "Moved to the trash 2 days ago", Restore). Returns the
/// button's response, named with its action and the row title ("Restore Bench supply").
///
/// The title and the detail are cut with "…" when the row is narrow; the
/// button keeps its room. The row is as tall as `t.sizes.control_tall` at least.
///
/// # Accessibility
///
/// The button is a `Role::Button` named "{action} {title}", so a screen reader
/// hears which row it acts on. The glyph chip is decorative.
///
/// ```
/// use tokito_ui::{icons, studio::action_row, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let restore = action_row(
///     ui, &t, icons::ph::TRASH, "Bench supply", "Moved to the trash 2 days ago", "Restore",
/// );
/// if restore.clicked() {
///     // bring the project back
/// }
/// # });
/// ```
pub fn action_row(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    title: &str,
    detail: &str,
    action: &str,
) -> Response {
    let mut button = None;
    let rtl = crate::theme::is_rtl(ui.ctx());
    let row_height = t.sizes.control_tall.max(ui.spacing().interact_size.y);
    let row_size = vec2(ui.available_width(), row_height);
    let layout = crate::theme::horizontal(ui.ctx(), egui::Align::Center);
    ui.allocate_ui_with_layout(row_size, layout, |ui| {
        let (chip, _) = ui.allocate_exact_size(vec2(t.spacing.s6, t.spacing.s6), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(chip, t.radius.rounding_sm(), t.colors.background);
        painter.rect_stroke(
            chip,
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, t.colors.icon_edge()),
            egui::StrokeKind::Inside,
        );
        painter.text(
            chip.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(t.sizes.icon_md),
            t.colors.subtle_foreground,
        );
        ui.add_space(t.spacing.s3);
        let opposite = if rtl {
            egui::Layout::left_to_right(egui::Align::Center)
        } else {
            egui::Layout::right_to_left(egui::Align::Center)
        };
        ui.with_layout(opposite, |ui| {
            button = Some(crate::components::text_button(
                ui,
                t,
                crate::components::ButtonKind::Secondary,
                action,
                t.sizes.control_sm,
            ));
            ui.add_space(t.spacing.s3);
            // Title and detail sit side by side with the chip, centred on the
            // row's own height.
            let rest = ui.available_rect_before_wrap();
            let room = rest.width();
            let font = TextStyle::Body.resolve(ui.style());
            let title = crate::components::elided(ui, title, font, t.colors.foreground, room);
            let small = TextStyle::Small.resolve(ui.style());
            let detail =
                crate::components::elided(ui, detail, small, t.colors.muted_foreground, room);
            let top = rest.center().y - (title.size().y + detail.size().y) * 0.5;
            let start = |width: f32| {
                if rtl {
                    rest.right() - width
                } else {
                    rest.left()
                }
            };
            let title_pos = pos2(start(title.size().x), top);
            let detail_pos = pos2(start(detail.size().x), top + title.size().y);
            ui.painter().galley(title_pos, title, t.colors.foreground);
            ui.painter()
                .galley(detail_pos, detail, t.colors.muted_foreground);
        });
    });
    let button = button.expect("the row always draws its button");
    // "Restore Bench supply" says what the button does and to what.
    crate::a11y::button(&button, &format!("{action} {title}"));
    button
}

/// Mark `rect` as where a dragged item will land: a `primary_soft` wash and
/// a `primary` ring. Paint it over the target's own drawing while
/// `Response::dnd_hover_payload` reports a payload. It is paint only: it adds
/// no widget and nothing for assistive technology.
///
/// ```
/// use tokito_ui::studio::drop_highlight;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let folder = ui.label("Archive");
/// if folder.dnd_hover_payload::<u32>().is_some() {
///     drop_highlight(ui, &t, folder.rect);
/// }
/// # });
/// ```
pub fn drop_highlight(ui: &Ui, t: &Tokens, rect: Rect) {
    let painter = ui.painter();
    painter.rect_filled(rect, t.radius.rounding_sm(), t.colors.primary_soft);
    painter.rect_stroke(
        rect,
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke_medium, t.colors.primary),
        egui::StrokeKind::Inside,
    );
}

/// What a keyboard "grab" holds between frames.
#[derive(Clone, Debug)]
struct Grab {
    source: egui::Id,
    name: String,
    focus_zone: bool,
}

fn grab_key() -> egui::Id {
    egui::Id::NULL.with("tokito_ui.keyboard_grab")
}

fn grab(ctx: &egui::Context) -> Option<Grab> {
    ctx.data(|d| d.get_temp::<Grab>(grab_key()))
}

fn set_grab(ctx: &egui::Context, g: Option<Grab>) {
    ctx.data_mut(|d| match g {
        Some(g) => {
            d.insert_temp(grab_key(), g);
        }
        None => {
            d.remove::<Grab>(grab_key());
        }
    });
}

/// Ask the source that was picked up to take focus back: the zone that had it
/// is gone once the drop or the cancel is over.
fn return_focus_to(ctx: &egui::Context, source: egui::Id) {
    ctx.data_mut(|d| d.insert_temp(grab_key().with("return_focus"), source));
    ctx.request_repaint();
}

fn take_return_focus(ctx: &egui::Context, source: egui::Id) -> bool {
    ctx.data_mut(|d| {
        let key = grab_key().with("return_focus");
        if d.get_temp::<egui::Id>(key) == Some(source) {
            d.remove::<egui::Id>(key);
            true
        } else {
            false
        }
    })
}

fn say(ctx: &egui::Context, message: String) {
    ctx.data_mut(|d| d.insert_temp(grab_key().with("message"), message));
    ctx.request_repaint();
}

/// Announce the latest grab, drop or cancel message. [`drag_source_named`]
/// calls it each frame; keep it called by at least one source or zone on a
/// page that uses keyboard dragging.
fn announce_grab(ctx: &egui::Context) {
    let message = ctx
        .data(|d| d.get_temp::<String>(grab_key().with("message")))
        .unwrap_or_default();
    crate::a11y::announce(
        ctx,
        grab_key().with("live"),
        egui::accesskit::Live::Polite,
        &message,
    );
}

/// [`drag_source`] that can also be picked up from the keyboard, so a drag
/// never needs a pointer.
///
/// The wrapper is a Tab stop named `name`. **Space** picks it up and announces
/// "Grabbed {name}. Press Tab to choose a drop target, Space to drop, Escape to
/// cancel."; every accepting [`drop_zone`] then becomes a Tab stop and shows
/// the drop highlight; **Space** or **Enter** on a zone drops and announces
/// "Dropped {name} on {zone}."; **Escape** cancels and announces
/// "Cancelled". After a drop or a cancel, focus returns to this source if it
/// is still shown. The payload travels through [`egui::DragAndDrop`], so a host
/// reads a keyboard drop the same way as a pointer drop. The announcements are
/// [`StudioLabels`] entries.
///
/// # Keyboard
///
/// Tab to the card, Space to pick it up; Tab to a drop target, then Space or
/// Enter to drop it ([`drop_zone`]); Escape cancels. Space on the card while it
/// is held also cancels. The first accepting zone shown takes focus when the
/// card is picked up.
///
/// # Accessibility
///
/// The wrapper is a `Role::Button` named `name`, described by the
/// "drag hint" label ("Press Space to pick up, then Tab to a drop target."),
/// and reports toggled while it is held. Grab, drop and cancel are spoken
/// through a polite live region. Keep at least one source or zone drawn on the
/// page so the announcements keep being read.
///
/// ```
/// use tokito_ui::studio::{drag_source_named, drop_zone};
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let card = drag_source_named(ui, &t, "card-7", "Bench supply", 7_u32, |ui| {
///     ui.label("Bench supply")
/// });
/// // A zone is only shown while a grab holds a payload it accepts.
/// let zone = drop_zone::<u32>(ui, &t, "archive", "Archive", card.response.rect, |_| true);
/// if let Some(id) = zone.dropped {
///     assert_eq!(id, 7);
/// }
/// # });
/// ```
pub fn drag_source_named<Payload, R>(
    ui: &mut Ui,
    _t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    name: &str,
    payload: Payload,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R>
where
    Payload: std::any::Any + Send + Sync + Clone,
{
    let id = egui::Id::unique(&id_source);
    let ctx = ui.ctx().clone();
    let labels = StudioLabels::get(&ctx);
    announce_grab(&ctx);
    let inner = drag_source(ui, id_source, payload.clone(), add_contents);
    let key_id = id.with("keyboard");
    let r = ui.interact(
        inner.response.rect,
        key_id,
        Sense::focusable_noninteractive(),
    );
    crate::focus::ring(ui, &r);
    crate::a11y::button(&r, name);
    crate::a11y::node(&r, |n| {
        n.set_description(labels.drag_hint.clone());
    });
    if take_return_focus(&ctx, key_id) {
        r.request_focus();
    }
    let holding = grab(&ctx).filter(|g| g.source == key_id);
    crate::a11y::node(&r, |n| n.set_toggled(holding.is_some().into()));
    if r.has_focus() {
        let space = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space));
        if space && holding.is_none() {
            egui::DragAndDrop::set_payload(&ctx, payload);
            set_grab(
                &ctx,
                Some(Grab {
                    source: key_id,
                    name: name.to_owned(),
                    focus_zone: true,
                }),
            );
            say(&ctx, fill(&labels.drag_grabbed, &[("name", name)]));
        } else if space && holding.is_some() {
            egui::DragAndDrop::clear_payload(&ctx);
            set_grab(&ctx, None);
            say(&ctx, labels.drag_cancelled.clone());
        }
    }
    // egui aborts a drag-and-drop on Escape and clears its payload at the
    // start of the pass, so a grab whose payload is gone was cancelled.
    if holding.is_some() && !egui::DragAndDrop::has_any_payload(&ctx) {
        set_grab(&ctx, None);
        say(&ctx, labels.drag_cancelled.clone());
        return_focus_to(&ctx, key_id);
    }
    inner
}

/// What [`drop_zone`] returns.
#[must_use]
#[non_exhaustive]
pub struct DropZoneResponse<P> {
    /// The zone's focusable response, present while a keyboard grab holds a
    /// payload this zone accepts.
    pub response: Option<Response>,
    /// The payload dropped on the zone from the keyboard this frame.
    pub dropped: Option<P>,
}

/// A drop target that is reachable from the keyboard.
///
/// While a [`drag_source_named`] is grabbed and `accepts` its payload, the
/// zone shows the drop highlight and is a Tab stop named `name`; Space or Enter
/// drops. At any other time it does nothing, so pointer drops stay with the
/// host (`Response::dnd_release_payload`).
///
/// # Accessibility
///
/// While shown, the zone is a `Role::Button` named `name`, described "Drop
/// {item} here" with the name given to the grabbed [`drag_source_named`]. It
/// draws the focus ring and the [`drop_highlight`]. A drop is announced
/// "Dropped {item} on {name}." and focus returns to the source.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = drag_source_named(ui, &t, "card", "Bench supply", 7_u32, |ui| ui.label("Bench supply"));
/// let zone = ui.available_rect_before_wrap();
/// let out = drop_zone::<u32>(ui, &t, "folder", "Archive", zone, |_| true);
/// assert!(out.dropped.is_none());
/// # });
/// ```
pub fn drop_zone<P>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    name: &str,
    rect: Rect,
    accepts: impl Fn(&P) -> bool,
) -> DropZoneResponse<P>
where
    P: std::any::Any + Send + Sync + Clone,
{
    let ctx = ui.ctx().clone();
    let none = DropZoneResponse {
        response: None,
        dropped: None,
    };
    let Some(g) = grab(&ctx) else {
        return none;
    };
    let Some(payload) = egui::DragAndDrop::payload::<P>(&ctx) else {
        return none;
    };
    if !accepts(&payload) {
        return none;
    }
    let labels = StudioLabels::get(&ctx);
    let id = ui.make_persistent_id(id_source);
    let r = ui.interact(rect, id, Sense::click());
    crate::a11y::button(&r, name);
    crate::a11y::node(&r, |n| {
        n.set_description(fill(&labels.drop_here, &[("name", &g.name)]))
    });
    drop_highlight(ui, t, rect);
    crate::focus::ring(ui, &r);
    if g.focus_zone {
        ui.memory_mut(|m| m.request_focus(id));
        set_grab(
            &ctx,
            Some(Grab {
                focus_zone: false,
                ..g.clone()
            }),
        );
    }
    let key = r.has_focus()
        && ui.input_mut(|i| {
            i.consume_key(egui::Modifiers::NONE, egui::Key::Space)
                || i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
        });
    if key || r.clicked() {
        let dropped = (*payload).clone();
        egui::DragAndDrop::clear_payload(&ctx);
        set_grab(&ctx, None);
        say(
            &ctx,
            fill(&labels.dropped_on, &[("name", &g.name), ("target", name)]),
        );
        return_focus_to(&ctx, g.source);
        return DropZoneResponse {
            response: Some(r),
            dropped: Some(dropped),
        };
    }
    DropZoneResponse {
        response: Some(r),
        dropped: None,
    }
}
