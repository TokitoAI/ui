//! The follow indicator: a frame round the workspace and a pill at its top centre.
use crate::components::{ActionSize, ActionVariant, Button, Link};
use crate::studio::labels::{fill, StudioLabels};
use crate::tokens::Tokens;
use crate::{a11y, icons, theme};
use egui::accesskit::Role;
use egui::{
    pos2, vec2, Align2, Color32, Context, CornerRadius, Frame, Id, LayerId, Margin, Order, Rect,
    RichText, Sense, Stroke, StrokeKind, Ui,
};
use std::hash::Hash;

/// Which follow pill [`follow_frame`] shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FollowVariant {
    /// You follow them: the frame and "● Following Afnan, Esc to stop ✕".
    Following,
    /// You just stopped: "Stopped following Afnan", then "Follow again", plus
    /// "Back to where I was" when `back` is true. No frame.
    Stopped {
        /// Offer "Back to where I was".
        back: bool,
    },
    /// They disconnected while you followed: "Afnan left". No frame.
    Left,
    /// They asked everyone to follow: "● Afnan wants to show you something",
    /// then "Follow" and "Not now". No frame.
    Invite,
}

/// What [`follow_frame`] shows.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct FollowView<'a> {
    /// The other person's display name.
    pub name: &'a str,
    /// Their presence colour (or `presence.ai`).
    pub colour: Color32,
    /// Which pill.
    pub variant: FollowVariant,
}

impl<'a> FollowView<'a> {
    /// A follow view of `name` in `colour`.
    pub fn new(name: &'a str, colour: Color32, variant: FollowVariant) -> Self {
        Self {
            name,
            colour,
            variant,
        }
    }
}

/// What was pressed in the pill this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[must_use]
pub struct FollowResponse {
    /// ✕ on the Following pill.
    pub stop: bool,
    /// "Follow again".
    pub follow_again: bool,
    /// "Back to where I was".
    pub back: bool,
    /// "Follow" on an invite.
    pub accept: bool,
    /// "Not now" on an invite.
    pub decline: bool,
}

/// The follow indicator: while following, a frame in their colour round
/// `workspace` and a pill at its top centre; the other variants show the pill
/// only. A pure view: the host owns every timer (3 s, 6 s, 15 s) and every way
/// to stop following (Esc, pan, zoom, a click, a tab switch).
///
/// `workspace` is the canvas's screen rect in global points; map it through
/// `layer_transform_to_global` if the canvas is in a transformed layer. The
/// frame paints above the canvas and above floating windows (its own
/// `Order::Middle` layer is not in egui's area order, so it is drawn after
/// them). The pill is announced to a screen reader once each time the variant
/// changes to Invite, Left or Stopped.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::studio::{follow_frame, FollowVariant, FollowView};
/// let t = tokito_ui::Tokens::dark();
/// let view = FollowView::new("Afnan", t.studio.presence.slots[1], FollowVariant::Following);
/// let response = follow_frame(ui.ctx(), &t, "follow", ui.max_rect(), &view);
/// assert!(!response.stop);
/// # });
/// ```
pub fn follow_frame(
    ctx: &Context,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    workspace: Rect,
    view: &FollowView<'_>,
) -> FollowResponse {
    let id = Id::unique(id_source);
    let p = &t.studio.presence;
    let labels = StudioLabels::get(ctx);
    let name = view.name;
    if view.variant == FollowVariant::Following {
        ctx.layer_painter(LayerId::new(Order::Middle, id.with("frame")))
            .rect_stroke(
                workspace,
                CornerRadius::ZERO,
                Stroke::new(p.follow_frame, view.colour),
                StrokeKind::Inside,
            );
    }
    let main_text = match view.variant {
        FollowVariant::Following => fill(&labels.follow_following, &[("name", name)]),
        FollowVariant::Stopped { .. } => fill(&labels.follow_stopped, &[("name", name)]),
        FollowVariant::Left => fill(&labels.follow_left, &[("name", name)]),
        FollowVariant::Invite => fill(&labels.follow_invite, &[("name", name)]),
    };
    // One live region: the pill's text for Invite, Left and Stopped, cleared
    // while following. Called every frame so an unchanged text isn't read again.
    let spoken = if view.variant == FollowVariant::Following {
        ""
    } else {
        main_text.as_str()
    };
    a11y::announce(ctx, id.with("live"), egui::accesskit::Live::Polite, spoken);
    let main = |text: &str| RichText::new(text).color(t.colors.foreground);
    let dot = |ui: &mut Ui| {
        let (r, _) = ui.allocate_exact_size(vec2(p.follow_dot, p.follow_dot), Sense::hover());
        ui.painter()
            .circle_filled(r.center(), p.follow_dot / 2.0, view.colour);
    };
    let mut out = FollowResponse::default();
    egui::Area::new(id.with("pill"))
        .order(Order::Middle)
        .pivot(Align2::CENTER_TOP)
        .fixed_pos(pos2(workspace.center().x, workspace.top() + t.spacing.s2))
        .show(ctx, |ui| {
            a11y::group(ui, id.with("group"), Role::Group, &main_text, |ui| {
                Frame::new()
                    .fill(t.colors.popover)
                    .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
                    .corner_radius(CornerRadius::same(t.radius.full.min(255.0) as u8))
                    .inner_margin(Margin::symmetric(t.spacing.s3 as i8, t.spacing.s1 as i8))
                    .shadow(t.elevation.sm)
                    .show(ui, |ui| {
                        theme::row(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = t.spacing.s2;
                            match view.variant {
                                FollowVariant::Following => {
                                    dot(ui);
                                    ui.label(main(&main_text));
                                    ui.label(
                                        RichText::new(&labels.follow_esc)
                                            .size(t.typography.caption)
                                            .color(t.colors.muted_foreground),
                                    );
                                    let x = crate::components::ghost_icon_button(
                                        ui,
                                        t,
                                        icons::ph::X,
                                        t.sizes.target_size,
                                        t.colors.subtle_foreground,
                                    );
                                    a11y::describe(&x, Role::Button, &labels.follow_stop);
                                    out.stop = x.clicked();
                                }
                                FollowVariant::Stopped { back } => {
                                    ui.label(main(&main_text));
                                    out.follow_again = Link::new(&labels.follow_again)
                                        .nowrap()
                                        .show(ui, t)
                                        .clicked();
                                    if back {
                                        out.back = Link::new(&labels.follow_back)
                                            .nowrap()
                                            .show(ui, t)
                                            .clicked();
                                    }
                                }
                                FollowVariant::Left => {
                                    ui.label(main(&main_text));
                                }
                                FollowVariant::Invite => {
                                    dot(ui);
                                    ui.label(main(&main_text));
                                    out.accept = Button::new(&labels.follow_accept)
                                        .size(ActionSize::Sm)
                                        .show(ui, t)
                                        .clicked();
                                    out.decline = Button::new(&labels.follow_decline)
                                        .variant(ActionVariant::Ghost)
                                        .size(ActionSize::Sm)
                                        .show(ui, t)
                                        .clicked();
                                }
                            }
                        });
                    });
            });
        });
    out
}
