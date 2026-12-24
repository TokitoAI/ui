//! Status cards: the docked [`status_card`] and the floating [`status_overlay`].

use super::*;
use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{Align, Layout, RichText, Stroke, Ui, Vec2};
use std::hash::Hash;

/// Interaction result from [`status_card`], [`status_card_title`] (and their
/// `_with_id` forms) and [`status_overlay`].
#[must_use]
pub struct StatusOverlayResponse<R> {
    /// Value returned by the caller's content closure. The title-only cards
    /// have no closure and return `()`.
    pub inner: R,
    /// The user activated the optional header action.
    pub action_clicked: bool,
    /// The user dismissed the overlay with its close button.
    pub dismissed: bool,
}

/// A compact, dismissible status card that participates in its parent's
/// layout.
///
/// Use this for persistent workspace state that has a natural home in a side
/// rail or panel. Unlike [`status_overlay`], it never creates a foreground
/// layer, so it cannot cover adjacent controls. Domain content is supplied by
/// `add_contents`; the component owns the surface, header, optional action,
/// and close affordance.
///
/// The card is identified by its title within its parent. To show two cards
/// with the same title in one parent, use [`status_card_with_id`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let shown = status_card(
///     ui,
///     &t,
///     BannerKind::Warning,
///     ph::WARNING,
///     "Offline",
///     None,
///     |ui| ui.label("Working locally"),
/// );
/// assert!(!shown.dismissed);
/// # });
/// ```
pub fn status_card<R>(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    status_card_with_id(ui, t, title, kind, glyph, title, action_label, add_contents)
}

/// Like [`status_card`], with an explicit `id_salt` that identifies the card
/// within its parent in place of the title.
///
/// Escape tells docked cards apart by this id, so two cards that share a title
/// need different salts. The notice regions only see the floating
/// [`status_overlay`], which is keyed by its own `id_source`. Pass a stable value, such as a
/// record id, not one that changes from frame to frame.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// for project in ["north", "south"] {
///     let _ = status_card_with_id(
///         ui,
///         &t,
///         project,
///         BannerKind::Warning,
///         ph::WARNING,
///         "Sync paused",
///         None,
///         |ui| ui.label(project),
///     );
/// }
/// # });
/// ```
pub fn status_card_with_id<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    let owner = ui.make_persistent_id(("status", id_salt));
    let shown = status_card_frame(
        ui,
        t,
        owner,
        kind,
        glyph,
        title,
        action_label,
        false,
        Some(add_contents),
    );
    StatusOverlayResponse {
        inner: shown
            .inner
            .expect("a status card with a body always renders it"),
        action_clicked: shown.action_clicked,
        dismissed: shown.dismissed,
    }
}

/// A docked status card with a title and no body.
///
/// Use this for a one-line notice. It is [`status_card`] without the content
/// closure, and it draws no gap under the title.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let shown = status_card_title(ui, &t, BannerKind::Info, ph::INFO, "Synced", None);
/// assert!(!shown.dismissed);
/// # });
/// ```
pub fn status_card_title(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
) -> StatusOverlayResponse<()> {
    status_card_title_with_id(ui, t, title, kind, glyph, title, action_label)
}

/// Like [`status_card_title`], with an explicit `id_salt` that identifies the
/// card within its parent in place of the title.
///
/// Two title-only cards that share a title need different salts, as with
/// [`status_card_with_id`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// for project in ["north", "south"] {
///     let _ = status_card_title_with_id(
///         ui,
///         &t,
///         project,
///         BannerKind::Info,
///         ph::INFO,
///         "Synced",
///         None,
///     );
/// }
/// # });
/// ```
pub fn status_card_title_with_id(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
) -> StatusOverlayResponse<()> {
    let owner = ui.make_persistent_id(("status", id_salt));
    let shown = status_card_frame(
        ui,
        t,
        owner,
        kind,
        glyph,
        title,
        action_label,
        false,
        None::<fn(&mut Ui)>,
    );
    StatusOverlayResponse {
        inner: (),
        action_clicked: shown.action_clicked,
        dismissed: shown.dismissed,
    }
}

/// A compact, dismissible floating status panel.
///
/// Supply the offset from the top right in LTR coordinates. A negative x
/// inset moves the panel inward from the logical end edge in both directions.
///
/// This is the shared primitive for contextual summaries that must sit above
/// a workspace without becoming an undismissable obstruction. Domain content
/// is supplied by `add_contents`; the component owns the surface, header,
/// optional action and close affordance. Consumers should remember dismissal
/// state and provide another discoverable route back to the same information.
///
/// The card draws above an open modal. Its buttons join the Tab order only
/// while no modal is open; the [`toaster`]'s hotkey reaches the card either
/// way, after any toasts. With focus on the card, Tab and Shift+Tab move
/// between its buttons. Past either end, on Escape, or when it is dismissed,
/// focus goes back to where it was before the hotkey.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let _ = status_overlay(
///     ui.ctx(),
///     &t,
///     "state",
///     egui::Vec2::ZERO,
///     t.sizes.panel_width,
///     BannerKind::Warning,
///     ph::WARNING,
///     "Offline",
///     None,
///     |ui| ui.label("Working locally"),
/// );
/// # });
/// ```
pub fn status_overlay<R>(
    ctx: &egui::Context,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    anchor_offset: Vec2,
    width: f32,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    let mut inner = None;

    let (anchor, offset) = if crate::theme::is_rtl(ctx) {
        (
            egui::Align2::LEFT_TOP,
            egui::vec2(-anchor_offset.x, anchor_offset.y),
        )
    } else {
        (egui::Align2::RIGHT_TOP, anchor_offset)
    };
    let id = egui::Id::unique(id_source);
    egui::Area::new(id)
        .anchor(anchor, offset)
        .order(crate::tokens::Layers::NOTICE)
        .interactable(true)
        .show(ctx, |ui| {
            // The offset is the margin on both sides, so the card never runs
            // edge to edge.
            let room = ctx.content_rect().width() - anchor_offset.x.abs() * 2.0;
            ui.set_width(width.min(room.max(t.sizes.target_size)));
            inner = Some(status_card_frame(
                ui,
                t,
                id.with("status"),
                kind,
                glyph,
                title,
                action_label,
                true,
                Some(add_contents),
            ));
        });

    let shown = inner.expect("status overlay content is always rendered");
    StatusOverlayResponse {
        inner: shown
            .inner
            .expect("status overlay content is always rendered"),
        action_clicked: shown.action_clicked,
        dismissed: shown.dismissed,
    }
}

/// Draws the card. `owner` identifies it for Escape and, for a floating card,
/// for the notice regions, so two cards with the same title stay apart.
fn status_card_frame<R>(
    ui: &mut Ui,
    t: &Tokens,
    owner: egui::Id,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    floating: bool,
    add_contents: Option<impl FnOnce(&mut Ui) -> R>,
) -> StatusOverlayResponse<Option<R>> {
    let accent = super::banner::banner_accent(t, kind);
    // Escape reaches the card only while one of its buttons has focus.
    let escaped = crate::keyboard::take_escape(ui.ctx(), owner);
    let mut dismissed = escaped;
    let mut action_clicked = false;
    let shadow = if floating {
        t.elevation.sm
    } else {
        egui::epaint::Shadow::NONE
    };
    let response = egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s3 as i8,
            t.spacing.s2_5 as i8,
        ))
        .corner_radius(t.radius.rounding_md())
        .shadow(shadow)
        .show(ui, |ui| {
            let icon_side = t.sizes.icon_button;
            let indent = icon_side + ui.spacing().item_spacing.x;
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), t.sizes.control_sm),
                crate::theme::horizontal(ui.ctx(), Align::Center),
                |ui| {
                    let (icon_rect, _) =
                        ui.allocate_exact_size(Vec2::splat(icon_side), egui::Sense::hover());
                    ui.painter().text(
                        icon_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        glyph,
                        icons::font(icon_side),
                        accent,
                    );
                    ui.label(RichText::new(title).strong().color(t.colors.foreground));
                    ui.with_layout(
                        if crate::theme::is_rtl(ui.ctx()) {
                            Layout::left_to_right(Align::Center)
                        } else {
                            Layout::right_to_left(Align::Center)
                        },
                        |ui| {
                            // A floating card is a notice region: Tab moves
                            // between its own controls, in the order added.
                            if floating {
                                super::regions::tab(ui.ctx(), owner);
                            }
                            let tab_stop = !floating || crate::focus::notice_tab_stop(ui);
                            let mut controls = Vec::new();
                            let side = t.spacing.s5 - t.spacing.half;
                            let close = Button::icon(icons::ph::X)
                                .frame(ButtonFrame::OnHover)
                                .height(side)
                                .ink(t.colors.subtle_foreground)
                                .glyph_size(side * 0.5)
                                .tab_stop(tab_stop)
                                .show(ui, t);
                            controls.push(close.id);
                            crate::a11y::button(&close, "Dismiss status");
                            if close.has_focus() {
                                crate::keyboard::claim_escape(ui.ctx(), owner);
                            }
                            if crate::components::Tooltip::new("Dismiss")
                                .show(&close, t)
                                .clicked()
                            {
                                dismissed = true;
                            }
                            if let Some(label) = action_label {
                                let action = Button::new(label)
                                    .variant(ActionVariant::Secondary)
                                    .height(side)
                                    .tab_stop(tab_stop)
                                    .show(ui, t);
                                controls.push(action.id);
                                if action.has_focus() {
                                    crate::keyboard::claim_escape(ui.ctx(), owner);
                                }
                                action_clicked = action.clicked();
                            }
                            if floating {
                                let ctx = ui.ctx();
                                let inside = escaped
                                    || ctx
                                        .memory(|m| m.focused())
                                        .is_some_and(|f| controls.contains(&f));
                                if !dismissed {
                                    super::regions::register(
                                        ctx,
                                        owner,
                                        super::regions::Kind::Status,
                                        controls,
                                    );
                                } else if inside {
                                    super::regions::give_back(ctx);
                                }
                            }
                        },
                    );
                },
            );
            // A title-only card has no body and no gap under the title.
            let add_contents = add_contents?;
            ui.add_space(t.spacing.s1_5);
            // The body starts under the title, on the inline start side.
            let avail = ui.available_rect_before_wrap();
            let body = if crate::theme::is_rtl(ui.ctx()) {
                egui::Rect::from_min_max(avail.min, egui::pos2(avail.max.x - indent, avail.max.y))
            } else {
                egui::Rect::from_min_max(egui::pos2(avail.min.x + indent, avail.min.y), avail.max)
            };
            let layout = crate::theme::vertical(ui.ctx());
            Some(
                ui.scope_builder(egui::UiBuilder::new().max_rect(body).layout(layout), |ui| {
                    add_contents(ui)
                })
                .inner,
            )
        });

    if floating {
        crate::components::overlays::engine::notice_card(
            ui.ctx(),
            ui.layer_id(),
            response.response.rect,
        );
    }
    crate::a11y::describe(&response.response, egui::Role::Status, title);
    StatusOverlayResponse {
        inner: response.inner,
        action_clicked,
        dismissed,
    }
}
